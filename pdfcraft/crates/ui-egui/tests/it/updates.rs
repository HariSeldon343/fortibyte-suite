//! Help ▸ Check for updates and the check at start, against a Fortibyte catalog served from
//! 127.0.0.1 and a temporary configuration folder (`fortibyte_update::testing`).

use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use fortibyte_update::testing::{CatalogServer, Reply, TempConfig, catalog, release_url};
use pdfcraft_ui_egui::PdfCraftApp;

fn newer() -> String {
    catalog("pdfcraft", "Pdfbyte", "99.0.0", &release_url("pdfbyte-v99.0.0"))
}

/// The desktop app's start (checks on, the check at start asked for), with `settings` restored,
/// reading the catalog from `server` and keeping its files in `config`.
fn started(config: &TempConfig, server: &CatalogServer, settings: &'static str) -> Harness<'static, PdfCraftApp> {
    let update_settings = config.settings(server);
    Harness::builder().with_size(egui::vec2(1200.0, 800.0)).build_eframe(move |_cc| {
        let mut app = PdfCraftApp::new();
        app.set_option("language", "en").unwrap();
        app.restore(settings);
        app.set_update_settings(update_settings);
        app.set_startup_update_check(true);
        app
    })
}

/// Runs frames until a label contains `text`, at most 30 seconds, then a few more: a new notice is
/// laid out on its first frame and drawn in its place from the next.
fn wait_for(h: &mut Harness<'static, PdfCraftApp>, text: &str) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    while h.query_by_label_contains(text).is_none() {
        h.run_steps(2);
        assert!(std::time::Instant::now() < deadline, "timed out waiting for {text:?}");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    h.run_steps(3);
}

/// Runs frames for `time`.
fn run_for(h: &mut Harness<'static, PdfCraftApp>, time: std::time::Duration) {
    let deadline = std::time::Instant::now() + time;
    while std::time::Instant::now() < deadline {
        h.run_steps(2);
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
}

/// The link the frames after a click asked the browser to open.
fn opened_url(h: &mut Harness<'static, PdfCraftApp>) -> Option<String> {
    for _ in 0..6 {
        h.step();
        for command in &h.output().platform_output.commands {
            if let egui::OutputCommand::OpenUrl(open) = command {
                return Some(open.url.clone());
            }
        }
    }
    None
}

#[test]
fn the_check_at_start_shows_the_notice_and_download_opens_the_release_page() {
    let config = TempConfig::new("pdfbyte-start");
    let server = CatalogServer::start(newer());
    let mut h = started(&config, &server, "{}");
    wait_for(&mut h, "Pdfbyte 99.0.0 is available");
    assert_eq!(server.connections(), 1);
    // FORTIBYTE_NOTICE_PNG=<file>: the window with the notice, as a picture.
    if let Some(path) = std::env::var_os("FORTIBYTE_NOTICE_PNG") {
        h.render().expect("the window renders").save(path).expect("the picture is written");
    }
    h.get_by_label("Download").click();
    assert_eq!(opened_url(&mut h).as_deref(), Some(release_url("pdfbyte-v99.0.0").as_str()));
    h.run_steps(3);
    assert!(h.query_by_label_contains("is available").is_none(), "Download closes the notice");
    assert!(h.state().update_notice().is_none());
}

#[test]
fn dismiss_closes_the_notice_without_opening_anything() {
    let config = TempConfig::new("pdfbyte-dismiss");
    let server = CatalogServer::start(newer());
    let mut h = started(&config, &server, "{}");
    wait_for(&mut h, "Pdfbyte 99.0.0 is available");
    h.get_by_label("Dismiss").click();
    assert_eq!(opened_url(&mut h), None);
    assert!(h.query_by_label_contains("is available").is_none());
}

#[test]
fn with_the_switch_off_nothing_reaches_the_network() {
    let config = TempConfig::new("pdfbyte-off");
    config.turn_off();
    let server = CatalogServer::start(newer());
    let mut h = started(&config, &server, "{}");
    run_for(&mut h, std::time::Duration::from_millis(800));
    assert!(h.query_by_label_contains("is available").is_none());
    h.state_mut().execute("help.check_updates");
    wait_for(&mut h, "Checking for updates is turned off");
    assert_eq!(server.connections(), 0, "no request with update-check.json off");
}

#[test]
fn the_check_at_start_waits_a_day() {
    let config = TempConfig::new("pdfbyte-day");
    let server = CatalogServer::start(newer());
    let mut h = started(&config, &server, "{}");
    wait_for(&mut h, "Pdfbyte 99.0.0 is available");
    // A second start the same day asks nothing.
    let mut again = started(&config, &server, "{}");
    run_for(&mut again, std::time::Duration::from_millis(800));
    assert_eq!(server.connections(), 1);
    assert!(again.query_by_label_contains("is available").is_none());
    // Help ▸ Check for updates still asks.
    again.state_mut().execute("help.check_updates");
    wait_for(&mut again, "Pdfbyte 99.0.0 is available");
    assert_eq!(server.connections(), 2);
}

#[test]
fn the_preference_keeps_the_check_at_start_from_reaching_the_network() {
    assert!(PdfCraftApp::new().update_check_at_start, "on by default");
    let config = TempConfig::new("pdfbyte-pref");
    let server = CatalogServer::start(newer());
    let mut h = started(&config, &server, r#"{"update_check_at_start": false}"#);
    run_for(&mut h, std::time::Duration::from_millis(800));
    assert_eq!(server.connections(), 0, "nothing is asked at start");

    let mut restarted = PdfCraftApp::new();
    restarted.restore(&h.state().persist());
    assert!(!restarted.update_check_at_start, "the choice is kept");

    // Help ▸ Check for updates still asks.
    h.state_mut().execute("help.check_updates");
    wait_for(&mut h, "Pdfbyte 99.0.0 is available");
    assert_eq!(server.connections(), 1);
}

/// The setting is about starting: turning it on asks nothing until the next start.
#[test]
fn turning_the_check_at_start_on_waits_for_the_next_start() {
    let config = TempConfig::new("pdfbyte-late");
    let server = CatalogServer::start(newer());
    let mut h = started(&config, &server, r#"{"update_check_at_start": false}"#);
    h.run_steps(3);
    h.state_mut().set_option("update_check_at_start", "true").unwrap();
    run_for(&mut h, std::time::Duration::from_millis(800));
    assert_eq!(server.connections(), 0, "nothing is asked this session");
}

#[test]
fn preferences_turn_the_check_at_start_off() {
    let config = TempConfig::new("pdfbyte-prefs-ui");
    config.turn_off();
    let server = CatalogServer::start(newer());
    let mut h = started(&config, &server, r#"{"update_check_at_start": true}"#);
    h.state_mut().execute("app.preferences");
    h.run_steps(3);
    h.get_by_label("Check for updates when Pdfbyte starts").click();
    h.run_steps(3);
    assert!(!h.state().update_check_at_start);
    // The control channel's option, as an agent sets it.
    h.state_mut().set_option("update_check_at_start", "true").unwrap();
    assert!(h.state().update_check_at_start);
    assert!(h.state_mut().set_option("update_check_at_start", "maybe").is_err());
}

#[test]
fn settings_from_the_old_opt_in_leave_the_check_at_start_on() {
    let mut app = PdfCraftApp::new();
    app.restore(r#"{"check_updates_at_start": false}"#);
    assert!(app.update_check_at_start, "a key of the removed option decides nothing");
}

#[test]
fn a_check_on_request_says_when_pdfbyte_is_up_to_date_or_the_check_failed() {
    let config = TempConfig::new("pdfbyte-request");
    let current = env!("CARGO_PKG_VERSION");
    let server = CatalogServer::start(catalog("pdfcraft", "Pdfbyte", current, &release_url("x")));
    let mut h = started(&config, &server, r#"{"update_check_at_start": false}"#);
    h.state_mut().execute("help.check_updates");
    wait_for(&mut h, &format!("Pdfbyte {current} is the newest version."));
    assert!(h.query_by_label("Download").is_none());

    let failing = CatalogServer::reply(Reply::Raw(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec()));
    let mut h = started(&config, &failing, r#"{"update_check_at_start": false}"#);
    h.state_mut().execute("help.check_updates");
    wait_for(&mut h, "Could not check for updates");
    h.get_by_label_contains("404");
}

/// Without the desktop app's start (tests, the library alone) nothing is ever asked.
#[test]
fn nothing_is_asked_until_the_desktop_app_turns_checks_on() {
    let mut h = Harness::builder().with_size(egui::vec2(1200.0, 800.0)).build_eframe(|_cc| {
        let mut app = PdfCraftApp::new();
        app.set_option("language", "en").unwrap();
        app
    });
    h.run_steps(3);
    assert!(h.state().update_notice().is_none());
    h.state_mut().execute("help.check_updates");
    wait_for(&mut h, "not available in this build");
}
