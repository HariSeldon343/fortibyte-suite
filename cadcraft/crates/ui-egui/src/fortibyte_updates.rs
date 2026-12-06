//! The Fortibyte update notice, through `fortibyte-update`: the check at start, at most once a
//! day, and Help ▸ Check for Updates. A newer version shows a notice in a corner of the window,
//! which leaves the window working: Download opens the release page in the browser, and nothing
//! is downloaded or installed. Checks stay off, and off the network, until the desktop app turns
//! them on ([`CadApp::enable_update_checks`]), so tests never reach it.

use fortibyte_update::{Notice, Settings, Shown};

use crate::CadApp;

/// Disegnobyte in the Fortibyte catalog.
pub const CATALOG_APP: fortibyte_update::App = fortibyte_update::App { id: "cadcraft", name: "Disegnobyte", version: env!("CARGO_PKG_VERSION") };

/// The notice of a new app: off until [`CadApp::enable_update_checks`].
pub(crate) fn notice() -> Notice {
    Notice::new(CATALOG_APP)
}

impl CadApp {
    /// Turns the checks on with this process's environment, the check at start included, as the
    /// desktop app does.
    pub fn enable_update_checks(&mut self) {
        self.enable_update_checks_with(Settings::from_env());
    }

    /// Turns the checks on with `settings` (tests: a catalog on 127.0.0.1 and a temporary folder).
    pub fn enable_update_checks_with(&mut self, settings: Settings) {
        self.update_notice.enable(settings, true);
    }

    /// Help ▸ Check for Updates (the `ui.checkupdates` command, from the window's menu bar or
    /// the macOS one): the next frame asks the catalog; the notice shows the answer.
    pub fn check_for_updates(&mut self) {
        self.update_check_requested = true;
    }

    /// What the update notice shows, if it is open.
    pub fn update_notice(&self) -> Option<&Shown> {
        self.update_notice.shown()
    }

    /// Help ▸ "Check for updates when Disegnobyte starts": the preference, on by default.
    pub fn checks_updates_at_start(&self) -> bool {
        self.update_notice.start_preference()
    }

    /// Turns the check at start on or off from the next start (the `ui.checkupdatesatstart`
    /// command); kept in the configuration folder (`Fortibyte/update-check-apps.json`). A build
    /// that never turned checks on keeps it until it closes.
    pub fn set_checks_updates_at_start(&mut self, on: bool) {
        let _ = self.update_notice.set_start_preference(on);
    }

    /// Once a frame: the check at start on the first, the answers, the notice, and the release
    /// page in the browser on Download.
    pub(crate) fn show_update_notice(&mut self, ctx: &egui::Context) {
        if std::mem::take(&mut self.update_check_requested) {
            self.update_notice.check_now(waker(ctx));
        }
        self.update_notice.tick(self.update_notice.start_preference(), waker(ctx));
        if let Some(url) = show(&mut self.update_notice, ctx) {
            ctx.open_url(egui::OpenUrl::new_tab(url));
        }
    }
}

/// Repaints when a check's thread has its answer.
fn waker(ctx: &egui::Context) -> impl FnOnce() + Send + 'static {
    let ctx = ctx.clone();
    move || ctx.request_repaint()
}

/// Draws `notice` in the bottom-right corner, not modal, and returns the release page when
/// Download was clicked.
pub(crate) fn show(notice: &mut Notice, ctx: &egui::Context) -> Option<String> {
    let shown = notice.shown()?.clone();
    let (mut download, mut dismiss) = (false, false);
    // Above the pages and panels, in the bottom-right corner of the window.
    let corner = ctx.content_rect().right_bottom() - egui::vec2(16.0, 40.0);
    egui::Area::new(egui::Id::new("fortibyte_update_notice"))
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

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;
    use fortibyte_update::testing::{CatalogServer, TempConfig, catalog, release_url};

    use crate::{CadApp, Services};

    fn newer() -> String {
        catalog("cadcraft", "Disegnobyte", "99.0.0", &release_url("disegnobyte-v99.0.0"))
    }

    fn app() -> CadApp {
        let mut app = CadApp::new(cadcraft_engine::Session::default(), Services::default());
        app.run("new", serde_json::json!({})).unwrap();
        app.ui.start_tab = false;
        app
    }

    /// The whole window, started as the desktop app starts, with the catalog on 127.0.0.1.
    fn started(app: CadApp) -> Harness<'static, CadApp> {
        let mut h = Harness::builder().with_size(egui::vec2(1400.0, 900.0)).build_ui_state(
            |ui, app: &mut CadApp| {
                app.logic(&ui.ctx().clone());
                app.ui(ui);
            },
            app,
        );
        h.run_steps(5);
        h
    }

    /// Runs frames until a label contains `text`, then a few more: a new notice is laid out on its
    /// first frame and drawn in its place from the next.
    fn wait_for(h: &mut Harness<'static, CadApp>, text: &str) {
        let deadline = Instant::now() + Duration::from_secs(30);
        while h.query_by_label_contains(text).is_none() {
            h.step();
            assert!(Instant::now() < deadline, "timed out waiting for {text:?}");
            std::thread::sleep(Duration::from_millis(5));
        }
        h.run_steps(3);
    }

    fn run_for(h: &mut Harness<'static, CadApp>, time: Duration) {
        let deadline = Instant::now() + time;
        while Instant::now() < deadline {
            h.step();
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    /// The link the frames after a click asked the browser to open.
    fn opened_url(h: &mut Harness<'static, CadApp>) -> Option<String> {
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

    /// Help ▸ Check for Updates, as the menu bar runs it.
    fn check_from_the_menu(h: &mut Harness<'static, CadApp>) {
        h.state_mut().run("ui.checkupdates", serde_json::Value::Null).unwrap();
        h.run_steps(2);
    }

    #[test]
    fn the_check_at_start_shows_the_notice_and_download_opens_the_release_page() {
        let config = TempConfig::new("disegnobyte-start");
        let server = CatalogServer::start(newer());
        let mut a = app();
        a.enable_update_checks_with(config.settings(&server));
        let mut h = started(a);
        wait_for(&mut h, "Disegnobyte 99.0.0 is available");
        assert_eq!(server.connections(), 1);
        // FORTIBYTE_NOTICE_PNG=<file>: the window with the notice, as a picture.
        if let Some(path) = std::env::var_os("FORTIBYTE_NOTICE_PNG") {
            h.render().expect("the window renders").save(path).expect("the picture is written");
        }
        h.get_by_label("Download").click();
        assert_eq!(opened_url(&mut h).as_deref(), Some(release_url("disegnobyte-v99.0.0").as_str()));
        h.run_steps(2);
        assert!(h.query_by_label_contains("is available").is_none(), "Download closes the notice");
    }

    #[test]
    fn with_the_switch_off_nothing_reaches_the_network() {
        let config = TempConfig::new("disegnobyte-off");
        config.turn_off();
        let server = CatalogServer::start(newer());
        let mut a = app();
        a.enable_update_checks_with(config.settings(&server));
        let mut h = started(a);
        run_for(&mut h, Duration::from_millis(800));
        assert!(h.query_by_label_contains("is available").is_none());
        check_from_the_menu(&mut h);
        wait_for(&mut h, "Checking for updates is turned off");
        assert_eq!(server.connections(), 0, "no request with update-check.json off");
    }

    #[test]
    fn the_menu_check_for_updates_asks_again_after_the_check_at_start() {
        let config = TempConfig::new("disegnobyte-request");
        let server = CatalogServer::start(newer());
        let mut a = app();
        a.enable_update_checks_with(config.settings(&server));
        let mut h = started(a);
        wait_for(&mut h, "Disegnobyte 99.0.0 is available");
        h.get_by_label("Dismiss").click();
        h.run_steps(2);
        assert!(h.state().update_notice().is_none(), "Dismiss closes the notice");
        check_from_the_menu(&mut h);
        wait_for(&mut h, "Disegnobyte 99.0.0 is available");
        assert_eq!(server.connections(), 2, "a check on request ignores the 24 hours");
    }

    /// Unticking Help ▸ "Check for updates when Disegnobyte starts" keeps the next start off the
    /// network; Check for Updates still asks.
    #[test]
    fn the_start_box_keeps_the_next_start_off_the_network() {
        let config = TempConfig::new("disegnobyte-pref");
        let server = CatalogServer::start(newer());
        let mut a = app();
        a.ui.in_window_menu = true;
        a.enable_update_checks_with(config.settings(&server));
        assert!(a.checks_updates_at_start(), "on by default");
        let mut h = started(a);
        wait_for(&mut h, "Disegnobyte 99.0.0 is available");
        h.get_by_label("Dismiss").click();
        h.run_steps(2);
        // The menu bar's Help, below the toolbar's Help button.
        {
            let help = h.query_all_by_label("Help").max_by(|a, b| a.rect().min.y.total_cmp(&b.rect().min.y)).expect("Help");
            help.click();
        }
        h.run_steps(2);
        h.get_by_label("Check for updates when Disegnobyte starts").click();
        h.run_steps(2);
        assert!(!h.state().checks_updates_at_start());
        assert!(!fortibyte_update::at_start_on(config.path(), "cadcraft"), "kept in the configuration folder");
        // A day later: without this the 24 hours since the first start would keep the next one
        // quiet whatever the preference says.
        std::fs::remove_file(config.path().join(fortibyte_update::FOLDER).join(fortibyte_update::STATE_FILE)).unwrap();

        // The next start reads the preference and asks nothing.
        let mut b = app();
        b.enable_update_checks_with(config.settings(&server));
        assert!(!b.checks_updates_at_start());
        let mut h = started(b);
        run_for(&mut h, Duration::from_millis(800));
        assert_eq!(server.connections(), 1, "nothing is asked at the next start");
        assert!(h.query_by_label_contains("is available").is_none());
        check_from_the_menu(&mut h);
        wait_for(&mut h, "Disegnobyte 99.0.0 is available");
        assert_eq!(server.connections(), 2, "a check on request still asks");
    }

    /// The command typed or run by an agent sets the preference, or flips it without `on`.
    #[test]
    fn the_ui_checkupdatesatstart_command_sets_the_preference() {
        let config = TempConfig::new("disegnobyte-pref-command");
        let server = CatalogServer::start(newer());
        let mut a = app();
        a.enable_update_checks_with(config.settings(&server));
        assert_eq!(a.run("ui.checkupdatesatstart", serde_json::json!({"on": false})), Ok(serde_json::json!({"on": false})));
        assert!(!fortibyte_update::at_start_on(config.path(), "cadcraft"));
        assert_eq!(a.run("ui.checkupdatesatstart", serde_json::Value::Null), Ok(serde_json::json!({"on": true})));
        assert!(fortibyte_update::at_start_on(config.path(), "cadcraft"));
    }

    #[test]
    fn without_the_desktop_start_nothing_is_asked() {
        let mut h = started(app());
        run_for(&mut h, Duration::from_millis(300));
        assert!(h.state().update_notice().is_none());
        check_from_the_menu(&mut h);
        wait_for(&mut h, "not available in this build");
    }

    /// Help ▸ Check for Updates is in the menu table that the window's and the macOS menu bars show.
    #[test]
    fn help_lists_check_for_updates_before_about() {
        let help: Vec<&str> = crate::menus::UI_COMMANDS.iter().filter(|c| c.2.first() == Some(&"Help")).map(|c| c.0).collect();
        let check = help.iter().position(|id| *id == "ui.checkupdates").expect("Help ▸ Check for Updates");
        let about = help.iter().position(|id| *id == "ui.dialog.about").expect("Help ▸ About");
        assert!(check < about, "{help:?}");
    }

    /// The command typed or run by an agent asks too.
    #[test]
    fn the_ui_checkupdates_command_asks() {
        let config = TempConfig::new("disegnobyte-command");
        let server = CatalogServer::start(newer());
        let mut a = app();
        a.enable_update_checks_with(config.settings(&server));
        let mut h = started(a);
        wait_for(&mut h, "Disegnobyte 99.0.0 is available");
        h.get_by_label("Dismiss").click();
        h.run_steps(2);
        h.state_mut().run("ui.checkupdates", serde_json::json!({})).unwrap();
        wait_for(&mut h, "Disegnobyte 99.0.0 is available");
        assert_eq!(server.connections(), 2);
    }
}
