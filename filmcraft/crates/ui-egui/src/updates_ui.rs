//! Software updates, through `fortibyte-update`: the check at start (at most once a day, and only
//! while Help ▸ "Check for updates when Videobyte starts" is ticked), Help ▸ Check for Updates, and
//! a notice in a corner of the window with Download, which opens the release page in the browser.
//! Nothing is downloaded or installed: craft-update's installer stays off in this edition, and the
//! notice leaves the window working. A Nightly, which Fortibyte Studio updates, never checks.

use serde_json::Value;

use crate::FilmcraftApp;

/// Videobyte in the Fortibyte catalog.
#[cfg(not(target_arch = "wasm32"))]
pub const CATALOG_APP: fortibyte_update::App = fortibyte_update::App { id: "filmcraft", name: "Videobyte", version: env!("CARGO_PKG_VERSION") };

pub(crate) struct Runtime {
    /// Off, and off the network, until the desktop app turns it on, so tests never reach it.
    #[cfg(not(target_arch = "wasm32"))]
    notice: fortibyte_update::Notice,
    /// The Nightly channel is updated by Fortibyte Studio: no check and no notice.
    #[cfg(not(target_arch = "wasm32"))]
    disabled: bool,
    #[cfg(not(target_arch = "wasm32"))]
    check_requested: bool,
    /// The context of the last frame, to wake the UI when a check is queued from a menu callback.
    #[cfg(not(target_arch = "wasm32"))]
    repaint: Option<egui::Context>,
    /// The web build has no update check; its Help ▸ Check for Updates opens a window that says so.
    #[cfg(target_arch = "wasm32")]
    pub(crate) manual_window_open: bool,
}

impl Default for Runtime {
    fn default() -> Self {
        Self {
            #[cfg(not(target_arch = "wasm32"))]
            notice: fortibyte_update::Notice::new(CATALOG_APP),
            #[cfg(not(target_arch = "wasm32"))]
            disabled: false,
            #[cfg(not(target_arch = "wasm32"))]
            check_requested: false,
            #[cfg(not(target_arch = "wasm32"))]
            repaint: None,
            #[cfg(target_arch = "wasm32")]
            manual_window_open: false,
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl FilmcraftApp {
    /// Turns the checks on with this process's environment, as the desktop app does; `on`: the
    /// first frame starts the check at start, unless the preference says not to. A Nightly stays
    /// off.
    pub fn set_startup_update_check(&mut self, on: bool) {
        if self.updates_rt.disabled {
            return;
        }
        let settings = self.updates_rt.notice.settings().cloned().unwrap_or_else(fortibyte_update::Settings::from_env);
        self.updates_rt.notice.enable(settings, on);
    }

    /// Reads the catalog with `settings` (tests: a catalog on 127.0.0.1 and a temporary folder).
    pub fn set_update_settings(&mut self, settings: fortibyte_update::Settings) {
        let at_start = self.updates_rt.notice.checks_at_start();
        self.updates_rt.notice.enable(settings, at_start);
    }

    /// Turns the checks off: a Nightly build is updated by Fortibyte Studio, and offering stable
    /// releases here would replace it with a different channel.
    pub fn disable_updates(&mut self) {
        self.updates_rt.disabled = true;
        self.updates_rt.notice = fortibyte_update::Notice::new(CATALOG_APP);
        self.updates_rt.check_requested = false;
    }

    /// What the update notice shows, if it is open.
    pub fn update_notice(&self) -> Option<&fortibyte_update::Shown> {
        self.updates_rt.notice.shown()
    }

    /// Help ▸ "Check for updates when Videobyte starts": the preference, on by default.
    pub fn checks_updates_at_start(&self) -> bool {
        self.updates_rt.notice.start_preference()
    }

    /// Turns the check at start on or off from the next start; kept in the configuration folder
    /// (`Fortibyte/update-check-apps.json`).
    pub fn set_checks_updates_at_start(&mut self, on: bool) {
        let _ = self.updates_rt.notice.set_start_preference(on);
    }
}

pub(crate) fn check(app: &mut FilmcraftApp) -> Result<Value, String> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        if app.updates_rt.disabled {
            return Err("Updates are managed by Fortibyte Studio.".into());
        }
        app.updates_rt.check_requested = true;
        if let Some(ctx) = &app.updates_rt.repaint {
            ctx.request_repaint();
        }
        Ok(Value::Null)
    }
    #[cfg(target_arch = "wasm32")]
    {
        app.updates_rt.manual_window_open = true;
        Ok(Value::Null)
    }
}

/// The check mark of Help ▸ "Check for updates when Videobyte starts".
pub(crate) fn checks_at_start(app: &FilmcraftApp) -> bool {
    #[cfg(not(target_arch = "wasm32"))]
    {
        app.checks_updates_at_start()
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _ = app;
        false
    }
}

/// Help ▸ "Check for updates when Videobyte starts": `{on?: bool}`, a toggle without it.
pub(crate) fn set_check_at_start(app: &mut FilmcraftApp, p: &Value) -> Result<Value, String> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let on = p.get("on").and_then(Value::as_bool).unwrap_or(!app.checks_updates_at_start());
        app.set_checks_updates_at_start(on);
        Ok(serde_json::json!(app.checks_updates_at_start()))
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _ = (app, p);
        Err("app.checkForUpdatesAtStart: the web browser has no update check".into())
    }
}

/// Repaints when a check's thread has its answer.
#[cfg(not(target_arch = "wasm32"))]
fn waker(ctx: &egui::Context) -> impl FnOnce() + Send + 'static {
    let ctx = ctx.clone();
    move || ctx.request_repaint()
}

/// Each frame: a requested check, the check at start on the first frame, and the answers.
pub(crate) fn tick(app: &mut FilmcraftApp, ctx: &egui::Context) {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let rt = &mut app.updates_rt;
        rt.repaint = Some(ctx.clone());
        if rt.disabled {
            return;
        }
        if std::mem::take(&mut rt.check_requested) {
            rt.notice.check_now(waker(ctx));
        }
        rt.notice.tick(rt.notice.start_preference(), waker(ctx));
    }
    #[cfg(target_arch = "wasm32")]
    let _ = (app, ctx);
}

pub(crate) fn show(app: &mut FilmcraftApp, ui: &mut egui::Ui) {
    let ctx = ui.ctx().clone();
    #[cfg(not(target_arch = "wasm32"))]
    {
        if app.updates_rt.disabled {
            return;
        }
        // Download opens the page through the desktop host, as every link of the app does.
        if let Some(url) = show_notice(app, &ctx) {
            crate::links::open(app, &ctx, &url);
        }
    }

    #[cfg(target_arch = "wasm32")]
    if app.updates_rt.manual_window_open {
        let mut open = true;
        egui::Window::new(crate::i18n::t("Videobyte Updates"))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .pivot(egui::Align2::CENTER_CENTER)
            .default_pos(ctx.content_rect().center())
            .show(&ctx, |ui| {
                ui.label(crate::i18n::t("Update check is not supported in the web browser."));
                ui.add_space(8.0);
                if ui.button(crate::i18n::t("OK")).clicked() {
                    app.updates_rt.manual_window_open = false;
                }
            });
        if !open {
            app.updates_rt.manual_window_open = false;
        }
    }
}

/// Draws the notice in the bottom-right corner, not modal, and returns the release page when
/// Download was clicked. Automation ids: `updates.notice`, `updates.download`, `updates.dismiss`.
#[cfg(not(target_arch = "wasm32"))]
fn show_notice(app: &mut FilmcraftApp, ctx: &egui::Context) -> Option<String> {
    use fortibyte_update::Shown;
    let shown = app.updates_rt.notice.shown()?.clone();
    let (mut download, mut dismiss) = (false, false);
    let mut elements: Vec<(&str, egui::Rect, String)> = Vec::new();
    // Above the panels and the status bar, in the bottom-right corner of the window.
    let corner = ctx.content_rect().right_bottom() - egui::vec2(16.0, 40.0);
    egui::Area::new(egui::Id::unique("fortibyte_update_notice"))
        .order(egui::Order::Foreground)
        .pivot(egui::Align2::RIGHT_BOTTOM)
        .fixed_pos(corner)
        .constrain(true)
        .show(ctx, |ui| {
            let frame = egui::Frame::popup(ui.style()).show(ui, |ui| {
                ui.set_max_width(360.0);
                let text = match &shown {
                    Shown::Checking => {
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.label(fortibyte_update::CHECKING);
                        });
                        fortibyte_update::CHECKING.to_string()
                    }
                    Shown::Available(update) => {
                        ui.label(egui::RichText::new(update.message()).strong());
                        update.message()
                    }
                    Shown::Message(message) => {
                        ui.label(message.as_str());
                        message.clone()
                    }
                };
                ui.horizontal(|ui| {
                    if matches!(shown, Shown::Available(_)) {
                        let r = ui.button(fortibyte_update::DOWNLOAD);
                        elements.push(("updates.download", r.rect, fortibyte_update::DOWNLOAD.into()));
                        download = r.clicked();
                    }
                    let r = ui.button(fortibyte_update::DISMISS);
                    elements.push(("updates.dismiss", r.rect, fortibyte_update::DISMISS.into()));
                    dismiss = r.clicked();
                });
                text
            });
            elements.insert(0, ("updates.notice", frame.response.rect, frame.inner));
        });
    for (id, rect, label) in elements {
        app.auto.add(id, rect, &label);
    }
    if download {
        return app.updates_rt.notice.download();
    }
    if dismiss {
        app.updates_rt.notice.dismiss();
    }
    None
}

/// Called from `on_exit`. craft-update's installer, which waited here for the app to exit, is off
/// in this edition: Download opens the release page and nothing is left to install.
pub(crate) fn exiting(app: &mut FilmcraftApp) {
    let _ = app;
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, Instant};

    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable as _;
    use filmcraft_engine::Session;
    use fortibyte_update::testing::{CatalogServer, Reply, TempConfig, catalog, release_url};
    use serde_json::json;

    use super::*;

    const COMMAND: &str = "app.checkForUpdates";
    const AT_START: &str = "app.checkForUpdatesAtStart";
    const AT_START_LABEL: &str = "Check for updates when Videobyte starts";

    fn newer() -> String {
        catalog("filmcraft", "Videobyte", "99.0.0", &release_url("videobyte-v99.0.0"))
    }

    /// The whole window, reading the catalog from `server` and keeping its files in `config`;
    /// `at_start`: the desktop app's check at start. The links the app opens land in `opened`.
    fn harness(config: &TempConfig, server: &CatalogServer, at_start: bool, opened: &Arc<Mutex<Vec<String>>>) -> Harness<'static, FilmcraftApp> {
        let mut app = FilmcraftApp::new(Session::default());
        let record = Arc::clone(opened);
        app.hooks.open_url = Some(Box::new(move |url: &str| {
            record.lock().unwrap().push(url.to_owned());
            Ok(())
        }));
        app.set_update_settings(config.settings(server));
        app.set_startup_update_check(at_start);
        let mut h = Harness::builder().with_size(egui::vec2(1600.0, 980.0)).with_step_dt(1.0 / 60.0).build_eframe(move |cc| {
            crate::framework::install_headless(&cc.egui_ctx);
            app
        });
        h.run_steps(2);
        h
    }

    /// Runs frames until a label contains `text`, then a few more: a new notice is laid out on its
    /// first frame and drawn in its place from the next.
    fn wait_for(h: &mut Harness<'static, FilmcraftApp>, text: &str) {
        let deadline = Instant::now() + Duration::from_secs(30);
        while h.query_by_label_contains(text).is_none() {
            h.step();
            assert!(Instant::now() < deadline, "timed out waiting for {text:?}");
            std::thread::sleep(Duration::from_millis(5));
        }
        h.run_steps(3);
    }

    fn run_for(h: &mut Harness<'static, FilmcraftApp>, time: Duration) {
        let deadline = Instant::now() + time;
        while Instant::now() < deadline {
            h.step();
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    /// Runs frames until `server` has had `n` connections: the check's thread can start late on a
    /// busy computer.
    fn wait_for_connections(h: &mut Harness<'static, FilmcraftApp>, server: &CatalogServer, n: usize) {
        let deadline = Instant::now() + Duration::from_secs(30);
        while server.connections() < n {
            h.step();
            assert!(Instant::now() < deadline, "timed out waiting for {n} connection(s), {} so far", server.connections());
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    /// Opens the Help menu of the menu bar and clicks the item whose label contains `label`.
    fn help_menu(h: &mut Harness<'static, FilmcraftApp>, label: &str) {
        h.get_by_label("Help").click();
        h.run_steps(3);
        h.query_by_label_contains(label).unwrap_or_else(|| panic!("Help has no {label:?}")).click();
        h.run_steps(3);
    }

    fn help_ids() -> Vec<String> {
        let app = FilmcraftApp::new(Session::default());
        crate::menus::menu_items(&app).into_iter().filter(|it| it.path.first().map(String::as_str) == Some("Help")).map(|it| it.id).collect()
    }

    #[test]
    fn default_runtime_is_idle() {
        let rt = Runtime::default();
        assert!(!rt.check_requested && !rt.disabled);
        assert!(!rt.notice.enabled(), "off, and off the network, until the desktop app turns it on");
        assert!(rt.notice.shown().is_none());
    }

    #[test]
    fn help_lists_check_for_updates_and_its_box_before_about() {
        let ids = help_ids();
        let at = |id: &str| ids.iter().position(|e| e == id).unwrap_or_else(|| panic!("Help has no {id}: {ids:?}"));
        assert_eq!(at(COMMAND) + 1, at(AT_START), "{ids:?}");
        assert_eq!(at(AT_START) + 1, at("app.about"), "{ids:?}");
        let app = FilmcraftApp::new(Session::default());
        let items = crate::menus::menu_items(&app);
        let item = |id: &str| items.iter().find(|it| it.id == id).cloned().unwrap_or_else(|| panic!("no {id}"));
        assert_eq!(item(COMMAND).label, "Check for Updates…");
        assert_eq!(item(COMMAND).checked, None);
        assert_eq!(item(AT_START).label, AT_START_LABEL);
        assert_eq!(item(AT_START).checked, Some(true), "on by default, with its check mark");
        assert!(item(COMMAND).enabled && item(AT_START).enabled);
    }

    #[test]
    fn the_check_at_start_shows_the_notice_and_download_opens_the_release_page() {
        let config = TempConfig::new("videobyte-start");
        let server = CatalogServer::start(newer());
        let opened = Arc::new(Mutex::new(Vec::new()));
        let mut h = harness(&config, &server, true, &opened);
        wait_for(&mut h, "Videobyte 99.0.0 is available");
        assert_eq!(server.connections(), 1);
        // FORTIBYTE_NOTICE_PNG=<file>: the window with the notice, as a picture.
        if let Some(path) = std::env::var_os("FORTIBYTE_NOTICE_PNG") {
            h.render().expect("the window renders").save(path).expect("the picture is written");
        }
        h.get_by_label("Download").click();
        h.run_steps(3);
        assert_eq!(*opened.lock().unwrap(), [release_url("videobyte-v99.0.0")], "Download opens the release page in the browser");
        assert!(h.query_by_label_contains("is available").is_none(), "Download closes the notice");
    }

    #[test]
    fn the_check_at_start_runs_only_when_the_desktop_app_turns_it_on() {
        for on in [false, true] {
            let config = TempConfig::new(if on { "videobyte-start-on" } else { "videobyte-start-off" });
            let server = CatalogServer::start(newer());
            let mut h = harness(&config, &server, on, &Arc::default());
            if on {
                wait_for_connections(&mut h, &server, 1);
            }
            run_for(&mut h, Duration::from_millis(800));
            assert_eq!(server.connections(), usize::from(on), "check at start {on}");
        }
    }

    #[test]
    fn help_check_for_updates_reports_its_outcome() {
        let config = TempConfig::new("videobyte-menu");
        let server = CatalogServer::start(catalog("filmcraft", "Videobyte", env!("CARGO_PKG_VERSION"), &release_url("x")));
        let mut h = harness(&config, &server, false, &Arc::default());
        help_menu(&mut h, "Check for Updates…");
        wait_for(&mut h, "is the newest version");
        assert_eq!(server.connections(), 1, "the check asked the catalog");

        let failing = CatalogServer::reply(Reply::Raw(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec()));
        h.state_mut().set_update_settings(config.settings(&failing));
        help_menu(&mut h, "Check for Updates…");
        wait_for(&mut h, "Could not check for updates");
        h.get_by_label("Dismiss").click();
        h.run_steps(3);
        assert!(h.query_by_label_contains("Could not check for updates").is_none(), "Dismiss closes the notice");
    }

    #[test]
    fn with_the_switch_off_nothing_reaches_the_network() {
        let config = TempConfig::new("videobyte-off");
        config.turn_off();
        let server = CatalogServer::start(newer());
        let mut h = harness(&config, &server, true, &Arc::default());
        run_for(&mut h, Duration::from_millis(800));
        assert!(h.query_by_label_contains("is available").is_none());
        help_menu(&mut h, "Check for Updates…");
        wait_for(&mut h, "Checking for updates is turned off");
        assert_eq!(server.connections(), 0, "no request with update-check.json off");
    }

    /// Unticking Help ▸ "Check for updates when Videobyte starts" keeps the next start off the
    /// network; Help ▸ Check for Updates still asks.
    #[test]
    fn the_start_box_keeps_the_next_start_off_the_network() {
        let config = TempConfig::new("videobyte-pref");
        let server = CatalogServer::start(newer());
        let opened = Arc::new(Mutex::new(Vec::new()));
        let mut h = harness(&config, &server, true, &opened);
        assert!(h.state().checks_updates_at_start(), "on by default");
        wait_for(&mut h, "Videobyte 99.0.0 is available");
        help_menu(&mut h, AT_START_LABEL);
        assert!(!h.state().checks_updates_at_start());
        let items = crate::menus::menu_items(h.state());
        assert_eq!(items.iter().find(|it| it.id == AT_START).and_then(|it| it.checked), Some(false), "the check mark goes");
        assert!(!fortibyte_update::at_start_on(config.path(), "filmcraft"), "kept in the configuration folder");
        // A day later: without this the 24 hours since the first start would keep the next one
        // quiet whatever the preference says.
        std::fs::remove_file(config.path().join(fortibyte_update::FOLDER).join(fortibyte_update::STATE_FILE)).unwrap();
        drop(h);

        // The next start reads the preference and asks nothing.
        let mut h = harness(&config, &server, true, &opened);
        assert!(!h.state().checks_updates_at_start());
        run_for(&mut h, Duration::from_millis(800));
        assert_eq!(server.connections(), 1, "nothing is asked at the next start");
        assert!(h.query_by_label_contains("is available").is_none());
        help_menu(&mut h, "Check for Updates…");
        wait_for(&mut h, "Videobyte 99.0.0 is available");
        assert_eq!(server.connections(), 2, "a check on request still asks");
        let ctx = h.ctx.clone();
        assert_eq!(crate::menus::invoke(h.state_mut(), &ctx, AT_START, json!({"on": true})), Ok(json!(true)), "the command takes `on` too");
    }

    /// A Nightly build is updated by Fortibyte Studio: no check at start, and Help ▸ Check for
    /// Updates says so instead of asking for a release from another channel.
    #[test]
    fn a_nightly_never_asks_the_catalog() {
        let config = TempConfig::new("videobyte-nightly");
        let server = CatalogServer::start(newer());
        let mut app = FilmcraftApp::new(Session::default());
        app.set_update_settings(config.settings(&server));
        app.set_startup_update_check(true);
        app.disable_updates();
        app.set_startup_update_check(true);
        assert!(check(&mut app).unwrap_err().contains("Fortibyte Studio"));
        let ctx = egui::Context::default();
        for _ in 0..20 {
            tick(&mut app, &ctx);
            std::thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(server.connections(), 0, "a Nightly never checks");
        assert!(app.update_notice().is_none());
    }
}
