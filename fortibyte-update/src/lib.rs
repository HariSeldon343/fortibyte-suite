//! Tells a Fortibyte app that the Fortibyte catalog lists a newer version of it.
//!
//! The crate reads `fortibyte-catalog.json` (schema `fortibyte-catalog-1`, see
//! `strumenti/catalogo/formato-catalogo.md`), compares the app's version with the catalog's and
//! returns the version and its release page. The app shows a notice with a Download button. In the
//! folder Fortibyte Studio installed the app in, the button asks Fortibyte Studio, which is beside
//! that folder, to update the app (`fortibyte-studio --update <id>`): it downloads the new version,
//! checks it, puts it in place once the app is closed and opens it again. Anywhere else the button
//! opens the release page in the browser. This crate itself downloads nothing but the catalog.
//!
//! - The catalog comes only from [`CATALOG_URL`], over HTTPS, without redirects, at most
//!   [`MAX_CATALOG_BYTES`] and within [`TIMEOUT`].
//! - For tests, and only through the environment variable [`CATALOG_URL_VAR`], the catalog can come
//!   from `http://127.0.0.1:<port>/...` or from a local file. Any other value is refused without a
//!   request.
//! - A check runs on its own thread ([`Check`]), so the interface never waits for it.
//! - The check at start runs at most once every [`CHECK_INTERVAL`] for each app; the time of the
//!   last one is in `Fortibyte/update-check-state.json` in the user's configuration folder. A check
//!   on request always runs.
//! - Nothing reaches the network when `Fortibyte/update-check.json`, in the same folder, holds
//!   `{"enabled": false}` (Fortibyte Studio writes it), or when [`NO_CHECK_VAR`] is set.
//! - Each app can also keep its own check at start off with `Fortibyte/update-check-apps.json`
//!   (`{"wordcraft": false}`, [`at_start_on`], [`set_at_start`]); checks on request still run.
//!
//! [`Notice`] holds what an app shows: the check at start, Help ▸ Check for updates, and the
//! answer, with the texts in English as in the rest of the interface.

use std::ffi::{OsStr, OsString};
use std::io::Read;
use std::path::{Component, Path, PathBuf, Prefix};
use std::sync::mpsc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::Value;

#[cfg(any(test, feature = "testing"))]
pub mod testing;

/// The catalog. The host is fixed: the only other source is [`CATALOG_URL_VAR`], for tests.
pub const CATALOG_URL: &str = "https://raw.githubusercontent.com/HariSeldon343/fortibyte-suite/main/catalog/fortibyte-catalog.json";
/// A release page the notice may open starts with this.
pub const RELEASES_PREFIX: &str = "https://github.com/HariSeldon343/fortibyte-suite/releases/";
/// The `schema` field of the catalogs this crate reads.
pub const CATALOG_SCHEMA: &str = "fortibyte-catalog-1";
/// The largest catalog read.
pub const MAX_CATALOG_BYTES: u64 = 1 << 20;
/// The longest a check waits for the catalog, connection included.
pub const TIMEOUT: Duration = Duration::from_secs(10);
/// The longest a check waits for the connection.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);
/// The check at start runs at most this often for each app.
pub const CHECK_INTERVAL: Duration = Duration::from_secs(24 * 60 * 60);
/// For tests: `http://127.0.0.1:<port>/...` or a local file to read the catalog from.
pub const CATALOG_URL_VAR: &str = "FORTIBYTE_CATALOG_URL";
/// Set, to any value, it keeps every check off the network.
pub const NO_CHECK_VAR: &str = "FORTIBYTE_NO_UPDATE_CHECK";
/// The folder, inside the user's configuration folder, shared by the suite.
pub const FOLDER: &str = "Fortibyte";
/// `{"enabled": false}` here turns the checks off (written by Fortibyte Studio).
pub const SWITCH_FILE: &str = "update-check.json";
/// The time of the last check of each app.
pub const STATE_FILE: &str = "update-check-state.json";
/// Each app's own preference for the check at start (`{"wordcraft": false}`), see [`at_start_on`].
pub const APPS_FILE: &str = "update-check-apps.json";
const STATE_SCHEMA: &str = "fortibyte-update-check-state-1";
/// The largest switch or state file read.
const MAX_LOCAL_FILE: u64 = 64 << 10;

/// The app that asks: its id in the catalog (`pdfcraft`), its name (`Pdfbyte`) and its version,
/// `env!("CARGO_PKG_VERSION")` of the binary.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct App {
    pub id: &'static str,
    pub name: &'static str,
    pub version: &'static str,
}

/// Why a check runs: the check at start keeps to [`CHECK_INTERVAL`], a check on request does not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trigger {
    AtStart,
    OnRequest,
}

/// A newer version in the catalog.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Update {
    /// The app's own name, not the catalog's.
    pub name: String,
    pub version: String,
    /// The release page, under [`RELEASES_PREFIX`].
    pub release_url: String,
}

impl Update {
    /// "Pdfbyte 0.22.2 is available".
    pub fn message(&self) -> String {
        format!("{} {} is available", self.name, self.version)
    }
}

/// What a check found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The switch file or [`NO_CHECK_VAR`] turned checks off: nothing was asked.
    TurnedOff,
    /// A check at start ran less than [`CHECK_INTERVAL`] ago: nothing was asked.
    NotDue,
    /// The catalog lists this version or an older one, or does not list the app.
    UpToDate,
    Available(Update),
    /// The catalog could not be read or was not valid.
    Failed(String),
}

/// Where the catalog comes from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Source {
    /// [`CATALOG_URL`].
    Remote,
    /// `http://127.0.0.1:<port>/...`, from [`CATALOG_URL_VAR`].
    Loopback(String),
    /// A local file, from [`CATALOG_URL_VAR`].
    File(PathBuf),
    /// [`CATALOG_URL_VAR`] holds something else: the check fails without a request.
    Refused(String),
}

impl Source {
    /// The source for the value of [`CATALOG_URL_VAR`]: unset or empty is [`Source::Remote`].
    pub fn from_var(value: Option<&OsStr>) -> Source {
        let Some(value) = value.filter(|v| !v.is_empty()) else { return Source::Remote };
        let Some(text) = value.to_str() else {
            return Source::Refused(format!("{CATALOG_URL_VAR} is not valid Unicode"));
        };
        if let Some(url) = loopback_url(text) {
            return Source::Loopback(url);
        }
        let file_like = text.starts_with("file://") || !text.contains("://");
        match local_file(text).filter(|_| file_like) {
            Some(path) => Source::File(path),
            None => Source::Refused(format!("{CATALOG_URL_VAR} accepts only http://127.0.0.1:<port>/... or a local file, not {text:?}")),
        }
    }
}

/// `url` if it is exactly `http://127.0.0.1:<port>/<path>`, with a port from 1 to 65535.
fn loopback_url(url: &str) -> Option<String> {
    let rest = url.strip_prefix("http://127.0.0.1:")?;
    let slash = rest.find('/')?;
    let (port, path) = rest.split_at(slash);
    if port.is_empty() || !port.bytes().all(|b| b.is_ascii_digit()) || port.len() > 5 {
        return None;
    }
    let port: u32 = port.parse().ok()?;
    if port == 0 || port > u32::from(u16::MAX) {
        return None;
    }
    if path.chars().any(|c| c.is_whitespace() || c.is_control() || c == '\\') {
        return None;
    }
    Some(url.to_string())
}

/// An absolute path on this computer, from a path or a `file://` URL. A network share
/// (`\\server\share`) is not local.
fn local_file(text: &str) -> Option<PathBuf> {
    let path = match text.strip_prefix("file://") {
        Some(rest) => {
            let decoded = percent_decode(rest)?;
            let bytes = decoded.as_bytes();
            // file:///C:/catalog.json on Windows: the slash before the drive letter goes.
            if cfg!(windows) && bytes.len() >= 3 && bytes[0] == b'/' && bytes[2] == b':' {
                PathBuf::from(&decoded[1..])
            } else {
                PathBuf::from(decoded)
            }
        }
        None => PathBuf::from(text),
    };
    if !path.is_absolute() {
        return None;
    }
    match path.components().next() {
        Some(Component::Prefix(prefix)) => matches!(prefix.kind(), Prefix::Disk(_) | Prefix::VerbatimDisk(_)).then_some(path),
        _ => Some(path),
    }
}

/// `%20` and the like, for a `file://` URL.
fn percent_decode(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            let hex = std::str::from_utf8(bytes.get(i + 1..i + 3)?).ok()?;
            out.push(u8::from_str_radix(hex, 16).ok()?);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

/// What a check needs from its surroundings. [`Settings::from_env`] for the app; tests build
/// their own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settings {
    /// The user's configuration folder; [`FOLDER`] goes inside. `None`: no switch, and no record
    /// of the last check, so the check at start runs at every start.
    pub config_dir: Option<PathBuf>,
    pub source: Source,
    /// [`NO_CHECK_VAR`] is set.
    pub no_check_var: bool,
    /// [`TIMEOUT`], shorter in tests.
    pub timeout: Duration,
}

impl Settings {
    /// From this process's environment.
    pub fn from_env() -> Self {
        Self::from_vars(std::env::consts::OS, |name| std::env::var_os(name))
    }

    /// From the variables `var` gives, for the operating system `os` (`std::env::consts::OS`).
    pub fn from_vars(os: &str, var: impl Fn(&str) -> Option<OsString>) -> Self {
        Self {
            config_dir: config_dir(os, &var),
            source: Source::from_var(var(CATALOG_URL_VAR).as_deref()),
            no_check_var: var(NO_CHECK_VAR).is_some(),
            timeout: TIMEOUT,
        }
    }
}

/// The user's configuration folder: `%APPDATA%` on Windows, `~/Library/Application Support` on
/// macOS, `$XDG_CONFIG_HOME` or `~/.config` elsewhere. A relative or empty variable counts as unset.
pub fn config_dir(os: &str, var: impl Fn(&str) -> Option<OsString>) -> Option<PathBuf> {
    let absolute = |name: &str| {
        let value = var(name).filter(|v| !v.is_empty())?;
        let path = PathBuf::from(value);
        let ok = if os == "windows" { path.is_absolute() } else { path.as_os_str().as_encoded_bytes().first() == Some(&b'/') };
        ok.then_some(path)
    };
    match os {
        "windows" => absolute("APPDATA"),
        "macos" => absolute("HOME").map(|home| home.join("Library").join("Application Support")),
        _ => absolute("XDG_CONFIG_HOME").or_else(|| absolute("HOME").map(|home| home.join(".config"))),
    }
}

/// Whether `Fortibyte/update-check.json` in `config_dir` turns the checks off. Only an object with
/// `"enabled": false` does; a missing, unreadable or different file leaves them on.
pub fn turned_off(config_dir: &Path) -> bool {
    let Ok(text) = read_small(&config_dir.join(FOLDER).join(SWITCH_FILE), MAX_LOCAL_FILE) else { return false };
    matches!(serde_json::from_str::<Value>(strip_bom(&text)), Ok(value) if value.get("enabled") == Some(&Value::Bool(false)))
}

fn strip_bom(text: &str) -> &str {
    text.strip_prefix('\u{feff}').unwrap_or(text)
}

/// A UTF-8 file of at most `max` bytes.
fn read_small(path: &Path, max: u64) -> Result<String, String> {
    let file = std::fs::File::open(path).map_err(|e| format!("could not open {}: {e}", path.display()))?;
    let mut bytes = Vec::new();
    file.take(max + 1).read_to_end(&mut bytes).map_err(|e| format!("could not read {}: {e}", path.display()))?;
    if bytes.len() as u64 > max {
        return Err(format!("{} is larger than {max} bytes", path.display()));
    }
    String::from_utf8(bytes).map_err(|_| format!("{} is not UTF-8", path.display()))
}

fn state_path(config_dir: &Path) -> PathBuf {
    config_dir.join(FOLDER).join(STATE_FILE)
}

/// When the last check of `app_id` asked the catalog, in seconds since 1970.
pub fn last_check(config_dir: &Path, app_id: &str) -> Option<u64> {
    let text = read_small(&state_path(config_dir), MAX_LOCAL_FILE).ok()?;
    let state: Value = serde_json::from_str(strip_bom(&text)).ok()?;
    state.get("last_check")?.get(app_id)?.as_u64()
}

/// Notes that a check of `app_id` asked the catalog at `now`. The other apps' times stay; the file
/// is replaced in one step.
pub fn record_check(config_dir: &Path, app_id: &str, now: u64) -> Result<(), String> {
    let path = state_path(config_dir);
    let folder = config_dir.join(FOLDER);
    std::fs::create_dir_all(&folder).map_err(|e| format!("could not create {}: {e}", folder.display()))?;
    let mut state = read_small(&path, MAX_LOCAL_FILE)
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(strip_bom(&text)).ok())
        .filter(|state| state.get("schema").and_then(Value::as_str) == Some(STATE_SCHEMA) && state.get("last_check").is_some_and(Value::is_object))
        .unwrap_or_else(|| serde_json::json!({"schema": STATE_SCHEMA, "last_check": {}}));
    if let Some(times) = state.get_mut("last_check").and_then(Value::as_object_mut) {
        times.insert(app_id.to_string(), Value::from(now));
    }
    replace_json(&folder, STATE_FILE, &state)
}

/// Writes `value` to `folder/name` through a temporary file renamed into place, so a reader never
/// sees half a file.
fn replace_json(folder: &Path, name: &str, value: &Value) -> Result<(), String> {
    let path = folder.join(name);
    let text = serde_json::to_string_pretty(value).map_err(|e| e.to_string())?;
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.subsec_nanos()).unwrap_or(0);
    let temporary = folder.join(format!("{name}.{}.{nanos}.tmp", std::process::id()));
    std::fs::write(&temporary, text).map_err(|e| format!("could not write {}: {e}", temporary.display()))?;
    std::fs::rename(&temporary, &path).map_err(|e| {
        let _ = std::fs::remove_file(&temporary);
        format!("could not replace {}: {e}", path.display())
    })
}

/// Whether `app_id`'s own preference lets the check at start run. `Fortibyte/update-check-apps.json`
/// in `config_dir` holds one entry per app that has one, `{"wordcraft": false}`; only `false` turns
/// it off. A missing, unreadable or different file, or no entry, leaves it on. Unlike the switch
/// ([`turned_off`]), it is the app's own and leaves checks on request alone.
pub fn at_start_on(config_dir: &Path, app_id: &str) -> bool {
    let Ok(text) = read_small(&config_dir.join(FOLDER).join(APPS_FILE), MAX_LOCAL_FILE) else { return true };
    !matches!(serde_json::from_str::<Value>(strip_bom(&text)), Ok(value) if value.get(app_id) == Some(&Value::Bool(false)))
}

/// Writes `app_id`'s preference to `Fortibyte/update-check-apps.json` in `config_dir`, keeping the
/// other apps' entries; a file that is not a JSON object is replaced.
pub fn set_at_start(config_dir: &Path, app_id: &str, on: bool) -> Result<(), String> {
    let folder = config_dir.join(FOLDER);
    std::fs::create_dir_all(&folder).map_err(|e| format!("could not create {}: {e}", folder.display()))?;
    let mut apps = read_small(&folder.join(APPS_FILE), MAX_LOCAL_FILE)
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(strip_bom(&text)).ok())
        .filter(Value::is_object)
        .unwrap_or_else(|| serde_json::json!({}));
    if let Some(entries) = apps.as_object_mut() {
        entries.insert(app_id.to_string(), Value::Bool(on));
    }
    replace_json(&folder, APPS_FILE, &apps)
}

/// Whether a check at start may ask again: never asked, [`CHECK_INTERVAL`] gone by, or a last
/// time in the future (the clock went back).
fn due(last: Option<u64>, now: u64) -> bool {
    match last {
        None => true,
        Some(last) => now < last || now - last >= CHECK_INTERVAL.as_secs(),
    }
}

fn unix_seconds(time: SystemTime) -> u64 {
    time.duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// Runs one check now, on this thread: the switch, then the 24 hours, then the catalog.
pub fn check(app: &App, trigger: Trigger, settings: &Settings) -> Outcome {
    check_at(app, trigger, settings, SystemTime::now())
}

fn check_at(app: &App, trigger: Trigger, settings: &Settings, now: SystemTime) -> Outcome {
    if settings.no_check_var || settings.config_dir.as_deref().is_some_and(turned_off) {
        return Outcome::TurnedOff;
    }
    let now = unix_seconds(now);
    if trigger == Trigger::AtStart && settings.config_dir.as_deref().is_some_and(|dir| !due(last_check(dir, app.id), now)) {
        return Outcome::NotDue;
    }
    if let Source::Refused(why) = &settings.source {
        return Outcome::Failed(why.clone());
    }
    if let Some(dir) = &settings.config_dir {
        // Recorded before asking, so that a check that fails also waits 24 hours.
        let _ = record_check(dir, app.id, now);
    }
    match fetch(&settings.source, app, settings.timeout) {
        Ok(catalog) => evaluate(app, &catalog),
        Err(why) => Outcome::Failed(why),
    }
}

/// The catalog's text from `source`.
fn fetch(source: &Source, app: &App, timeout: Duration) -> Result<String, String> {
    match source {
        Source::Remote => get(CATALOG_URL, true, app, timeout),
        Source::Loopback(url) => get(url, false, app, timeout),
        Source::File(path) => read_small(path, MAX_CATALOG_BYTES),
        Source::Refused(why) => Err(why.clone()),
    }
}

/// GET `url` with no redirects: HTTPS through the system's proxy settings when `remote`, plain
/// HTTP to loopback without a proxy otherwise.
fn get(url: &str, remote: bool, app: &App, timeout: Duration) -> Result<String, String> {
    // The operating system checks the certificate chain, as craft-update does.
    let tls = ureq::tls::TlsConfig::builder().root_certs(ureq::tls::RootCerts::PlatformVerifier).build();
    let mut config = ureq::Agent::config_builder()
        .tls_config(tls)
        .https_only(remote)
        .max_redirects(0)
        .http_status_as_error(false)
        .timeout_connect(Some(CONNECT_TIMEOUT.min(timeout)))
        .timeout_global(Some(timeout))
        .user_agent(format!("{}/{} (Fortibyte update check)", app.name, app.version));
    if !remote {
        config = config.proxy(None);
    }
    let agent = config.build().new_agent();
    let mut response = agent.get(url).call().map_err(|e| format!("could not read the catalog: {e}"))?;
    let status = response.status();
    if status.is_redirection() {
        return Err(format!("the catalog's address answered with a redirect (HTTP {}), which is refused", status.as_u16()));
    }
    if status.as_u16() != 200 {
        return Err(format!("the catalog's address answered HTTP {}", status.as_u16()));
    }
    let mut bytes = Vec::new();
    response
        .body_mut()
        .as_reader()
        .take(MAX_CATALOG_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| format!("could not read the catalog: {e}"))?;
    if bytes.len() as u64 > MAX_CATALOG_BYTES {
        return Err(format!("the catalog is larger than {MAX_CATALOG_BYTES} bytes"));
    }
    String::from_utf8(bytes).map_err(|_| "the catalog is not UTF-8".to_string())
}

/// Compares `app` with its entry in `catalog`, the catalog's text.
pub fn evaluate(app: &App, catalog: &str) -> Outcome {
    let catalog: Value = match serde_json::from_str(strip_bom(catalog)) {
        Ok(value) => value,
        Err(e) => return Outcome::Failed(format!("the catalog is not valid JSON: {e}")),
    };
    let schema = catalog.get("schema").and_then(Value::as_str);
    if schema != Some(CATALOG_SCHEMA) {
        return Outcome::Failed(format!("the catalog's schema is {schema:?}, not {CATALOG_SCHEMA:?}"));
    }
    let Some(apps) = catalog.get("apps").and_then(Value::as_array) else {
        return Outcome::Failed("the catalog has no list of apps".to_string());
    };
    let Some(entry) = apps.iter().find(|entry| entry.get("id").and_then(Value::as_str) == Some(app.id)) else {
        return Outcome::UpToDate;
    };
    let Some(version) = entry.get("version").and_then(Value::as_str) else {
        return Outcome::Failed(format!("the catalog gives no version of {}", app.name));
    };
    let Ok(latest) = semver::Version::parse(version) else {
        return Outcome::Failed(format!("the catalog's version of {} is not a version: {version:?}", app.name));
    };
    let Ok(current) = semver::Version::parse(app.version) else {
        return Outcome::Failed(format!("{}'s own version is not a version: {:?}", app.name, app.version));
    };
    // Build metadata (`+...`) does not make a version newer.
    if latest.cmp_precedence(&current) != std::cmp::Ordering::Greater {
        return Outcome::UpToDate;
    }
    let release_url = entry.get("release_url").and_then(Value::as_str).unwrap_or_default();
    if !release_page(release_url) {
        return Outcome::Failed(format!("the catalog's release page for {} is not under {RELEASES_PREFIX}", app.name));
    }
    Outcome::Available(Update { name: app.name.to_string(), version: version.to_string(), release_url: release_url.to_string() })
}

/// A page under [`RELEASES_PREFIX`], with no spaces or control characters.
fn release_page(url: &str) -> bool {
    url.len() > RELEASES_PREFIX.len()
        && url.len() <= 2048
        && url.starts_with(RELEASES_PREFIX)
        && !url.chars().any(|c| c.is_whitespace() || c.is_control() || c == '\\')
}

/// A check on its own thread.
pub struct Check {
    receiver: mpsc::Receiver<Outcome>,
    trigger: Trigger,
    finished: bool,
}

impl Check {
    /// Starts [`check`] on a new thread, which calls `wake` when it has the outcome (an app asks
    /// for a repaint there).
    pub fn spawn(app: App, trigger: Trigger, settings: Settings, wake: impl FnOnce() + Send + 'static) -> Check {
        let (sender, receiver) = mpsc::channel();
        let fallback = sender.clone();
        let spawned = std::thread::Builder::new().name("fortibyte-update".to_string()).spawn(move || {
            let outcome = check(&app, trigger, &settings);
            let _ = sender.send(outcome);
            wake();
        });
        if let Err(e) = spawned {
            let _ = fallback.send(Outcome::Failed(format!("could not start the check: {e}")));
        }
        Check { receiver, trigger, finished: false }
    }

    pub fn trigger(&self) -> Trigger {
        self.trigger
    }

    /// The outcome, once, when the thread has it; `None` before and after.
    pub fn poll(&mut self) -> Option<Outcome> {
        if self.finished {
            return None;
        }
        let outcome = match self.receiver.try_recv() {
            Ok(outcome) => outcome,
            Err(mpsc::TryRecvError::Empty) => return None,
            Err(mpsc::TryRecvError::Disconnected) => Outcome::Failed("the check stopped".to_string()),
        };
        self.finished = true;
        Some(outcome)
    }
}

/// The label of the button that opens the release page.
pub const DOWNLOAD: &str = "Download";
/// The label of the button that closes the notice.
pub const DISMISS: &str = "Dismiss";
/// The notice's text while a check on request runs.
pub const CHECKING: &str = "Checking for updates…";
/// The answer to a check on request while checks are turned off.
pub const TURNED_OFF: &str = "Checking for updates is turned off on this computer.";
/// The answer to a check on request in a build that never turned checks on (tests, the web).
pub const NOT_SET_UP: &str = "Checking for updates is not available in this build.";

/// What the notice shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Shown {
    /// A check on request is running.
    Checking,
    /// [`Update::message`], with Download and Dismiss.
    Available(Update),
    /// The answer to a check on request, with Dismiss.
    Message(String),
}

/// The notice an app shows: the check at start, the check on request and their answer. The app
/// calls [`Notice::tick`] each frame and draws [`Notice::shown`].
pub struct Notice {
    app: App,
    settings: Option<Settings>,
    at_start: bool,
    start_decided: bool,
    running: Option<Check>,
    shown: Option<Shown>,
    /// The app's own preference for the check at start ([`at_start_on`]), read by
    /// [`Notice::enable`].
    start_preference: bool,
}

impl Notice {
    /// Checks stay off, and off the network, until [`Notice::enable`].
    pub const fn new(app: App) -> Self {
        Self { app, settings: None, at_start: false, start_decided: false, running: None, shown: None, start_preference: true }
    }

    pub fn app(&self) -> &App {
        &self.app
    }

    /// Turns checks on with `settings` ([`Settings::from_env`] in the desktop app). `at_start`:
    /// the first [`Notice::tick`] starts the check at start. Reads the app's own preference
    /// ([`Notice::start_preference`]) from the configuration folder.
    pub fn enable(&mut self, settings: Settings, at_start: bool) {
        self.start_preference = settings.config_dir.as_deref().is_none_or(|dir| at_start_on(dir, self.app.id));
        self.settings = Some(settings);
        self.at_start = at_start;
    }

    /// The app's own preference for the check at start, as [`Notice::enable`] read it or
    /// [`Notice::set_start_preference`] changed it. An app without a preference of its own passes
    /// it to [`Notice::tick`] as `allowed`.
    pub fn start_preference(&self) -> bool {
        self.start_preference
    }

    /// Changes the app's own preference and writes it ([`set_at_start`]); it counts from the next
    /// start. Without a configuration folder it lasts until the app closes, and this says so.
    pub fn set_start_preference(&mut self, on: bool) -> Result<(), String> {
        self.start_preference = on;
        match self.settings.as_ref().and_then(|settings| settings.config_dir.as_deref()) {
            Some(dir) => set_at_start(dir, self.app.id, on),
            None => Err("no configuration folder to keep the preference in".to_string()),
        }
    }

    pub fn enabled(&self) -> bool {
        self.settings.is_some()
    }

    /// The settings [`Notice::enable`] gave.
    pub fn settings(&self) -> Option<&Settings> {
        self.settings.as_ref()
    }

    /// Whether [`Notice::enable`] asked for the check at start.
    pub fn checks_at_start(&self) -> bool {
        self.at_start
    }

    /// Help ▸ Check for updates: shows "Checking for updates…" and asks, regardless of the 24
    /// hours. A check already running is left to finish unheard.
    pub fn check_now(&mut self, wake: impl FnOnce() + Send + 'static) {
        match &self.settings {
            Some(settings) => {
                self.running = Some(Check::spawn(self.app, Trigger::OnRequest, settings.clone(), wake));
                self.shown = Some(Shown::Checking);
            }
            None => self.shown = Some(Shown::Message(NOT_SET_UP.to_string())),
        }
    }

    /// Once a frame. The first call starts the check at start if checks are on, `at_start` was
    /// asked and `allowed` (the app's own preference, read at start); later calls pick up the
    /// outcome.
    pub fn tick(&mut self, allowed: bool, wake: impl FnOnce() + Send + 'static) {
        if !self.start_decided {
            self.start_decided = true;
            if let Some(settings) = self.settings.as_ref().filter(|_| self.at_start && allowed) {
                self.running = Some(Check::spawn(self.app, Trigger::AtStart, settings.clone(), wake));
            }
        }
        let Some(check) = self.running.as_mut() else { return };
        let Some(outcome) = check.poll() else { return };
        let trigger = check.trigger();
        self.running = None;
        self.shown = match (outcome, trigger) {
            (Outcome::Available(update), _) => Some(Shown::Available(update)),
            // At start, only a newer version is worth a word.
            (_, Trigger::AtStart) => self.shown.take(),
            (Outcome::UpToDate | Outcome::NotDue, Trigger::OnRequest) => {
                Some(Shown::Message(format!("{} {} is the newest version.", self.app.name, self.app.version)))
            }
            (Outcome::TurnedOff, Trigger::OnRequest) => Some(Shown::Message(TURNED_OFF.to_string())),
            (Outcome::Failed(why), Trigger::OnRequest) => Some(Shown::Message(format!("Could not check for updates: {why}"))),
        };
    }

    /// A check is running.
    pub fn busy(&self) -> bool {
        self.running.is_some()
    }

    pub fn shown(&self) -> Option<&Shown> {
        self.shown.as_ref()
    }

    /// Dismiss: closes the notice, and forgets a check on request still running.
    pub fn dismiss(&mut self) {
        if matches!(self.shown, Some(Shown::Checking)) {
            self.running = None;
        }
        self.shown = None;
    }

    /// Download: asks Fortibyte Studio to update the app, and says so in the notice. Where the app
    /// was not installed by Fortibyte Studio, or it does not start, the notice closes and this
    /// returns the page to open.
    pub fn download(&mut self) -> Option<String> {
        self.download_with(std::env::current_exe().ok().as_deref(), start_studio)
    }

    fn download_with(&mut self, exe: Option<&Path>, start: impl FnOnce(&Path, &str) -> std::io::Result<()>) -> Option<String> {
        match self.shown.take() {
            Some(Shown::Available(update)) => {
                let studio = exe.and_then(|exe| studio_of(exe, &self.app));
                if studio.is_some_and(|studio| start(&studio, self.app.id).is_ok()) {
                    let name = self.app.name;
                    self.shown = Some(Shown::Message(format!("Fortibyte Studio updates {name}. Save your work and close {name} to finish.")));
                    return None;
                }
                Some(update.release_url)
            }
            other => {
                self.shown = other;
                None
            }
        }
    }
}

/// The file Fortibyte Studio leaves in the folder of each app it installs, with the app's name.
const MARKER_FILE: &str = ".fortibyte-app";
/// Fortibyte Studio in the suite folder, beside the folders of the apps.
const STUDIO: &str = if cfg!(windows) {
    "fortibyte-studio.exe"
} else if cfg!(target_os = "macos") {
    "Fortibyte Studio.app"
} else {
    "fortibyte-studio"
};

/// The Fortibyte Studio that installed `app`, whose program is `exe`.
fn studio_of(exe: &Path, app: &App) -> Option<PathBuf> {
    let folder = exe.ancestors().skip(1).find(|folder| {
        folder.file_name() == Some(OsStr::new(app.id)) && read_small(&folder.join(MARKER_FILE), 256).is_ok_and(|name| name.trim() == app.name)
    })?;
    let studio = folder.parent()?.join(STUDIO);
    let there = if cfg!(target_os = "macos") { studio.is_dir() } else { studio.is_file() };
    there.then_some(studio)
}

/// Starts Fortibyte Studio with the request to update the app `id`. If it is already open, that
/// one takes the request.
fn start_studio(studio: &Path, id: &str) -> std::io::Result<()> {
    use std::process::{Command, Stdio};
    let mut command = if cfg!(target_os = "macos") {
        let mut open = Command::new("/usr/bin/open");
        open.arg("-n").arg(studio).arg("--args");
        open
    } else {
        Command::new(studio)
    };
    if let Some(suite) = studio.parent() {
        command.current_dir(suite);
    }
    let mut child = command.args(["--update", id]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn()?;
    // Unix keeps a process that ended until somebody asks about it.
    std::thread::spawn(move || child.wait());
    Ok(())
}

#[cfg(test)]
mod tests;
