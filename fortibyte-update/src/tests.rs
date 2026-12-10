use std::ffi::OsString;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant, SystemTime};

use super::*;
use crate::testing::{CatalogServer, Reply, TempConfig, catalog, release_url};

const APP: App = App { id: "pdfcraft", name: "Pdfbyte", version: "0.22.1" };
const HOUR: u64 = 60 * 60;

fn at(seconds: u64) -> SystemTime {
    UNIX_EPOCH + Duration::from_secs(seconds)
}

/// Waits for the thread's outcome, at most 20 seconds.
fn wait(check: &mut Check) -> Outcome {
    let deadline = Instant::now() + Duration::from_secs(20);
    loop {
        if let Some(outcome) = check.poll() {
            return outcome;
        }
        assert!(Instant::now() < deadline, "the check did not finish");
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// Ticks `notice` until its check has finished.
fn settle(notice: &mut Notice) {
    let deadline = Instant::now() + Duration::from_secs(20);
    notice.tick(true, || {});
    while notice.busy() {
        assert!(Instant::now() < deadline, "the check did not finish");
        std::thread::sleep(Duration::from_millis(5));
        notice.tick(true, || {});
    }
}

fn newer() -> String {
    catalog("pdfcraft", "Pdfbyte", "0.22.2", &release_url("pdfbyte-v0.22.2"))
}

// --- reading the catalog ---

#[test]
fn the_catalog_entry_with_the_apps_id_decides() {
    let text = serde_json::json!({
        "schema": "fortibyte-catalog-1",
        "launcher": {"id": "craft-launcher", "version": "9.0.0"},
        "apps": [
            {"id": "wordcraft", "name": "Testobyte", "version": "5.0.0", "release_url": release_url("testobyte-v5.0.0")},
            {"id": "pdfcraft", "name": "Pdfbyte", "version": "0.23.0", "release_url": release_url("pdfbyte-v0.23.0"), "archives": {}},
        ]
    })
    .to_string();
    assert_eq!(
        evaluate(&APP, &text),
        Outcome::Available(Update { name: "Pdfbyte".into(), version: "0.23.0".into(), release_url: release_url("pdfbyte-v0.23.0") })
    );
    let testobyte = App { id: "wordcraft", name: "Testobyte", version: "5.0.0" };
    assert_eq!(evaluate(&testobyte, &text), Outcome::UpToDate);
}

#[test]
fn an_app_the_catalog_does_not_list_is_up_to_date() {
    let text = catalog("gridcraft", "Cellabyte", "9.0.0", &release_url("cellabyte-v9.0.0"));
    assert_eq!(evaluate(&APP, &text), Outcome::UpToDate);
}

#[test]
fn a_catalog_that_is_not_fortibyte_catalog_1_fails() {
    let other = newer().replace("fortibyte-catalog-1", "fortibyte-catalog-2");
    assert!(matches!(evaluate(&APP, &other), Outcome::Failed(why) if why.contains("schema")));
    assert!(matches!(evaluate(&APP, "{\"schema\": "), Outcome::Failed(why) if why.contains("not valid JSON")));
    assert!(matches!(evaluate(&APP, r#"{"schema": "fortibyte-catalog-1"}"#), Outcome::Failed(why) if why.contains("no list of apps")));
}

#[test]
fn a_broken_entry_of_another_app_does_not_stop_the_check() {
    let text = serde_json::json!({
        "schema": "fortibyte-catalog-1",
        "apps": [{"id": "gridcraft"}, {"id": "pdfcraft", "version": "0.22.2", "release_url": release_url("pdfbyte-v0.22.2")}]
    })
    .to_string();
    assert!(matches!(evaluate(&APP, &text), Outcome::Available(_)));
}

#[test]
fn a_byte_order_mark_in_front_of_the_catalog_is_ignored() {
    assert!(matches!(evaluate(&APP, &format!("\u{feff}{}", newer())), Outcome::Available(_)));
}

// --- comparing versions ---

fn offered(catalog_version: &str, app_version: &'static str) -> Outcome {
    let app = App { version: app_version, ..APP };
    evaluate(&app, &catalog("pdfcraft", "Pdfbyte", catalog_version, &release_url("pdfbyte-v1")))
}

#[test]
fn only_a_newer_version_is_offered() {
    assert!(matches!(offered("0.22.2", "0.22.1"), Outcome::Available(u) if u.version == "0.22.2"));
    assert!(matches!(offered("0.23.0", "0.22.9"), Outcome::Available(_)));
    assert!(matches!(offered("1.0.0", "0.99.99"), Outcome::Available(_)));
    // By number, not by text: 0.10.0 is newer than 0.9.0.
    assert!(matches!(offered("0.10.0", "0.9.0"), Outcome::Available(_)));
    assert_eq!(offered("0.22.1", "0.22.1"), Outcome::UpToDate);
    // Never an older version.
    assert_eq!(offered("0.22.0", "0.22.1"), Outcome::UpToDate);
    assert_eq!(offered("0.9.0", "0.10.0"), Outcome::UpToDate);
    // A pre-release comes before its release; build metadata does not make a version newer.
    assert_eq!(offered("1.0.0-rc.1", "1.0.0"), Outcome::UpToDate);
    assert!(matches!(offered("1.0.0", "1.0.0-rc.1"), Outcome::Available(_)));
    assert_eq!(offered("0.22.1+build.7", "0.22.1"), Outcome::UpToDate);
}

#[test]
fn a_version_that_is_not_semver_fails() {
    assert!(matches!(offered("v0.23.0", "0.22.1"), Outcome::Failed(why) if why.contains("not a version")));
    assert!(matches!(offered("0.23", "0.22.1"), Outcome::Failed(_)));
    assert!(matches!(offered("0.23.0", "dev"), Outcome::Failed(why) if why.contains("own version")));
}

#[test]
fn the_release_page_must_be_a_fortibyte_release() {
    for url in [
        "https://github.com/someone-else/pdfcraft/releases/tag/v0.22.2",
        "https://example.com/HariSeldon343/fortibyte-suite/releases/tag/x",
        "http://github.com/HariSeldon343/fortibyte-suite/releases/tag/x",
        "https://github.com/HariSeldon343/fortibyte-suite/releases/",
        "https://github.com/HariSeldon343/fortibyte-suite/releases/tag/a b",
        "",
    ] {
        let text = catalog("pdfcraft", "Pdfbyte", "0.22.2", url);
        assert!(matches!(evaluate(&APP, &text), Outcome::Failed(why) if why.contains("release page")), "{url}");
    }
}

#[test]
fn the_notice_names_the_app_and_the_version() {
    let update = Update { name: "Pdfbyte".into(), version: "0.22.2".into(), release_url: release_url("pdfbyte-v0.22.2") };
    assert_eq!(update.message(), "Pdfbyte 0.22.2 is available");
}

// --- the 24 hours ---

#[test]
fn the_check_at_start_asks_at_most_once_every_24_hours_per_app() {
    let config = TempConfig::new("day");
    let server = CatalogServer::start(newer());
    let settings = config.settings(&server);
    let t0 = 1_800_000_000;

    assert!(matches!(check_at(&APP, Trigger::AtStart, &settings, at(t0)), Outcome::Available(_)));
    assert_eq!(server.connections(), 1);
    assert_eq!(last_check(config.path(), "pdfcraft"), Some(t0));

    assert_eq!(check_at(&APP, Trigger::AtStart, &settings, at(t0 + 23 * HOUR)), Outcome::NotDue);
    assert_eq!(server.connections(), 1, "nothing is asked within 24 hours");

    // Another app keeps its own time.
    let testobyte = App { id: "wordcraft", name: "Testobyte", version: "0.7.0" };
    assert_eq!(check_at(&testobyte, Trigger::AtStart, &settings, at(t0 + HOUR)), Outcome::UpToDate);
    assert_eq!(server.connections(), 2);

    // A check on request ignores the limit.
    assert!(matches!(check_at(&APP, Trigger::OnRequest, &settings, at(t0 + 2 * HOUR)), Outcome::Available(_)));
    assert_eq!(server.connections(), 3);

    assert!(matches!(check_at(&APP, Trigger::AtStart, &settings, at(t0 + 26 * HOUR)), Outcome::Available(_)));
    assert_eq!(server.connections(), 4, "24 hours after the last check it asks again");
    assert_eq!(last_check(config.path(), "pdfcraft"), Some(t0 + 26 * HOUR));
    assert_eq!(last_check(config.path(), "wordcraft"), Some(t0 + HOUR));
}

#[test]
fn a_failed_check_also_waits_24_hours() {
    let config = TempConfig::new("failed");
    let server = CatalogServer::reply(Reply::Raw(b"HTTP/1.1 500 Internal Server Error\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec()));
    let settings = config.settings(&server);
    assert!(matches!(check_at(&APP, Trigger::AtStart, &settings, at(1_800_000_000)), Outcome::Failed(why) if why.contains("HTTP 500")));
    assert_eq!(check_at(&APP, Trigger::AtStart, &settings, at(1_800_000_000 + HOUR)), Outcome::NotDue);
    assert_eq!(server.connections(), 1);
}

#[test]
fn due_after_24_hours_or_when_the_clock_went_back() {
    let t0 = 1_800_000_000;
    assert!(due(None, t0));
    assert!(!due(Some(t0), t0));
    assert!(!due(Some(t0), t0 + 24 * HOUR - 1));
    assert!(due(Some(t0), t0 + 24 * HOUR));
    assert!(due(Some(t0), t0 - 1), "a time in the future does not block the check");
}

#[test]
fn the_record_keeps_the_other_apps_and_replaces_a_broken_file() {
    let config = TempConfig::new("record");
    std::fs::create_dir_all(config.path().join(FOLDER)).unwrap();
    std::fs::write(config.path().join(FOLDER).join(STATE_FILE), "not json").unwrap();
    assert_eq!(last_check(config.path(), "pdfcraft"), None);
    record_check(config.path(), "pdfcraft", 10).unwrap();
    record_check(config.path(), "photocraft", 20).unwrap();
    record_check(config.path(), "pdfcraft", 30).unwrap();
    assert_eq!(last_check(config.path(), "pdfcraft"), Some(30));
    assert_eq!(last_check(config.path(), "photocraft"), Some(20));
    let left: Vec<_> = std::fs::read_dir(config.path().join(FOLDER)).unwrap().map(|e| e.unwrap().file_name()).collect();
    assert_eq!(left, vec![OsString::from(STATE_FILE)], "no temporary file is left behind");
}

// --- the switch ---

#[test]
fn the_switch_keeps_every_check_off_the_network() {
    let config = TempConfig::new("switch");
    let server = CatalogServer::start(newer());
    let settings = config.settings(&server);
    config.turn_off();
    assert!(turned_off(config.path()));
    assert_eq!(check(&APP, Trigger::AtStart, &settings), Outcome::TurnedOff);
    assert_eq!(check(&APP, Trigger::OnRequest, &settings), Outcome::TurnedOff);
    let mut thread = Check::spawn(APP, Trigger::OnRequest, settings.clone(), || {});
    assert_eq!(wait(&mut thread), Outcome::TurnedOff);
    assert_eq!(server.connections(), 0, "no request with the switch off");
    assert_eq!(last_check(config.path(), "pdfcraft"), None);

    // Turned back on, the same settings ask.
    config.write_switch(r#"{"enabled": true}"#);
    assert!(matches!(check(&APP, Trigger::OnRequest, &settings), Outcome::Available(_)));
    assert_eq!(server.connections(), 1);
}

#[test]
fn only_enabled_false_turns_the_checks_off() {
    let config = TempConfig::new("switch-forms");
    assert!(!turned_off(config.path()), "no file: on");
    for (text, off) in [
        (r#"{"enabled": false}"#, true),
        ("\u{feff}{\"enabled\": false}", true),
        (r#"{"enabled": false, "by": "Fortibyte Studio"}"#, true),
        (r#"{"enabled": true}"#, false),
        (r#"{"enabled": "false"}"#, false),
        (r#"{}"#, false),
        ("not json", false),
    ] {
        config.write_switch(text);
        assert_eq!(turned_off(config.path()), off, "{text}");
    }
}

#[test]
fn the_variable_keeps_every_check_off_the_network() {
    let server = CatalogServer::start(newer());
    let url = server.url();
    for value in ["1", ""] {
        let settings = Settings::from_vars("windows", |name| match name {
            NO_CHECK_VAR => Some(OsString::from(value)),
            CATALOG_URL_VAR => Some(OsString::from(&url)),
            _ => None,
        });
        assert!(settings.no_check_var, "set, even empty");
        assert_eq!(check(&APP, Trigger::OnRequest, &settings), Outcome::TurnedOff);
    }
    assert_eq!(server.connections(), 0);
}

// --- the test variable and other hosts ---

#[test]
fn the_test_variable_takes_only_loopback_or_a_local_file() {
    let from = |text: &str| Source::from_var(Some(OsStr::new(text)));
    assert_eq!(Source::from_var(None), Source::Remote);
    assert_eq!(from(""), Source::Remote);
    assert_eq!(from("http://127.0.0.1:8017/catalog/fortibyte-catalog.json"), Source::Loopback("http://127.0.0.1:8017/catalog/fortibyte-catalog.json".into()));
    assert_eq!(from("http://127.0.0.1:65535/c.json"), Source::Loopback("http://127.0.0.1:65535/c.json".into()));
    for refused in [
        "https://raw.githubusercontent.com/HariSeldon343/fortibyte-suite/main/catalog/fortibyte-catalog.json",
        "https://127.0.0.1:8017/c.json",
        "http://localhost:8017/c.json",
        "http://[::1]:8017/c.json",
        "http://127.0.0.2:8017/c.json",
        "http://127.0.0.1.example.com:8017/c.json",
        "http://127.0.0.1:8017@example.com/c.json",
        "http://127.0.0.1:8017\\@example.com/c.json",
        "http://127.0.0.1/c.json",
        "http://127.0.0.1:8017",
        "http://127.0.0.1:0/c.json",
        "http://127.0.0.1:65536/c.json",
        "http://127.0.0.1:+80/c.json",
        "http://127.0.0.1:8017/a b",
        "ftp://127.0.0.1:21/c.json",
        "catalog.json",
        "file://localhost/c.json",
    ] {
        assert!(matches!(from(refused), Source::Refused(_)), "{refused}");
    }
    #[cfg(windows)]
    {
        assert_eq!(from(r"C:\prove\fortibyte-catalog.json"), Source::File(PathBuf::from(r"C:\prove\fortibyte-catalog.json")));
        assert_eq!(from("file:///C:/prove/Fortibyte%20catalog.json"), Source::File(PathBuf::from("C:/prove/Fortibyte catalog.json")));
        assert!(matches!(from(r"\\server\share\fortibyte-catalog.json"), Source::Refused(_)), "a network share is not local");
        assert!(matches!(from("file:////server/share/fortibyte-catalog.json"), Source::Refused(_)));
    }
    #[cfg(unix)]
    {
        assert_eq!(from("/tmp/fortibyte-catalog.json"), Source::File(PathBuf::from("/tmp/fortibyte-catalog.json")));
        assert_eq!(from("file:///tmp/fortibyte%20catalog.json"), Source::File(PathBuf::from("/tmp/fortibyte catalog.json")));
    }
}

#[test]
fn another_host_in_the_variable_gets_no_request() {
    let server = CatalogServer::start(newer());
    let config = TempConfig::new("other-host");
    let port = server.port();
    for url in [format!("http://localhost:{port}/catalog/fortibyte-catalog.json"), format!("https://127.0.0.1:{port}/catalog/fortibyte-catalog.json")] {
        let settings = Settings::from_vars("windows", |name| match name {
            CATALOG_URL_VAR => Some(OsString::from(&url)),
            "APPDATA" => Some(config.path().as_os_str().to_owned()),
            _ => None,
        });
        assert!(matches!(settings.source, Source::Refused(_)), "{url}");
        assert!(matches!(check(&APP, Trigger::OnRequest, &settings), Outcome::Failed(why) if why.contains(CATALOG_URL_VAR)));
    }
    assert_eq!(server.connections(), 0, "the server behind another name was not asked");
}

#[test]
fn without_the_variable_the_catalog_is_the_fortibyte_one() {
    let settings = Settings::from_vars("windows", |_| None);
    assert_eq!(settings.source, Source::Remote);
    assert_eq!(settings.timeout, TIMEOUT);
    assert!(CATALOG_URL.starts_with("https://raw.githubusercontent.com/HariSeldon343/fortibyte-suite/main/"));
}

#[test]
fn a_redirect_is_not_followed() {
    let target = CatalogServer::start(newer());
    let redirect = format!("HTTP/1.1 302 Found\r\nLocation: {}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n", target.url());
    let server = CatalogServer::reply(Reply::Raw(redirect.into_bytes()));
    let config = TempConfig::new("redirect");
    let outcome = check(&APP, Trigger::OnRequest, &config.settings(&server));
    assert!(matches!(&outcome, Outcome::Failed(why) if why.contains("redirect")), "{outcome:?}");
    assert_eq!(server.connections(), 1);
    assert_eq!(target.connections(), 0, "the redirect's target was not asked");
}

#[test]
fn a_catalog_over_1_mib_is_refused() {
    let config = TempConfig::new("size");
    let json = newer();
    // Exactly 1 MiB, padded with spaces, is read.
    let exact = format!("{json}{}", " ".repeat(MAX_CATALOG_BYTES as usize - json.len()));
    let server = CatalogServer::start(exact.clone());
    assert!(matches!(check(&APP, Trigger::OnRequest, &config.settings(&server)), Outcome::Available(_)));
    let server = CatalogServer::start(format!("{exact} "));
    let outcome = check(&APP, Trigger::OnRequest, &config.settings(&server));
    assert!(matches!(&outcome, Outcome::Failed(why) if why.contains("larger than")), "{outcome:?}");
    // A local file too.
    let file = config.path().join("big.json");
    std::fs::write(&file, format!("{exact} ")).unwrap();
    let settings = Settings { source: Source::File(file), ..config.settings(&server) };
    assert!(matches!(check(&APP, Trigger::OnRequest, &settings), Outcome::Failed(why) if why.contains("larger than")));
}

#[test]
fn a_silent_server_does_not_hold_the_check() {
    let config = TempConfig::new("silent");
    let server = CatalogServer::reply(Reply::Silence);
    let settings = Settings { timeout: Duration::from_secs(1), ..config.settings(&server) };
    let started = Instant::now();
    assert!(matches!(check(&APP, Trigger::OnRequest, &settings), Outcome::Failed(_)));
    assert!(started.elapsed() < Duration::from_secs(5), "{:?}", started.elapsed());
}

// --- the loopback server, end to end ---

#[test]
fn the_check_on_its_thread_reads_the_loopback_catalog() {
    let config = TempConfig::new("loopback");
    let server = CatalogServer::start(newer());
    let woken = Arc::new(AtomicBool::new(false));
    let flag = woken.clone();
    let mut thread = Check::spawn(APP, Trigger::AtStart, config.settings(&server), move || flag.store(true, Ordering::SeqCst));
    assert_eq!(thread.trigger(), Trigger::AtStart);
    assert_eq!(
        wait(&mut thread),
        Outcome::Available(Update { name: "Pdfbyte".into(), version: "0.22.2".into(), release_url: release_url("pdfbyte-v0.22.2") })
    );
    assert!(woken.load(Ordering::SeqCst), "the thread woke the app");
    assert_eq!(thread.poll(), None, "the outcome comes once");
    assert_eq!(server.connections(), 1);
}

#[test]
fn a_local_file_from_the_variable_is_read() {
    let config = TempConfig::new("file");
    let file = config.path().join("fortibyte-catalog.json");
    std::fs::write(&file, newer()).unwrap();
    let settings = Settings::from_vars("windows", |name| match name {
        CATALOG_URL_VAR => Some(file.as_os_str().to_owned()),
        "APPDATA" => Some(config.path().as_os_str().to_owned()),
        _ => None,
    });
    assert_eq!(settings.source, Source::File(file.clone()));
    assert!(matches!(check(&APP, Trigger::AtStart, &settings), Outcome::Available(_)));
}

// --- the configuration folder ---

#[test]
fn the_configuration_folder_of_each_system() {
    let vars = |pairs: &'static [(&'static str, &'static str)]| move |name: &str| pairs.iter().find(|(n, _)| *n == name).map(|(_, v)| OsString::from(v));
    assert_eq!(config_dir("windows", vars(&[("APPDATA", r"C:\Users\u\AppData\Roaming")])), Some(PathBuf::from(r"C:\Users\u\AppData\Roaming")));
    assert_eq!(config_dir("windows", vars(&[("APPDATA", "relative")])), None);
    assert_eq!(config_dir("windows", vars(&[])), None);
    assert_eq!(
        config_dir("macos", vars(&[("HOME", "/Users/u"), ("XDG_CONFIG_HOME", "/x")])),
        Some(PathBuf::from("/Users/u").join("Library").join("Application Support"))
    );
    assert_eq!(config_dir("linux", vars(&[("HOME", "/home/u"), ("XDG_CONFIG_HOME", "/home/u/cfg")])), Some(PathBuf::from("/home/u/cfg")));
    assert_eq!(config_dir("linux", vars(&[("HOME", "/home/u"), ("XDG_CONFIG_HOME", "cfg")])), Some(PathBuf::from("/home/u").join(".config")));
    assert_eq!(config_dir("linux", vars(&[("HOME", "/home/u")])), Some(PathBuf::from("/home/u").join(".config")));
    assert_eq!(config_dir("freebsd", vars(&[("HOME", "/home/u")])), Some(PathBuf::from("/home/u").join(".config")));
}

// --- the notice ---

#[test]
fn a_notice_never_turned_on_asks_nothing() {
    let mut notice = Notice::new(APP);
    assert!(!notice.enabled());
    notice.tick(true, || {});
    assert!(!notice.busy());
    notice.check_now(|| {});
    assert_eq!(notice.shown(), Some(&Shown::Message(NOT_SET_UP.to_string())));
}

#[test]
fn the_check_at_start_shows_only_a_newer_version() {
    let config = TempConfig::new("notice-start");
    let server = CatalogServer::start(newer());
    let mut notice = Notice::new(APP);
    notice.enable(config.settings(&server), true);
    settle(&mut notice);
    assert_eq!(notice.shown().map(|s| matches!(s, Shown::Available(u) if u.message() == "Pdfbyte 0.22.2 is available")), Some(true));
    assert_eq!(notice.download(), Some(release_url("pdfbyte-v0.22.2")));
    assert_eq!(notice.shown(), None, "Download closes the notice");

    let config = TempConfig::new("notice-start-same");
    let server = CatalogServer::start(catalog("pdfcraft", "Pdfbyte", "0.22.1", &release_url("x")));
    let mut notice = Notice::new(APP);
    notice.enable(config.settings(&server), true);
    settle(&mut notice);
    assert_eq!(server.connections(), 1);
    assert_eq!(notice.shown(), None, "an app up to date shows nothing at start");
}

#[test]
fn the_apps_preference_and_a_late_change_keep_the_check_at_start_off() {
    let config = TempConfig::new("notice-pref");
    let server = CatalogServer::start(newer());
    let mut notice = Notice::new(APP);
    notice.enable(config.settings(&server), true);
    notice.tick(false, || {});
    notice.tick(true, || {});
    std::thread::sleep(Duration::from_millis(200));
    notice.tick(true, || {});
    assert!(!notice.busy());
    assert_eq!(server.connections(), 0, "turned on after the start, it waits for the next start");

    let mut notice = Notice::new(APP);
    notice.enable(config.settings(&server), false);
    settle(&mut notice);
    assert_eq!(server.connections(), 0, "the desktop app did not ask for a check at start");
}

#[test]
fn a_check_on_request_answers_in_every_case() {
    let config = TempConfig::new("notice-request");
    let server = CatalogServer::start(catalog("pdfcraft", "Pdfbyte", "0.22.1", &release_url("x")));
    let mut notice = Notice::new(APP);
    notice.enable(config.settings(&server), false);
    notice.check_now(|| {});
    assert_eq!(notice.shown(), Some(&Shown::Checking));
    settle(&mut notice);
    assert_eq!(notice.shown(), Some(&Shown::Message("Pdfbyte 0.22.1 is the newest version.".into())));
    assert_eq!(notice.download(), None);
    notice.dismiss();
    assert_eq!(notice.shown(), None);

    let failing = CatalogServer::reply(Reply::Raw(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec()));
    notice.enable(config.settings(&failing), false);
    notice.check_now(|| {});
    settle(&mut notice);
    assert!(matches!(notice.shown(), Some(Shown::Message(m)) if m.starts_with("Could not check for updates") && m.contains("404")));

    config.turn_off();
    notice.check_now(|| {});
    settle(&mut notice);
    assert_eq!(notice.shown(), Some(&Shown::Message(TURNED_OFF.into())));
    assert_eq!(server.connections() + failing.connections(), 2);
}

#[test]
fn dismissing_the_checking_notice_drops_its_answer() {
    let config = TempConfig::new("notice-dismiss");
    let server = CatalogServer::start(newer());
    let mut notice = Notice::new(APP);
    notice.enable(config.settings(&server), false);
    notice.check_now(|| {});
    notice.dismiss();
    assert!(!notice.busy());
    std::thread::sleep(Duration::from_millis(300));
    notice.tick(true, || {});
    assert_eq!(notice.shown(), None);
}

// --- the app's own preference for the check at start ---

#[test]
fn the_apps_own_preference_is_on_unless_its_entry_is_false() {
    let config = TempConfig::new("apps-read");
    assert!(at_start_on(config.path(), "wordcraft"), "no file: on");
    let write = |text: &str| {
        std::fs::create_dir_all(config.path().join(FOLDER)).unwrap();
        std::fs::write(config.path().join(FOLDER).join(APPS_FILE), text).unwrap();
    };
    for (text, wordcraft, gridcraft) in [
        (r#"{"wordcraft": false}"#, false, true),
        ("\u{feff}{\"wordcraft\": false}", false, true),
        (r#"{"wordcraft": true, "gridcraft": false}"#, true, false),
        (r#"{"wordcraft": "false"}"#, true, true),
        (r#"{}"#, true, true),
        (r#"[false]"#, true, true),
        ("not json", true, true),
    ] {
        write(text);
        assert_eq!(at_start_on(config.path(), "wordcraft"), wordcraft, "{text}");
        assert_eq!(at_start_on(config.path(), "gridcraft"), gridcraft, "{text}");
    }
}

#[test]
fn writing_the_preference_keeps_the_other_apps_and_replaces_a_broken_file() {
    let config = TempConfig::new("apps-write");
    std::fs::create_dir_all(config.path().join(FOLDER)).unwrap();
    std::fs::write(config.path().join(FOLDER).join(APPS_FILE), "not json").unwrap();
    set_at_start(config.path(), "wordcraft", false).unwrap();
    set_at_start(config.path(), "gridcraft", false).unwrap();
    assert!(!at_start_on(config.path(), "wordcraft"));
    assert!(!at_start_on(config.path(), "gridcraft"));
    set_at_start(config.path(), "wordcraft", true).unwrap();
    assert!(at_start_on(config.path(), "wordcraft"));
    assert!(!at_start_on(config.path(), "gridcraft"), "the other app's entry stays");
    assert!(!turned_off(config.path()), "the shared switch is a different file");
    let left: Vec<_> = std::fs::read_dir(config.path().join(FOLDER)).unwrap().map(|e| e.unwrap().file_name()).collect();
    assert_eq!(left, vec![OsString::from(APPS_FILE)], "no temporary file is left behind");
}

#[test]
fn the_notice_reads_the_preference_and_a_new_notice_keeps_it() {
    let config = TempConfig::new("apps-notice");
    let server = CatalogServer::start(newer());
    let mut first = Notice::new(APP);
    assert!(first.start_preference(), "on by default");
    first.enable(config.settings(&server), true);
    assert!(first.start_preference());
    first.set_start_preference(false).unwrap();
    assert!(!first.start_preference());

    // The next start: a new notice reads the file, and an app that passes the preference asks nothing.
    let mut next = Notice::new(APP);
    next.enable(config.settings(&server), true);
    assert!(!next.start_preference(), "the choice is kept");
    next.tick(next.start_preference(), || {});
    std::thread::sleep(Duration::from_millis(200));
    next.tick(true, || {});
    assert!(!next.busy());
    assert_eq!(server.connections(), 0, "nothing is asked at start");

    // A check on request still asks.
    next.check_now(|| {});
    settle(&mut next);
    assert_eq!(server.connections(), 1);
    assert!(matches!(next.shown(), Some(Shown::Available(_))));
}

#[test]
fn without_a_configuration_folder_the_preference_lasts_until_the_app_closes() {
    let mut notice = Notice::new(APP);
    assert!(notice.set_start_preference(false).is_err());
    assert!(!notice.start_preference());
    let mut settings = Settings::from_vars("windows", |_| None);
    settings.config_dir = None;
    notice.enable(settings, true);
    assert!(notice.start_preference(), "nothing kept it");
}

/// A suite folder as Fortibyte Studio leaves it, with Pdfbyte installed; the folder, the program
/// of Pdfbyte and Fortibyte Studio.
fn installed() -> (TempConfig, PathBuf, PathBuf) {
    let suite = TempConfig::new("suite");
    let program = suite.path().join("pdfcraft").join("bin").join("pdfcraft");
    std::fs::create_dir_all(program.parent().unwrap()).unwrap();
    std::fs::write(&program, "x").unwrap();
    std::fs::write(suite.path().join("pdfcraft").join(MARKER_FILE), "Pdfbyte
").unwrap();
    let studio = suite.path().join(STUDIO);
    if cfg!(target_os = "macos") { std::fs::create_dir_all(&studio).unwrap() } else { std::fs::write(&studio, "x").unwrap() }
    (suite, program, studio)
}

#[test]
fn fortibyte_studio_is_found_only_beside_an_app_it_installed() {
    let (suite, program, studio) = installed();
    assert_eq!(studio_of(&program, &APP), Some(studio.clone()));
    assert_eq!(studio_of(&program, &App { id: "wordcraft", name: "Testobyte", ..APP }), None, "another app's folder");
    // A program put there by hand.
    let other = suite.path().join("wordcraft").join("wordcraft");
    std::fs::create_dir_all(other.parent().unwrap()).unwrap();
    std::fs::write(&other, "x").unwrap();
    assert_eq!(studio_of(&other, &App { id: "wordcraft", name: "Testobyte", ..APP }), None);
    // No Fortibyte Studio there.
    if studio.is_dir() { std::fs::remove_dir_all(&studio).unwrap() } else { std::fs::remove_file(&studio).unwrap() }
    assert_eq!(studio_of(&program, &APP), None);
}

#[test]
fn download_hands_the_update_over_to_fortibyte_studio_or_opens_the_page() {
    let (_suite, program, studio) = installed();
    let page = "https://github.com/HariSeldon343/fortibyte-suite/releases/tag/x";
    let offered = || {
        let mut notice = Notice::new(APP);
        notice.shown = Some(Shown::Available(Update { name: "Pdfbyte".into(), version: "0.22.2".into(), release_url: page.into() }));
        notice
    };
    let mut notice = offered();
    let started = std::cell::RefCell::new(Vec::new());
    let page_to_open = notice.download_with(Some(&program), |studio, id| {
        started.borrow_mut().push((studio.to_path_buf(), id.to_string()));
        Ok(())
    });
    assert_eq!(page_to_open, None);
    assert_eq!(started.into_inner(), [(studio, "pdfcraft".to_string())]);
    assert_eq!(notice.shown(), Some(&Shown::Message("Fortibyte Studio updates Pdfbyte. Save your work and close Pdfbyte to finish.".into())));
    notice.dismiss();
    assert_eq!(notice.shown(), None);
    // Fortibyte Studio doesn't start.
    let mut notice = offered();
    assert_eq!(notice.download_with(Some(&program), |_, _| Err(std::io::ErrorKind::PermissionDenied.into())), Some(page.to_string()));
    assert_eq!(notice.shown(), None);
    // The app isn't in a suite folder, or its place isn't known.
    for exe in [Some(Path::new("/somewhere/pdfcraft")), None] {
        let mut notice = offered();
        assert_eq!(notice.download_with(exe, |_, _| panic!("started")), Some(page.to_string()));
        assert_eq!(notice.shown(), None);
    }
}
