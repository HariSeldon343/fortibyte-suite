//! The Fortibyte update notice, through `fortibyte-update`: the check at start, at most once a
//! day, and Automate ▸ Check for Updates, beside About. A newer version shows a notice in a corner
//! of the window, which leaves the window working: Download opens the release page through the
//! host's `open_url`, and nothing is downloaded or installed. Checks stay off, and off the
//! network, until the desktop app turns them on ([`SheetApp::enable_update_checks`]), so tests
//! never reach it.

use fortibyte_update::{Notice, Settings, Shown};

use crate::SheetApp;

/// Cellabyte in the Fortibyte catalog.
pub const CATALOG_APP: fortibyte_update::App = fortibyte_update::App { id: "gridcraft", name: "Cellabyte", version: env!("CARGO_PKG_VERSION") };

/// The notice of a new app: off until [`SheetApp::enable_update_checks`].
pub(crate) fn notice() -> Notice {
    Notice::new(CATALOG_APP)
}

impl SheetApp {
    /// Turns the checks on with this process's environment, the check at start included, as the
    /// desktop app does.
    pub fn enable_update_checks(&mut self) {
        self.enable_update_checks_with(Settings::from_env());
    }

    /// Turns the checks on with `settings` (tests: a catalog on 127.0.0.1 and a temporary folder).
    pub fn enable_update_checks_with(&mut self, settings: Settings) {
        self.update_notice.enable(settings, true);
    }

    /// Automate ▸ Check for Updates: asks the catalog now; the notice shows the answer.
    pub fn check_for_updates(&mut self, ctx: &egui::Context) {
        self.update_notice.check_now(waker(ctx));
    }

    /// What the update notice shows, if it is open.
    pub fn update_notice(&self) -> Option<&Shown> {
        self.update_notice.shown()
    }

    /// Automate ▸ "Check for updates when Cellabyte starts": the preference, on by default.
    pub fn checks_updates_at_start(&self) -> bool {
        self.update_notice.start_preference()
    }

    /// Turns the check at start on or off from the next start; kept in the configuration folder
    /// (`Fortibyte/update-check-apps.json`). A build that never turned checks on keeps it until
    /// it closes.
    pub fn set_checks_updates_at_start(&mut self, on: bool) {
        let _ = self.update_notice.set_start_preference(on);
    }

    /// Once a frame: the check at start on the first, the answers, the notice, and the release
    /// page through the host's `open_url` on Download.
    pub(crate) fn show_update_notice(&mut self, ctx: &egui::Context) {
        self.update_notice.tick(self.update_notice.start_preference(), waker(ctx));
        if let Some(url) = show(&mut self.update_notice, ctx)
            && let Some(open) = &self.services.open_url
        {
            open(&url);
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
    use std::cell::RefCell;
    use std::rc::Rc;
    use std::time::{Duration, Instant};

    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;
    use fortibyte_update::testing::{CatalogServer, TempConfig, catalog, release_url};
    use gridcraft_engine::Session;

    use crate::{Services, SheetApp};

    fn newer() -> String {
        catalog("gridcraft", "Cellabyte", "99.0.0", &release_url("cellabyte-v99.0.0"))
    }

    /// A blank workbook, with the browser stood in for by the host's `open_url`.
    fn app() -> (SheetApp, Rc<RefCell<Vec<String>>>) {
        let opened: Rc<RefCell<Vec<String>>> = Rc::default();
        let record = opened.clone();
        let services = Services { open_url: Some(Box::new(move |url: &str| record.borrow_mut().push(url.to_string()))), ..Default::default() };
        let mut session = Session::new();
        session.new_workbook();
        (SheetApp::new(session, services), opened)
    }

    /// The whole window.
    fn started(app: SheetApp) -> Harness<'static, SheetApp> {
        let mut h = Harness::builder().with_size(egui::vec2(1400.0, 800.0)).build_ui_state(
            |ui, app: &mut SheetApp| {
                app.logic(ui.ctx());
                app.ui(ui);
            },
            app,
        );
        h.run_steps(4);
        h
    }

    /// Runs frames until a label contains `text`, then a few more: a new notice is laid out on its
    /// first frame and drawn in its place from the next.
    fn wait_for(h: &mut Harness<'static, SheetApp>, text: &str) {
        let deadline = Instant::now() + Duration::from_secs(30);
        while h.query_by_label_contains(text).is_none() {
            h.step();
            assert!(Instant::now() < deadline, "timed out waiting for {text:?}");
            std::thread::sleep(Duration::from_millis(5));
        }
        h.run_steps(3);
    }

    fn run_for(h: &mut Harness<'static, SheetApp>, time: Duration) {
        let deadline = Instant::now() + time;
        while Instant::now() < deadline {
            h.step();
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    /// Automate ▸ Check for Updates, clicked.
    fn check_from_the_ribbon(h: &mut Harness<'static, SheetApp>) {
        h.state_mut().ui.ribbon_tab = "Automate".into();
        h.run_steps(3);
        h.get_by_label("Check for Updates").click();
        h.run_steps(2);
    }

    #[test]
    fn the_check_at_start_shows_the_notice_and_download_opens_the_release_page() {
        let config = TempConfig::new("cellabyte-start");
        let server = CatalogServer::start(newer());
        let (mut a, opened) = app();
        a.enable_update_checks_with(config.settings(&server));
        let mut h = started(a);
        wait_for(&mut h, "Cellabyte 99.0.0 is available");
        assert_eq!(server.connections(), 1);
        // FORTIBYTE_NOTICE_PNG=<file>: the window with the notice, as a picture.
        if let Some(path) = std::env::var_os("FORTIBYTE_NOTICE_PNG") {
            h.render().expect("the window renders").save(path).expect("the picture is written");
        }
        h.get_by_label("Download").click();
        h.run_steps(3);
        assert_eq!(*opened.borrow(), vec![release_url("cellabyte-v99.0.0")]);
        assert!(h.query_by_label_contains("is available").is_none(), "Download closes the notice");
    }

    #[test]
    fn with_the_switch_off_nothing_reaches_the_network() {
        let config = TempConfig::new("cellabyte-off");
        config.turn_off();
        let server = CatalogServer::start(newer());
        let (mut a, opened) = app();
        a.enable_update_checks_with(config.settings(&server));
        let mut h = started(a);
        run_for(&mut h, Duration::from_millis(800));
        assert!(h.query_by_label_contains("is available").is_none());
        check_from_the_ribbon(&mut h);
        wait_for(&mut h, "Checking for updates is turned off");
        assert_eq!(server.connections(), 0, "no request with update-check.json off");
        assert!(opened.borrow().is_empty());
    }

    #[test]
    fn automate_check_for_updates_asks_again_after_the_check_at_start() {
        let config = TempConfig::new("cellabyte-request");
        let server = CatalogServer::start(newer());
        let (mut a, _opened) = app();
        a.enable_update_checks_with(config.settings(&server));
        let mut h = started(a);
        wait_for(&mut h, "Cellabyte 99.0.0 is available");
        h.get_by_label("Dismiss").click();
        h.run_steps(2);
        assert!(h.state().update_notice().is_none(), "Dismiss closes the notice");
        check_from_the_ribbon(&mut h);
        wait_for(&mut h, "Cellabyte 99.0.0 is available");
        assert_eq!(server.connections(), 2, "a check on request ignores the 24 hours");
    }

    /// Unticking "Check for updates when Cellabyte starts" keeps the next start off the network;
    /// Automate ▸ Check for Updates still asks.
    #[test]
    fn the_start_box_keeps_the_next_start_off_the_network() {
        let config = TempConfig::new("cellabyte-pref");
        let server = CatalogServer::start(newer());
        let (mut a, _opened) = app();
        a.enable_update_checks_with(config.settings(&server));
        assert!(a.checks_updates_at_start(), "on by default");
        let mut h = started(a);
        wait_for(&mut h, "Cellabyte 99.0.0 is available");
        h.state_mut().ui.ribbon_tab = "Automate".into();
        h.run_steps(3);
        h.get_by_label("Check for updates when Cellabyte starts").click();
        h.run_steps(2);
        assert!(!h.state().checks_updates_at_start());
        assert!(!fortibyte_update::at_start_on(config.path(), "gridcraft"), "kept in the configuration folder");
        // A day later: without this the 24 hours since the first start would keep the next one
        // quiet whatever the preference says.
        std::fs::remove_file(config.path().join(fortibyte_update::FOLDER).join(fortibyte_update::STATE_FILE)).unwrap();

        // The next start reads the preference and asks nothing.
        let (mut b, _opened) = app();
        b.enable_update_checks_with(config.settings(&server));
        assert!(!b.checks_updates_at_start());
        let mut h = started(b);
        run_for(&mut h, Duration::from_millis(800));
        assert_eq!(server.connections(), 1, "nothing is asked at the next start");
        assert!(h.query_by_label_contains("is available").is_none());
        check_from_the_ribbon(&mut h);
        wait_for(&mut h, "Cellabyte 99.0.0 is available");
        assert_eq!(server.connections(), 2, "a check on request still asks");
    }

    #[test]
    fn without_the_desktop_start_nothing_is_asked() {
        let (a, _opened) = app();
        let mut h = started(a);
        run_for(&mut h, Duration::from_millis(300));
        assert!(h.state().update_notice().is_none());
        check_from_the_ribbon(&mut h);
        wait_for(&mut h, "not available in this build");
    }
}
