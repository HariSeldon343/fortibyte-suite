//! Software updates, through `fortibyte-update`: the check at start (at most once a day, and only
//! while Help ▸ "Check for updates when Lucebyte starts" is ticked), Help ▸ Check for Updates, and
//! a notice in a corner of the window with Download, which opens the release page in the browser.
//! Nothing is downloaded or installed: craft-update's installer stays off in this edition, and the
//! notice leaves the window working.
//!
//! A Nightly is updated by the Launcher, never by this app: the desktop app never turns its checks
//! on, the Help items are left out of its menu, and a command still says who updates it.

use serde_json::Value;

use crate::LightcraftApp;

/// Lucebyte in the Fortibyte catalog.
#[cfg(not(target_arch = "wasm32"))]
pub const CATALOG_APP: fortibyte_update::App = fortibyte_update::App { id: "lightcraft", name: "Lucebyte", version: env!("CARGO_PKG_VERSION") };

pub(crate) struct Runtime {
    /// Off, and off the network, until the desktop app turns it on, so tests never reach it.
    #[cfg(not(target_arch = "wasm32"))]
    notice: fortibyte_update::Notice,
    #[cfg(not(target_arch = "wasm32"))]
    check_requested: bool,
    /// The context of the last frame, to wake the UI when a check is queued from a menu callback.
    #[cfg(not(target_arch = "wasm32"))]
    repaint: Option<egui::Context>,
    /// A requested check's result dialog is showing.
    #[cfg(target_arch = "wasm32")]
    pub(crate) manual_window_open: bool,
    #[cfg(target_arch = "wasm32")]
    pub(crate) status_message: Option<String>,
}

impl Default for Runtime {
    fn default() -> Self {
        Self {
            #[cfg(not(target_arch = "wasm32"))]
            notice: fortibyte_update::Notice::new(CATALOG_APP),
            #[cfg(not(target_arch = "wasm32"))]
            check_requested: false,
            #[cfg(not(target_arch = "wasm32"))]
            repaint: None,
            #[cfg(target_arch = "wasm32")]
            manual_window_open: false,
            #[cfg(target_arch = "wasm32")]
            status_message: None,
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl LightcraftApp {
    /// Turns the checks on with this process's environment, as the desktop app does; `on`: the
    /// first frame starts the check at start, unless the preference says not to. A Nightly stays off.
    pub fn set_startup_update_check(&mut self, on: bool) {
        if crate::channel::is_nightly() {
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

    /// Nothing to install in this edition: Download opens the release page instead. Kept for the
    /// desktop host's exit path, which calls it on macOS.
    pub fn start_pending_update(&mut self) {}

    /// What the update notice shows, if it is open.
    pub fn update_notice(&self) -> Option<&fortibyte_update::Shown> {
        self.updates_rt.notice.shown()
    }

    /// Help ▸ "Check for updates when Lucebyte starts": the preference, on by default.
    pub fn checks_updates_at_start(&self) -> bool {
        self.updates_rt.notice.start_preference()
    }

    /// Turns the check at start on or off from the next start; kept in the configuration folder
    /// (`Fortibyte/update-check-apps.json`).
    pub fn set_checks_updates_at_start(&mut self, on: bool) {
        let _ = self.updates_rt.notice.set_start_preference(on);
    }
}

/// The notice is not modal: shortcuts always reach the library behind it.
pub(crate) fn blocks_input(app: &LightcraftApp) -> bool {
    let _ = app;
    false
}

pub(crate) fn check(app: &mut LightcraftApp) -> Result<Value, String> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        if crate::channel::is_nightly() {
            // Also keeps a command-palette or shortcut invocation from asking the catalog.
            return Err("Lucebyte Nightly is updated by the Fortibyte Studio".into());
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
        app.updates_rt.status_message = Some("Update check is not supported in the web browser.".into());
        Ok(Value::Null)
    }
}

/// Help ▸ "Check for updates when Lucebyte starts": `{on?: bool}`, a toggle without it.
pub(crate) fn set_check_at_start(app: &mut LightcraftApp, p: &Value) -> Result<Value, String> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        if crate::channel::is_nightly() {
            return Err("Lucebyte Nightly is updated by the Fortibyte Studio".into());
        }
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
pub(crate) fn tick(app: &mut LightcraftApp, ctx: &egui::Context) {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let rt = &mut app.updates_rt;
        rt.repaint = Some(ctx.clone());
        if std::mem::take(&mut rt.check_requested) {
            rt.notice.check_now(waker(ctx));
        }
        rt.notice.tick(rt.notice.start_preference(), waker(ctx));
    }
    #[cfg(target_arch = "wasm32")]
    let _ = (app, ctx);
}

pub(crate) fn show(app: &mut LightcraftApp, ctx: &egui::Context) {
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(url) = show_notice(&mut app.updates_rt.notice, ctx) {
        // Through the host's `open_url` service, as Help's links open.
        if let Err(e) = crate::links::open(app, &url) {
            log::warn!("Download could not open {url}: {e}");
        }
    }

    #[cfg(target_arch = "wasm32")]
    if app.updates_rt.manual_window_open {
        let mut open = true;
        let shown = egui::Window::new(crate::i18n::tr("Lucebyte Updates"))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .pivot(egui::Align2::CENTER_CENTER)
            .default_pos(ctx.content_rect().center())
            .show(ctx, |ui| {
                if let Some(msg) = &app.updates_rt.status_message {
                    ui.label(msg);
                }
                ui.add_space(8.0);
                if ui.button(crate::i18n::tr("OK")).clicked() {
                    app.updates_rt.manual_window_open = false;
                }
            });
        if let Some(w) = &shown {
            crate::widgets::announce_dialog(ctx, &w.response, crate::widgets::Modal::Window);
        }
        if !open {
            app.updates_rt.manual_window_open = false;
        }
    }
}

/// Draws `notice` in the bottom-right corner, not modal, and returns the release page when
/// Download was clicked. The buttons are automation targets (`updateNotice.download`,
/// `updateNotice.dismiss`).
#[cfg(not(target_arch = "wasm32"))]
fn show_notice(notice: &mut fortibyte_update::Notice, ctx: &egui::Context) -> Option<String> {
    use fortibyte_update::Shown;
    let shown = notice.shown()?.clone();
    let (mut download, mut dismiss) = (false, false);
    // Above the library and the panels, in the bottom-right corner of the window.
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
                    if matches!(shown, Shown::Available(_)) {
                        let r = ui.button(fortibyte_update::DOWNLOAD);
                        crate::widgets::register_response("updateNotice.download", r.rect, &r);
                        download = r.clicked();
                    }
                    let r = ui.button(fortibyte_update::DISMISS);
                    crate::widgets::register_response("updateNotice.dismiss", r.rect, &r);
                    dismiss = r.clicked();
                });
            });
        });
    if download {
        return notice.download();
    }
    if dismiss {
        notice.dismiss();
    }
    None
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, Instant};

    use fortibyte_update::testing::{CatalogServer, Reply, TempConfig, catalog, release_url};
    use lightcraft_engine::Session;
    use serde_json::json;

    use super::*;
    use crate::headless::Headless;
    use crate::menus::menubar::{MenuNode, checked, menu_bar};

    const COMMAND: &str = "app.checkForUpdates";
    const AT_START: &str = "app.checkForUpdatesAtStart";
    const T: Duration = Duration::from_secs(10);

    fn newer() -> String {
        catalog("lightcraft", "Lucebyte", "99.0.0", &release_url("lucebyte-v99.0.0"))
    }

    /// The pages the app asked the browser to open.
    type Opened = Arc<Mutex<Vec<String>>>;

    /// The app, reading the catalog from `server` and keeping its files in `config`; `at_start`:
    /// the desktop app's check at start. Links go to `opened` instead of the browser.
    fn app(config: &TempConfig, server: &CatalogServer, at_start: bool, opened: &Opened) -> LightcraftApp {
        let o = opened.clone();
        let services = crate::Services {
            png: None,
            open_url: Some(Box::new(move |u: &str| {
                o.lock().unwrap().push(u.to_string());
                Ok(())
            })),
            ..Default::default()
        };
        let mut app = LightcraftApp::new(Session::new(), services);
        app.set_update_settings(config.settings(server));
        app.set_startup_update_check(at_start);
        app
    }

    /// The whole window, headless, as the desktop shows it.
    fn window(config: &TempConfig, server: &CatalogServer, at_start: bool, opened: &Opened) -> Headless {
        let mut h = Headless::new(app(config, server, at_start, opened), [1440.0, 900.0], 1.0);
        // Fonts land on the second frame; menus and the notice are clicked in a settled layout.
        h.step();
        h.settle(Duration::from_secs(5));
        h
    }

    fn painted(h: &Headless, text: &str) -> bool {
        h.painted_text().iter().any(|t| t.contains(text))
    }

    /// Runs frames until the window paints `text`, then a few more: a new notice is laid out on
    /// its first frame and drawn in its place from the next.
    fn wait_for(h: &mut Headless, text: &str) {
        let deadline = Instant::now() + Duration::from_secs(30);
        while !painted(h, text) {
            h.step();
            assert!(Instant::now() < deadline, "timed out waiting for {text:?}");
            std::thread::sleep(Duration::from_millis(5));
        }
        for _ in 0..3 {
            h.step();
        }
    }

    fn run_for(h: &mut Headless, time: Duration) {
        let deadline = Instant::now() + time;
        while Instant::now() < deadline {
            h.step();
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    /// A click on the widget `id`, as a pointer clicks it (`ui.clickWidget`).
    fn click(h: &mut Headless, id: &str) {
        let r = h.request("ui.clickWidget", json!({"id": id}), T);
        assert_eq!(r["ok"], true, "click {id}: {r}");
        for _ in 0..3 {
            h.step();
        }
    }

    /// Help ▸ `id`, chosen with the pointer in the window's menu bar.
    fn menu(h: &mut Headless, id: &str) {
        click(h, "menu:Help");
        click(h, &format!("menuitem:{id}"));
    }

    fn help(app: &LightcraftApp) -> Vec<MenuNode> {
        menu_bar(app).into_iter().find(|(title, _)| title == "Help").map(|(_, items)| items).expect("a Help menu")
    }

    #[test]
    fn default_runtime_is_idle() {
        let rt = Runtime::default();
        assert!(!rt.check_requested);
        assert!(!rt.notice.enabled(), "off, and off the network, until the desktop app turns it on");
        assert!(rt.notice.shown().is_none());
        assert!(!blocks_input(&LightcraftApp::new(Session::new(), Default::default())), "the notice is not modal");
    }

    #[test]
    fn help_lists_check_for_updates_and_its_box_before_about() {
        let app = LightcraftApp::new(Session::new(), Default::default());
        let items = help(&app);
        let at = |id: &str| {
            items
                .iter()
                .position(|n| matches!(n, MenuNode::Item { id: i, .. } if i == id))
                .unwrap_or_else(|| panic!("Help has no {id}: {items:#?}"))
        };
        assert!(at(COMMAND) + 1 == at(AT_START) && at(AT_START) + 1 == at("app.about"), "{items:#?}");
        let MenuNode::Item { label, enabled, checked: mark, .. } = &items[at(COMMAND)] else { unreachable!() };
        assert_eq!((label.as_str(), *enabled, *mark), ("Check for Updates…", true, None));
        let MenuNode::Item { label, enabled, checked: mark, .. } = &items[at(AT_START)] else { unreachable!() };
        assert_eq!((label.as_str(), *enabled, *mark), ("Check for updates when Lucebyte starts", true, Some(true)), "on by default, with its check mark");
        assert_eq!(checked(&app, AT_START), Some(true));
    }

    #[test]
    fn the_check_at_start_shows_the_notice_and_download_opens_the_release_page() {
        let config = TempConfig::new("lucebyte-start");
        let server = CatalogServer::start(newer());
        let opened = Opened::default();
        let mut h = window(&config, &server, true, &opened);
        wait_for(&mut h, "Lucebyte 99.0.0 is available");
        assert_eq!(server.connections(), 1);
        assert!(opened.lock().unwrap().is_empty());
        click(&mut h, "updateNotice.download");
        assert_eq!(opened.lock().unwrap().as_slice(), [release_url("lucebyte-v99.0.0")], "Download opens the release page");
        assert!(!painted(&h, "is available"), "Download closes the notice");
        assert!(h.app.update_notice().is_none());
    }

    #[test]
    fn the_check_at_start_runs_only_when_the_desktop_app_turns_it_on() {
        for on in [false, true] {
            let config = TempConfig::new(if on { "lucebyte-start-on" } else { "lucebyte-start-off" });
            let server = CatalogServer::start(newer());
            let mut h = window(&config, &server, on, &Opened::default());
            run_for(&mut h, Duration::from_millis(800));
            assert_eq!(server.connections(), usize::from(on), "check at start {on}");
        }
    }

    #[test]
    fn help_check_for_updates_reports_its_outcome() {
        let config = TempConfig::new("lucebyte-menu");
        let server = CatalogServer::start(catalog("lightcraft", "Lucebyte", env!("CARGO_PKG_VERSION"), &release_url("x")));
        let mut h = window(&config, &server, false, &Opened::default());
        menu(&mut h, COMMAND);
        wait_for(&mut h, "is the newest version");
        assert_eq!(server.connections(), 1, "the check asked the catalog");
        click(&mut h, "updateNotice.dismiss");
        assert!(!painted(&h, "is the newest version"), "Dismiss closes the notice");

        let failing = CatalogServer::reply(Reply::Raw(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec()));
        h.app.set_update_settings(config.settings(&failing));
        menu(&mut h, COMMAND);
        wait_for(&mut h, "Could not check for updates");
    }

    #[test]
    fn with_the_switch_off_nothing_reaches_the_network() {
        let config = TempConfig::new("lucebyte-off");
        config.turn_off();
        let server = CatalogServer::start(newer());
        let mut h = window(&config, &server, true, &Opened::default());
        run_for(&mut h, Duration::from_millis(800));
        assert!(!painted(&h, "is available"));
        menu(&mut h, COMMAND);
        wait_for(&mut h, "Checking for updates is turned off");
        assert_eq!(server.connections(), 0, "no request with update-check.json off");
    }

    /// Unticking Help ▸ "Check for updates when Lucebyte starts" keeps the next start off the
    /// network; Help ▸ Check for Updates still asks.
    #[test]
    fn the_start_box_keeps_the_next_start_off_the_network() {
        let config = TempConfig::new("lucebyte-pref");
        let server = CatalogServer::start(newer());
        let mut h = window(&config, &server, true, &Opened::default());
        assert!(h.app.checks_updates_at_start(), "on by default");
        wait_for(&mut h, "Lucebyte 99.0.0 is available");
        menu(&mut h, AT_START);
        assert!(!h.app.checks_updates_at_start());
        assert_eq!(checked(&h.app, AT_START), Some(false), "the check mark goes");
        assert!(!fortibyte_update::at_start_on(config.path(), "lightcraft"), "kept in the configuration folder");
        // A day later: without this the 24 hours since the first start would keep the next one
        // quiet whatever the preference says.
        std::fs::remove_file(config.path().join(fortibyte_update::FOLDER).join(fortibyte_update::STATE_FILE)).unwrap();
        drop(h);

        // The next start reads the preference and asks nothing.
        let mut h = window(&config, &server, true, &Opened::default());
        assert!(!h.app.checks_updates_at_start());
        run_for(&mut h, Duration::from_millis(800));
        assert_eq!(server.connections(), 1, "nothing is asked at the next start");
        assert!(!painted(&h, "is available"));
        menu(&mut h, COMMAND);
        wait_for(&mut h, "Lucebyte 99.0.0 is available");
        assert_eq!(server.connections(), 2, "a check on request still asks");
        assert_eq!(h.app.run(AT_START, json!({"on": true})), Ok(json!(true)), "the command takes `on` too");
        assert!(fortibyte_update::at_start_on(config.path(), "lightcraft"));
    }
}
