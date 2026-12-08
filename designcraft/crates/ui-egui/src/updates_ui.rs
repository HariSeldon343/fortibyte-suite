//! Software updates, through `fortibyte-update`: the check at start (at most once a day, and only
//! while Help ▸ "Check for updates when Paginabyte starts" is ticked), Help ▸ Check for Updates, and
//! a notice in a corner of the window with Download, which opens the release page in the browser.
//! Nothing is downloaded or installed: craft-update's installer stays off in this edition, and the
//! notice leaves the window working. A copy the Launcher installs (the Nightly) never checks.

use serde_json::Value;

use crate::DesignApp;

/// Paginabyte in the Fortibyte catalog.
#[cfg(not(target_arch = "wasm32"))]
pub const CATALOG_APP: fortibyte_update::App = fortibyte_update::App { id: "designcraft", name: "Paginabyte", version: env!("CARGO_PKG_VERSION") };

pub(crate) struct Runtime {
    /// Off, and off the network, until the desktop app turns it on, so tests never reach it.
    #[cfg(not(target_arch = "wasm32"))]
    notice: fortibyte_update::Notice,
    #[cfg(not(target_arch = "wasm32"))]
    check_requested: bool,
    /// The context of the last frame, to wake the UI when a check is queued from a menu callback.
    #[cfg(not(target_arch = "wasm32"))]
    repaint: Option<egui::Context>,
    /// The web build has no updater; its Help ▸ Check for Updates opens a window with a fixed message.
    #[cfg(target_arch = "wasm32")]
    pub(crate) manual_window_open: bool,
    /// A copy whose updates another program installs (a Launcher Nightly): Help ▸ Check for Updates
    /// says so, and no check ever runs.
    #[cfg(not(target_arch = "wasm32"))]
    managed: Option<&'static str>,
    /// The managed-copy message window is open.
    #[cfg(not(target_arch = "wasm32"))]
    managed_window_open: bool,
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
            #[cfg(not(target_arch = "wasm32"))]
            managed: None,
            #[cfg(not(target_arch = "wasm32"))]
            managed_window_open: false,
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl DesignApp {
    /// Turns the checks on with this process's environment, as the desktop app does; `on`: the
    /// first frame starts the check at start, unless the preference says not to. A managed copy
    /// stays off.
    pub fn set_startup_update_check(&mut self, on: bool) {
        if self.updates_rt.managed.is_some() {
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

    /// This copy's updates are installed by `who` (the Launcher for a Nightly): no check, no
    /// notice, and Help ▸ Check for Updates explains who updates it.
    pub fn set_updates_managed(&mut self, who: Option<&'static str>) {
        self.updates_rt.managed = who;
        if who.is_some() {
            self.updates_rt.notice = fortibyte_update::Notice::new(CATALOG_APP);
            self.updates_rt.check_requested = false;
        }
    }

    /// Whether another program installs this copy's updates.
    pub fn updates_managed(&self) -> bool {
        self.updates_rt.managed.is_some()
    }

    /// What the update notice shows, if it is open.
    pub fn update_notice(&self) -> Option<&fortibyte_update::Shown> {
        self.updates_rt.notice.shown()
    }

    /// Help ▸ "Check for updates when Paginabyte starts": the preference, on by default.
    pub fn checks_updates_at_start(&self) -> bool {
        self.updates_rt.notice.start_preference()
    }

    /// Turns the check at start on or off from the next start; kept in the configuration folder
    /// (`Fortibyte/update-check-apps.json`).
    pub fn set_checks_updates_at_start(&mut self, on: bool) {
        let _ = self.updates_rt.notice.set_start_preference(on);
    }
}

pub(crate) fn check(app: &mut DesignApp) -> Result<Value, String> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        if app.updates_rt.managed.is_some() {
            // Explain the Launcher instead of asking for a build that would replace this channel.
            app.updates_rt.managed_window_open = true;
            if let Some(ctx) = &app.updates_rt.repaint {
                ctx.request_repaint();
            }
            return Ok(Value::Null);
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

/// Help ▸ "Check for updates when Paginabyte starts": `{on?: bool}`, a toggle without it.
pub(crate) fn set_check_at_start(app: &mut DesignApp, p: &Value) -> Result<Value, String> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let on = p.get("on").and_then(Value::as_bool).unwrap_or(!app.checks_updates_at_start());
        app.set_checks_updates_at_start(on);
        Ok(serde_json::json!(app.checks_updates_at_start()))
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _ = (app, p);
        Err("help.checkForUpdatesAtStart: the web browser has no update check".into())
    }
}

/// Repaints when a check's thread has its answer.
#[cfg(not(target_arch = "wasm32"))]
fn waker(ctx: &egui::Context) -> impl FnOnce() + Send + 'static {
    let ctx = ctx.clone();
    move || ctx.request_repaint()
}

/// Each frame: a requested check, the check at start on the first frame, and the answers.
pub(crate) fn tick(app: &mut DesignApp, ctx: &egui::Context) {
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

pub(crate) fn show(app: &mut DesignApp, ctx: &egui::Context) {
    #[cfg(not(target_arch = "wasm32"))]
    {
        if let Some(who) = app.updates_rt.managed
            && app.updates_rt.managed_window_open
        {
            let mut open = true;
            let title = crate::i18n::tr(&app.ui.language, "Paginabyte Updates");
            let ok_label = crate::i18n::tr(&app.ui.language, "OK");
            egui::Window::new(title)
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .pivot(egui::Align2::CENTER_CENTER)
                .default_pos(ctx.content_rect().center())
                .show(ctx, |ui| {
                    ui.label(format!("Updates are managed by {who}."));
                    ui.add_space(8.0);
                    if ui.button(ok_label).clicked() {
                        app.updates_rt.managed_window_open = false;
                    }
                });
            if !open {
                app.updates_rt.managed_window_open = false;
            }
        }
        if app.updates_rt.managed.is_some() {
            return;
        }
        if let Some(url) = show_notice(&mut app.updates_rt.notice, ctx) {
            ctx.open_url(egui::OpenUrl::new_tab(url));
        }
    }

    #[cfg(target_arch = "wasm32")]
    if app.updates_rt.manual_window_open {
        let mut open = true;
        let title = crate::i18n::tr(&app.ui.language, "Paginabyte Updates");
        let ok_label = crate::i18n::tr(&app.ui.language, "OK");
        egui::Window::new(title)
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .pivot(egui::Align2::CENTER_CENTER)
            .default_pos(ctx.content_rect().center())
            .show(ctx, |ui| {
                ui.label(crate::i18n::tr(&app.ui.language, "Update check is not supported in the web browser."));
                ui.add_space(8.0);
                if ui.button(ok_label).clicked() {
                    app.updates_rt.manual_window_open = false;
                }
            });
        if !open {
            app.updates_rt.manual_window_open = false;
        }
    }
}

/// Draws `notice` in the bottom-right corner, not modal, and returns the release page when
/// Download was clicked.
#[cfg(not(target_arch = "wasm32"))]
fn show_notice(notice: &mut fortibyte_update::Notice, ctx: &egui::Context) -> Option<String> {
    use fortibyte_update::Shown;
    let shown = notice.shown()?.clone();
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
        return notice.download();
    }
    if dismiss {
        notice.dismiss();
    }
    None
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use std::time::{Duration, Instant};

    use designcraft_engine::Session;
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable as _;
    use fortibyte_update::testing::{CatalogServer, Reply, TempConfig, catalog, release_url};
    use serde_json::json;

    use super::*;

    const COMMAND: &str = "help.checkForUpdates";
    const AT_START: &str = "help.checkForUpdatesAtStart";

    fn newer() -> String {
        catalog("designcraft", "Paginabyte", "99.0.0", &release_url("paginabyte-v99.0.0"))
    }

    /// The whole window, reading the catalog from `server` and keeping its files in `config`;
    /// `at_start`: the desktop app's check at start.
    fn harness(config: &TempConfig, server: &CatalogServer, at_start: bool) -> Harness<'static, DesignApp> {
        let mut app = DesignApp::new(Session::new(), crate::Services::default());
        app.set_update_settings(config.settings(server));
        app.set_startup_update_check(at_start);
        let mut h = Harness::builder().with_size(egui::vec2(1440.0, 900.0)).with_step_dt(1.0 / 60.0).build_ui_state(
            |ui, app: &mut DesignApp| {
                let ctx = ui.ctx().clone();
                app.logic(&ctx);
                app.ui(ui);
            },
            app,
        );
        h.run_steps(2);
        h
    }

    /// Runs frames until a label contains `text`, then a few more: a new notice is laid out on its
    /// first frame and drawn in its place from the next.
    fn wait_for(h: &mut Harness<'static, DesignApp>, text: &str) {
        let deadline = Instant::now() + Duration::from_secs(30);
        while h.query_by_label_contains(text).is_none() {
            h.step();
            assert!(Instant::now() < deadline, "timed out waiting for {text:?}");
            std::thread::sleep(Duration::from_millis(5));
        }
        h.run_steps(3);
    }

    fn run_for(h: &mut Harness<'static, DesignApp>, time: Duration) {
        let deadline = Instant::now() + time;
        while Instant::now() < deadline {
            h.step();
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    /// The link the frames after a click asked the browser to open.
    fn opened_url(h: &mut Harness<'static, DesignApp>) -> Option<String> {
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

    /// The menu item `id` chosen, as the menu bar and the macOS menu choose it.
    fn menu(h: &mut Harness<'static, DesignApp>, id: &str) {
        crate::menus::activate(h.state_mut(), id, &Value::Null);
        h.run_steps(2);
    }

    #[test]
    fn default_runtime_is_idle() {
        let rt = Runtime::default();
        assert!(!rt.check_requested);
        assert!(!rt.notice.enabled(), "off, and off the network, until the desktop app turns it on");
        assert!(rt.notice.shown().is_none());
    }

    #[test]
    fn help_lists_check_for_updates_and_its_box_before_about() {
        let help = crate::menus::MENUS.iter().find(|(menu, _)| *menu == "Help").expect("a Help menu").1;
        let at = |entry: &str| help.iter().position(|e| *e == entry).unwrap_or_else(|| panic!("Help has no {entry}"));
        assert!(at("ui:help.checkForUpdates") < at("ui:help.checkForUpdatesAtStart"));
        assert!(at("ui:help.checkForUpdatesAtStart") < at("ui:help.about"));
        assert_eq!(crate::menus::ui_label(COMMAND).map(|l| l.0), Some("Check for Updates…"));
        assert_eq!(crate::menus::ui_label(AT_START).map(|l| l.0), Some("Check for updates when Paginabyte starts"));
        let app = DesignApp::new(Session::new(), crate::Services::default());
        assert_eq!(crate::menus::checked(&app, AT_START, &Value::Null), Some(true), "on by default, with its check mark");
        assert!(crate::menus::menu_enabled(&app, COMMAND) && crate::menus::menu_enabled(&app, AT_START), "both work from the start screen");
    }

    #[test]
    fn a_managed_copy_never_checks_and_explains_who_updates_it() {
        let config = TempConfig::new("paginabyte-managed");
        let server = CatalogServer::start(newer());
        let mut app = DesignApp::new(Session::new(), crate::Services::default());
        app.set_updates_managed(Some("Fortibyte Studio"));
        app.set_update_settings(config.settings(&server));
        app.set_updates_managed(Some("Fortibyte Studio"));
        app.set_startup_update_check(true);
        assert!(app.updates_managed());
        check(&mut app).unwrap();
        assert!(app.updates_rt.managed_window_open, "Help ▸ Check for Updates explains the Launcher");
        assert!(!app.updates_rt.check_requested, "a managed copy must not ask the catalog");
        let ctx = egui::Context::default();
        for _ in 0..20 {
            tick(&mut app, &ctx);
            std::thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(server.connections(), 0, "a managed copy never checks");
        app.set_updates_managed(None);
        assert!(!app.updates_managed());
    }

    #[test]
    fn the_check_at_start_shows_the_notice_and_download_opens_the_release_page() {
        let config = TempConfig::new("paginabyte-start");
        let server = CatalogServer::start(newer());
        let mut h = harness(&config, &server, true);
        wait_for(&mut h, "Paginabyte 99.0.0 is available");
        assert_eq!(server.connections(), 1);
        // FORTIBYTE_NOTICE_PNG=<file>: the window with the notice, as a picture.
        if let Some(path) = std::env::var_os("FORTIBYTE_NOTICE_PNG") {
            h.render().expect("the window renders").save(path).expect("the picture is written");
        }
        h.get_by_label("Download").click();
        assert_eq!(opened_url(&mut h).as_deref(), Some(release_url("paginabyte-v99.0.0").as_str()));
        h.run_steps(2);
        assert!(h.query_by_label_contains("is available").is_none(), "Download closes the notice");
    }

    #[test]
    fn the_check_at_start_runs_only_when_the_desktop_app_turns_it_on() {
        for on in [false, true] {
            let config = TempConfig::new(if on { "paginabyte-start-on" } else { "paginabyte-start-off" });
            let server = CatalogServer::start(newer());
            let mut h = harness(&config, &server, on);
            run_for(&mut h, Duration::from_millis(800));
            assert_eq!(server.connections(), usize::from(on), "check at start {on}");
        }
    }

    #[test]
    fn help_check_for_updates_reports_its_outcome() {
        let config = TempConfig::new("paginabyte-menu");
        let server = CatalogServer::start(catalog("designcraft", "Paginabyte", env!("CARGO_PKG_VERSION"), &release_url("x")));
        let mut h = harness(&config, &server, false);
        menu(&mut h, COMMAND);
        wait_for(&mut h, "is the newest version");
        assert_eq!(server.connections(), 1, "the check asked the catalog");

        let failing = CatalogServer::reply(Reply::Raw(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec()));
        h.state_mut().set_update_settings(config.settings(&failing));
        menu(&mut h, COMMAND);
        wait_for(&mut h, "Could not check for updates");
    }

    #[test]
    fn with_the_switch_off_nothing_reaches_the_network() {
        let config = TempConfig::new("paginabyte-off");
        config.turn_off();
        let server = CatalogServer::start(newer());
        let mut h = harness(&config, &server, true);
        run_for(&mut h, Duration::from_millis(800));
        assert!(h.query_by_label_contains("is available").is_none());
        menu(&mut h, COMMAND);
        wait_for(&mut h, "Checking for updates is turned off");
        assert_eq!(server.connections(), 0, "no request with update-check.json off");
    }

    /// Unticking Help ▸ "Check for updates when Paginabyte starts" keeps the next start off the
    /// network; Help ▸ Check for Updates still asks.
    #[test]
    fn the_start_box_keeps_the_next_start_off_the_network() {
        let config = TempConfig::new("paginabyte-pref");
        let server = CatalogServer::start(newer());
        let mut h = harness(&config, &server, true);
        assert!(h.state().checks_updates_at_start(), "on by default");
        wait_for(&mut h, "Paginabyte 99.0.0 is available");
        menu(&mut h, AT_START);
        assert!(!h.state().checks_updates_at_start());
        assert_eq!(crate::menus::checked(h.state(), AT_START, &Value::Null), Some(false), "the check mark goes");
        assert!(!fortibyte_update::at_start_on(config.path(), "designcraft"), "kept in the configuration folder");
        // A day later: without this the 24 hours since the first start would keep the next one
        // quiet whatever the preference says.
        std::fs::remove_file(config.path().join(fortibyte_update::FOLDER).join(fortibyte_update::STATE_FILE)).unwrap();
        drop(h);

        // The next start reads the preference and asks nothing.
        let mut h = harness(&config, &server, true);
        assert!(!h.state().checks_updates_at_start());
        run_for(&mut h, Duration::from_millis(800));
        assert_eq!(server.connections(), 1, "nothing is asked at the next start");
        assert!(h.query_by_label_contains("is available").is_none());
        menu(&mut h, COMMAND);
        wait_for(&mut h, "Paginabyte 99.0.0 is available");
        assert_eq!(server.connections(), 2, "a check on request still asks");
        assert_eq!(h.state_mut().run(AT_START, json!({"on": true})), Ok(json!(true)), "the command takes `on` too");
    }
}
