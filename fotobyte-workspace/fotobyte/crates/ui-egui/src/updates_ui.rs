//! Help ▸ Check for Updates and the check at startup, through `fortibyte-update`: the Fortibyte
//! catalog, read at start at most once a day (when Preferences › Automatically Check for Updates
//! is on) and on request. A newer version shows a notice in a corner of the window, which leaves
//! the window working: Download opens the release page in the browser, and nothing is downloaded
//! or installed.

use serde_json::Value;

use crate::PhotocraftApp;

/// Fotobyte in the Fortibyte catalog.
#[cfg(not(target_arch = "wasm32"))]
pub const CATALOG_APP: fortibyte_update::App = fortibyte_update::App { id: "photocraft", name: "Fotobyte", version: env!("CARGO_PKG_VERSION") };

/// The update notice's state (desktop); the web build has none.
pub(crate) struct Runtime {
    /// Off, and off the network, until the desktop app turns it on ([`enable`]), so tests never
    /// reach it.
    #[cfg(not(target_arch = "wasm32"))]
    notice: fortibyte_update::Notice,
    /// The notice was showing at the end of the last pass: `ui.set` closing `updatesOpen` closes it.
    #[cfg(not(target_arch = "wasm32"))]
    was_open: bool,
}

impl Default for Runtime {
    fn default() -> Self {
        Self {
            #[cfg(not(target_arch = "wasm32"))]
            notice: fortibyte_update::Notice::new(CATALOG_APP),
            #[cfg(not(target_arch = "wasm32"))]
            was_open: false,
        }
    }
}

/// Turns the checks on with this process's environment, as the desktop app does, for the stable
/// launch identity only (a nightly has no entry in the catalog).
#[cfg(not(target_arch = "wasm32"))]
pub fn enable(app: &mut PhotocraftApp) {
    if crate::os_window::stable_services_for(crate::os_window::identity()) {
        enable_with(app, fortibyte_update::Settings::from_env());
    }
}

/// Turns the checks on with `settings` (tests: a catalog on 127.0.0.1 and a temporary folder).
#[cfg(not(target_arch = "wasm32"))]
pub fn enable_with(app: &mut PhotocraftApp, settings: fortibyte_update::Settings) {
    app.updates_rt.notice.enable(settings, true);
}

/// What the update notice shows, if it is open.
#[cfg(not(target_arch = "wasm32"))]
pub fn shown(app: &PhotocraftApp) -> Option<&fortibyte_update::Shown> {
    app.updates_rt.notice.shown()
}

/// Repaints when a check's thread has its answer.
#[cfg(not(target_arch = "wasm32"))]
fn waker(ctx: &egui::Context) -> impl FnOnce() + Send + 'static {
    let ctx = ctx.clone();
    move || ctx.request_repaint()
}

/// Help ▸ Check for Updates: asks the catalog now; the notice shows the answer.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn check(app: &mut PhotocraftApp, ctx: &egui::Context, _params: Value) -> Result<Value, String> {
    app.updates_rt.notice.check_now(waker(ctx));
    app.ui.updates_open = true;
    Ok(serde_json::json!({"status": "checking"}))
}

/// Update checks need a desktop install.
#[cfg(target_arch = "wasm32")]
pub(crate) fn check(_app: &mut PhotocraftApp, _ctx: &egui::Context, _params: Value) -> Result<Value, String> {
    Err("Update checks are not available here".into())
}

/// Once per pass: the first starts the check at start when the preference is on; the others pick
/// up the answers.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn tick(app: &mut PhotocraftApp) {
    let allowed = app.session.prefs().general.automatically_check_updates;
    let wake = waker(app.ctx());
    app.updates_rt.notice.tick(allowed, wake);
}

/// The web build has no checker.
#[cfg(target_arch = "wasm32")]
pub(crate) fn tick(_app: &mut PhotocraftApp) {}

/// The web build has no checker.
#[cfg(target_arch = "wasm32")]
pub(crate) fn show(_app: &mut PhotocraftApp, _ctx: &egui::Context) {}

/// The update notice, in the bottom-right corner. Not modal. Runs before `DialogHost::run`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn show(app: &mut PhotocraftApp, ctx: &egui::Context) {
    use fortibyte_update::Shown;
    // `ui.set` with `updatesOpen: false` closed the notice.
    if app.updates_rt.was_open && !app.ui.updates_open {
        app.updates_rt.notice.dismiss();
    }
    if let Some(shown) = app.updates_rt.notice.shown().cloned() {
        let (mut download, mut dismiss) = (false, false);
        // Above the pages and panels, in the bottom-right corner of the window.
        let corner = ctx.content_rect().right_bottom() - egui::vec2(16.0, 40.0);
        egui::Area::new(egui::Id::unique("fortibyte_update_notice"))
            .order(egui::Order::Foreground)
            .pivot(egui::Align2::RIGHT_BOTTOM)
            .fixed_pos(corner)
            .constrain(true)
            .show(ctx, |ui| {
                egui::Frame::popup(ui.style()).show(ui, |ui| {
                    ui.set_max_width(360.0);
                    match &shown {
                        Shown::Checking => {
                            ui.horizontal(|ui| {
                                ui.spinner();
                                ui.label(fortibyte_update::CHECKING);
                            });
                        }
                        Shown::Available(update) => {
                            ui.label(egui::RichText::new(update.message()).strong());
                        }
                        Shown::Message(message) => {
                            ui.label(message.as_str());
                        }
                    }
                    ui.horizontal(|ui| {
                        if matches!(shown, Shown::Available(_)) && ui.button(fortibyte_update::DOWNLOAD).clicked() {
                            download = true;
                        }
                        if ui.button(fortibyte_update::DISMISS).clicked() {
                            dismiss = true;
                        }
                    });
                });
            });
        if download {
            if let Some(url) = app.updates_rt.notice.download() {
                let _ = crate::links::open(app, ctx, &url);
            }
        } else if dismiss {
            app.updates_rt.notice.dismiss();
        }
    }
    let open = app.updates_rt.notice.shown().is_some();
    app.ui.updates_open = open;
    app.updates_rt.was_open = open;
}

/// The notice's text, for `ui.inspect`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn status_message(app: &PhotocraftApp) -> Option<String> {
    use fortibyte_update::Shown;
    Some(match app.updates_rt.notice.shown()? {
        Shown::Checking => fortibyte_update::CHECKING.to_string(),
        Shown::Available(update) => update.message(),
        Shown::Message(message) => message.clone(),
    })
}

/// The web build has no updater, so no message.
#[cfg(target_arch = "wasm32")]
pub(crate) fn status_message(_app: &PhotocraftApp) -> Option<String> {
    None
}

/// Shows `version` as an available version in the notice, as a check at start would, for the
/// snapshot example. Without a catalog: the notice reads a one-entry catalog from a temporary file.
#[cfg(not(target_arch = "wasm32"))]
pub fn preview_release(app: &mut PhotocraftApp, version: &str, url: &str) {
    let catalog = serde_json::json!({
        "schema": fortibyte_update::CATALOG_SCHEMA,
        "apps": [{"id": CATALOG_APP.id, "name": CATALOG_APP.name, "version": version, "release_url": url}]
    });
    let path = std::env::temp_dir().join(format!("fotobyte-preview-catalog-{}.json", std::process::id()));
    if std::fs::write(&path, catalog.to_string()).is_err() {
        return;
    }
    let settings = fortibyte_update::Settings { config_dir: None, source: fortibyte_update::Source::File(path), no_check_var: false, timeout: fortibyte_update::TIMEOUT };
    app.updates_rt.notice.enable(settings, false);
    let ctx = app.ctx().clone();
    let _ = check(app, &ctx, Value::Null);
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while app.updates_rt.notice.busy() && std::time::Instant::now() < deadline {
        std::thread::sleep(std::time::Duration::from_millis(5));
        tick(app);
    }
    app.ui.updates_open = true;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Services, menus};
    use fortibyte_update::testing::{CatalogServer, TempConfig, catalog, release_url};
    use photocraft_engine::Session;
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, Instant};

    fn app() -> Box<PhotocraftApp> {
        PhotocraftApp::new(Session::new(), Services::default())
    }

    fn newer() -> String {
        catalog("photocraft", "Fotobyte", "99.0.0", &release_url("fotobyte-v99.0.0"))
    }

    /// Ticks until the notice's check has finished, at most 20 seconds.
    fn settle(app: &mut PhotocraftApp) {
        let deadline = Instant::now() + Duration::from_secs(20);
        tick(app);
        while app.updates_rt.notice.busy() {
            assert!(Instant::now() < deadline, "the check did not finish");
            std::thread::sleep(Duration::from_millis(5));
            tick(app);
        }
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn manual_check_works_when_automatic_checks_are_off_and_opens_the_notice() {
        let config = TempConfig::new("fotobyte-manual");
        let server = CatalogServer::start(newer());
        let mut app = app();
        enable_with(&mut app, config.settings(&server));
        app.session.edit_prefs(|p| p.general.automatically_check_updates = false);

        settle(&mut app);
        std::thread::sleep(Duration::from_millis(200));
        settle(&mut app);
        assert_eq!(server.connections(), 0, "no automatic check while the preference is off");
        assert!(shown(&app).is_none());

        let ctx = app.ctx().clone();
        menus::invoke(&mut app, &ctx, "help.checkForUpdates", serde_json::json!({})).unwrap();
        assert!(app.ui.updates_open);
        assert_eq!(shown(&app), Some(&fortibyte_update::Shown::Checking));
        settle(&mut app);
        assert_eq!(server.connections(), 1, "the manual check ran");
        assert_eq!(status_message(&app).as_deref(), Some("Fotobyte 99.0.0 is available"));
    }

    #[test]
    fn update_window_is_drivable_and_bad_state_changes_are_atomic() {
        let mut app = app();
        let ctx = app.ctx().clone();
        let call = |app: &mut PhotocraftApp, method: &str, params: Value| {
            let (req, _) = crate::control::ControlRequest::new(method, params);
            match crate::control::handle(app, &ctx, &req) {
                crate::control::Reply::Done(value) => value,
                _ => panic!("expected an immediate reply"),
            }
        };
        assert_eq!(call(&mut app, "ui.set", serde_json::json!({"updatesOpen": true}))["ok"], true);
        let inspected = call(&mut app, "ui.inspect", serde_json::json!({}));
        assert_eq!(inspected["result"]["updatesOpen"], true);
        assert_eq!(inspected["result"]["updates"]["supported"], true);
        assert_eq!(call(&mut app, "ui.set", serde_json::json!({"updatesOpen": false, "maskTarget": "bad"}))["ok"], false);
        assert!(app.ui.updates_open);
        assert_eq!(call(&mut app, "ui.set", serde_json::json!({"updatesOpen": false}))["ok"], true);
        assert!(!app.ui.updates_open);
    }

    #[test]
    fn the_help_menu_has_check_for_updates_ahead_of_about() {
        let app = app();
        let rows = crate::menus::menu_rows(&app);
        let help: Vec<&str> = rows.iter().filter(|row| row.path.first().map(String::as_str) == Some("Help")).map(|row| row.command.id.as_str()).collect();
        let update = help.iter().position(|id| *id == "help.checkForUpdates").expect("Help ▸ Check for Updates");
        let about = help.iter().position(|id| *id == "help.about").expect("Help ▸ About");
        assert!(update < about, "{help:?}");
    }

    /// The whole window (egui_kittest), started as the desktop app starts, with the catalog on
    /// 127.0.0.1 and the browser stood in for by the `open_url` service.
    fn started(config: &TempConfig, server: &CatalogServer) -> (egui_kittest::Harness<'static, Box<PhotocraftApp>>, Arc<Mutex<Vec<String>>>) {
        let opened: Arc<Mutex<Vec<String>>> = Arc::default();
        let record = opened.clone();
        let settings = config.settings(server);
        let h = egui_kittest::Harness::builder().with_size(egui::vec2(1200.0, 800.0)).with_max_steps(64).build_eframe(move |cc| {
            PhotocraftApp::setup_context(&cc.egui_ctx, Default::default());
            let services = Services {
                open_url: Some(Box::new(move |url: &str| {
                    record.lock().unwrap().push(url.to_string());
                    Ok(())
                })),
                ..Default::default()
            };
            let mut app = PhotocraftApp::with_context(cc.egui_ctx.clone(), Session::new(), services);
            enable_with(&mut app, settings);
            app
        });
        (h, opened)
    }

    fn wait_for(h: &mut egui_kittest::Harness<'static, Box<PhotocraftApp>>, text: &str) {
        use egui_kittest::kittest::Queryable as _;
        let deadline = Instant::now() + Duration::from_secs(30);
        while h.query_by_label_contains(text).is_none() {
            h.step();
            assert!(Instant::now() < deadline, "timed out waiting for {text:?}");
            std::thread::sleep(Duration::from_millis(5));
        }
        // A new notice is laid out on its first frame and drawn in its place from the next.
        h.run_steps(3);
    }

    #[test]
    fn the_check_at_start_shows_the_notice_and_download_opens_the_release_page() {
        use egui_kittest::kittest::Queryable as _;
        let config = TempConfig::new("fotobyte-start");
        let server = CatalogServer::start(newer());
        let (mut h, opened) = started(&config, &server);
        wait_for(&mut h, "Fotobyte 99.0.0 is available");
        assert_eq!(server.connections(), 1);
        // FORTIBYTE_NOTICE_PNG=<file>: the window with the notice, as a picture.
        if let Some(path) = std::env::var_os("FORTIBYTE_NOTICE_PNG") {
            h.render().expect("the window renders").save(path).expect("the picture is written");
        }
        h.get_by_label("Download").click();
        h.run_steps(3);
        assert_eq!(*opened.lock().unwrap(), vec![release_url("fotobyte-v99.0.0")]);
        assert!(h.query_by_label_contains("is available").is_none(), "Download closes the notice");
        assert!(!h.state().ui.updates_open);
    }

    #[test]
    fn with_the_switch_off_nothing_reaches_the_network() {
        use egui_kittest::kittest::Queryable as _;
        let config = TempConfig::new("fotobyte-off");
        config.turn_off();
        let server = CatalogServer::start(newer());
        let (mut h, opened) = started(&config, &server);
        let deadline = Instant::now() + Duration::from_millis(800);
        while Instant::now() < deadline {
            h.step();
            std::thread::sleep(Duration::from_millis(5));
        }
        assert!(h.query_by_label_contains("is available").is_none());
        let ctx = h.ctx.clone();
        menus::invoke(h.state_mut(), &ctx, "help.checkForUpdates", serde_json::json!({})).unwrap();
        wait_for(&mut h, "Checking for updates is turned off");
        assert_eq!(server.connections(), 0, "no request with update-check.json off");
        assert!(opened.lock().unwrap().is_empty());
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod profile_tests {
    use crate::os_window::{LaunchIdentity, stable_services_for};

    /// `enable` turns the checks on for the stable identity only.
    #[test]
    fn a_nightly_never_turns_the_checks_on() {
        assert!(stable_services_for(LaunchIdentity::Stable));
        assert!(!stable_services_for(LaunchIdentity::NightlyV1));
    }
}
