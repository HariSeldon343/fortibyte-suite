//! The Fortibyte update notice, through `fortibyte-update`: the check at start (at most once a
//! day, and only while Help › "Check for updates when Taglibyte starts" is ticked), Help › Check
//! for Updates…, and a notice in the bottom-right corner of the window with Download, which opens
//! the release page in the browser. Nothing is downloaded or installed, and the notice leaves the
//! window working. A Nightly, which Fortibyte Studio updates, never checks.

use eframe::egui;

use crate::StencilApp;

/// Taglibyte in the Fortibyte catalog.
pub const CATALOG_APP: fortibyte_update::App = fortibyte_update::App {
    id: "stencilcraft",
    name: "Taglibyte",
    version: env!("CARGO_PKG_VERSION"),
};

/// The update notice and what the Help menu asked of it.
pub struct Updates {
    /// Off, and off the network, until the desktop app turns it on, so tests never reach it.
    notice: fortibyte_update::Notice,
    /// Help › Check for Updates… was chosen; the next frame asks.
    check_requested: bool,
    /// A Nightly: Fortibyte Studio updates it, so no check, no notice and no Help items.
    managed: bool,
    /// The context of the last frame, to wake the window when the Help menu queues a check.
    repaint: Option<egui::Context>,
}

impl Default for Updates {
    fn default() -> Self {
        Self {
            notice: fortibyte_update::Notice::new(CATALOG_APP),
            check_requested: false,
            managed: false,
            repaint: None,
        }
    }
}

impl StencilApp {
    /// Turns the checks on with this process's environment, as the desktop app does;
    /// `at_start`: the first frame starts the check at start, unless the preference says not to.
    /// A Nightly stays off.
    pub fn enable_update_checks(&mut self, at_start: bool) {
        if self.updates.managed {
            return;
        }
        let settings = self
            .updates
            .notice
            .settings()
            .cloned()
            .unwrap_or_else(fortibyte_update::Settings::from_env);
        self.updates.notice.enable(settings, at_start);
    }

    /// Reads the catalog with `settings` (tests: a catalog on 127.0.0.1 and a temporary folder).
    #[cfg(test)]
    pub fn set_update_settings(&mut self, settings: fortibyte_update::Settings) {
        let at_start = self.updates.notice.checks_at_start();
        self.updates.notice.enable(settings, at_start);
    }

    /// A Nightly: Fortibyte Studio installs its updates, so nothing is checked and Help shows
    /// neither Check for Updates… nor its box.
    pub fn disable_updates(&mut self) {
        self.updates = Updates {
            managed: true,
            ..Updates::default()
        };
    }

    /// Whether Fortibyte Studio updates this copy (a Nightly).
    pub fn updates_managed(&self) -> bool {
        self.updates.managed
    }

    /// What the update notice shows, if it is open.
    #[cfg(test)]
    pub fn update_notice(&self) -> Option<&fortibyte_update::Shown> {
        self.updates.notice.shown()
    }

    /// Help › "Check for updates when Taglibyte starts": the preference, on by default.
    pub fn checks_updates_at_start(&self) -> bool {
        self.updates.notice.start_preference()
    }

    /// Turns the check at start on or off from the next start; kept in the configuration folder
    /// (`Fortibyte/update-check-apps.json`).
    pub fn set_checks_updates_at_start(&mut self, on: bool) {
        let _ = self.updates.notice.set_start_preference(on);
    }

    /// Help › Check for Updates…: the next frame asks the catalog.
    pub(crate) fn check_for_updates(&mut self) {
        if self.updates.managed {
            return;
        }
        self.updates.check_requested = true;
        if let Some(ctx) = &self.updates.repaint {
            ctx.request_repaint();
        }
    }

    /// Each frame: a requested check, the check at start on the first frame, the answers, and
    /// the notice; Download opens the release page in the browser.
    pub(crate) fn update_notice_frame(&mut self, ctx: &egui::Context) {
        let updates = &mut self.updates;
        updates.repaint = Some(ctx.clone());
        if updates.managed {
            return;
        }
        if std::mem::take(&mut updates.check_requested) {
            updates.notice.check_now(waker(ctx));
        }
        updates
            .notice
            .tick(updates.notice.start_preference(), waker(ctx));
        if let Some(url) = show_notice(&mut updates.notice, ctx) {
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
fn show_notice(notice: &mut fortibyte_update::Notice, ctx: &egui::Context) -> Option<String> {
    use fortibyte_update::Shown;
    let shown = notice.shown()?.clone();
    let (mut download, mut dismiss) = (false, false);
    // Above the dock and the status bar, in the bottom-right corner of the window.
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
                    if matches!(shown, Shown::Available(_))
                        && ui.button(fortibyte_update::DOWNLOAD).clicked()
                    {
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
    use egui_kittest::kittest::Queryable as _;
    use fortibyte_update::testing::{CatalogServer, Reply, TempConfig, catalog, release_url};

    use super::*;
    use crate::TopMenuAction as A;

    const CHECK: &str = "Check for Updates…";
    const AT_START: &str = "Check for updates when Taglibyte starts";

    fn newer() -> String {
        catalog(
            "stencilcraft",
            "Taglibyte",
            "99.0.0",
            &release_url("taglibyte-v99.0.0"),
        )
    }

    /// The whole window, reading the catalog from `server` and keeping its files in `config`;
    /// `at_start`: the desktop app's check at start.
    fn harness(
        config: &TempConfig,
        server: &CatalogServer,
        at_start: bool,
    ) -> Harness<'static, StencilApp> {
        let mut app = StencilApp::new(None);
        app.set_update_settings(config.settings(server));
        app.enable_update_checks(at_start);
        let mut h = Harness::builder()
            .with_size([1400.0, 900.0])
            .with_step_dt(0.05)
            .with_context_setup(|ctx| {
                crate::framework::install_headless(ctx).expect("install runtime");
            })
            .build_eframe(move |_cc| app);
        h.run_steps(4);
        h
    }

    /// Runs frames until a label contains `text`, then a few more: a new notice is laid out on
    /// its first frame and drawn in its place from the next.
    fn wait_for(h: &mut Harness<'static, StencilApp>, text: &str) {
        let deadline = Instant::now() + Duration::from_secs(30);
        while h.query_by_label_contains(text).is_none() {
            h.step();
            assert!(Instant::now() < deadline, "timed out waiting for {text:?}");
            std::thread::sleep(Duration::from_millis(5));
        }
        h.run_steps(3);
    }

    fn run_for(h: &mut Harness<'static, StencilApp>, time: Duration) {
        let deadline = Instant::now() + time;
        while Instant::now() < deadline {
            h.step();
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    /// Runs frames until `server` has had `n` connections: the check's thread can start late on
    /// a busy computer.
    fn wait_for_connections(h: &mut Harness<'static, StencilApp>, server: &CatalogServer, n: usize) {
        let deadline = Instant::now() + Duration::from_secs(30);
        while server.connections() < n {
            h.step();
            assert!(
                Instant::now() < deadline,
                "timed out waiting for {n} connection(s), {} so far",
                server.connections()
            );
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    /// The link the frames after a click asked the browser to open.
    fn opened_url(h: &mut Harness<'static, StencilApp>) -> Option<String> {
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

    /// Opens Help in the window's menu bar and chooses the item `label`; the box is a menu item
    /// with a check mark.
    fn help_menu(h: &mut Harness<'static, StencilApp>, label: &str) {
        use egui::accesskit::Role;
        h.get_by_label("Help").click();
        h.run_steps(3);
        let role = if label == AT_START {
            Role::MenuItemCheckBox
        } else {
            Role::MenuItem
        };
        h.get_by_role_and_label(role, label).click();
        h.run_steps(3);
    }

    /// The Help items of the menu table, with their command and check mark.
    fn help_items(app: &StencilApp) -> Vec<(String, Option<A>, Option<bool>)> {
        let menus = crate::menus::build(app);
        let help = menus
            .iter()
            .find(|menu| menu.label() == "Help")
            .expect("a Help menu");
        help.children()
            .unwrap_or_default()
            .iter()
            .filter_map(|entry| entry.item())
            .map(|item| {
                (
                    item.label().to_string(),
                    item.command().copied(),
                    item.checked(),
                )
            })
            .collect()
    }

    #[test]
    fn a_new_app_is_off_the_network() {
        let app = StencilApp::new(None);
        assert!(
            !app.updates.notice.enabled(),
            "off, and off the network, until the desktop app turns it on"
        );
        assert!(!app.updates.check_requested && !app.updates.managed);
        assert!(app.update_notice().is_none());
    }

    #[test]
    fn help_lists_check_for_updates_and_its_box_before_about() {
        let app = StencilApp::new(None);
        let items = help_items(&app);
        let at = |label: &str| {
            items
                .iter()
                .position(|(l, _, _)| l == label)
                .unwrap_or_else(|| panic!("Help has no {label}: {items:?}"))
        };
        assert_eq!(at(CHECK) + 1, at(AT_START), "{items:?}");
        assert_eq!(at(AT_START) + 1, at("About Taglibyte"), "{items:?}");
        assert_eq!(items[at(CHECK)].1, Some(A::HelpCheckForUpdates));
        assert_eq!(items[at(CHECK)].2, None);
        assert_eq!(items[at(AT_START)].1, Some(A::HelpCheckForUpdatesAtStart));
        assert_eq!(
            items[at(AT_START)].2,
            Some(true),
            "on by default, with its check mark"
        );
    }

    #[test]
    fn the_check_at_start_shows_the_notice_and_download_opens_the_release_page() {
        let config = TempConfig::new("taglibyte-start");
        let server = CatalogServer::start(newer());
        let mut h = harness(&config, &server, true);
        wait_for(&mut h, "Taglibyte 99.0.0 is available");
        assert_eq!(server.connections(), 1);
        h.get_by_label("Download").click();
        assert_eq!(
            opened_url(&mut h).as_deref(),
            Some(release_url("taglibyte-v99.0.0").as_str())
        );
        h.run_steps(2);
        assert!(
            h.query_by_label_contains("is available").is_none(),
            "Download closes the notice"
        );
    }

    #[test]
    fn the_check_at_start_runs_only_when_the_desktop_app_turns_it_on() {
        for on in [false, true] {
            let config = TempConfig::new(if on {
                "taglibyte-start-on"
            } else {
                "taglibyte-start-off"
            });
            let server = CatalogServer::start(newer());
            let mut h = harness(&config, &server, on);
            if on {
                wait_for_connections(&mut h, &server, 1);
            }
            run_for(&mut h, Duration::from_millis(800));
            assert_eq!(server.connections(), usize::from(on), "check at start {on}");
        }
    }

    #[test]
    fn help_check_for_updates_reports_its_outcome() {
        let config = TempConfig::new("taglibyte-menu");
        let server = CatalogServer::start(catalog(
            "stencilcraft",
            "Taglibyte",
            env!("CARGO_PKG_VERSION"),
            &release_url("x"),
        ));
        let mut h = harness(&config, &server, false);
        help_menu(&mut h, CHECK);
        wait_for(&mut h, "is the newest version");
        assert_eq!(server.connections(), 1, "the check asked the catalog");

        let failing = CatalogServer::reply(Reply::Raw(
            b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec(),
        ));
        h.state_mut().set_update_settings(config.settings(&failing));
        help_menu(&mut h, CHECK);
        wait_for(&mut h, "Could not check for updates");
        h.get_by_label("Dismiss").click();
        h.run_steps(3);
        assert!(
            h.query_by_label_contains("Could not check for updates")
                .is_none(),
            "Dismiss closes the notice"
        );
    }

    #[test]
    fn with_the_switch_off_nothing_reaches_the_network() {
        let config = TempConfig::new("taglibyte-off");
        config.turn_off();
        let server = CatalogServer::start(newer());
        let mut h = harness(&config, &server, true);
        run_for(&mut h, Duration::from_millis(800));
        assert!(h.query_by_label_contains("is available").is_none());
        help_menu(&mut h, CHECK);
        wait_for(&mut h, "Checking for updates is turned off");
        assert_eq!(
            server.connections(),
            0,
            "no request with update-check.json off"
        );
    }

    /// Unticking Help › "Check for updates when Taglibyte starts" keeps the next start off the
    /// network; Help › Check for Updates… still asks.
    #[test]
    fn the_start_box_keeps_the_next_start_off_the_network() {
        let config = TempConfig::new("taglibyte-pref");
        let server = CatalogServer::start(newer());
        let mut h = harness(&config, &server, true);
        assert!(h.state().checks_updates_at_start(), "on by default");
        wait_for(&mut h, "Taglibyte 99.0.0 is available");
        help_menu(&mut h, AT_START);
        assert!(!h.state().checks_updates_at_start());
        let items = help_items(h.state());
        assert!(
            items
                .iter()
                .any(|(label, _, checked)| label == AT_START && *checked == Some(false)),
            "the check mark goes: {items:?}"
        );
        assert!(
            !fortibyte_update::at_start_on(config.path(), "stencilcraft"),
            "kept in the configuration folder"
        );
        // A day later: without this the 24 hours since the first start would keep the next one
        // quiet whatever the preference says.
        std::fs::remove_file(
            config
                .path()
                .join(fortibyte_update::FOLDER)
                .join(fortibyte_update::STATE_FILE),
        )
        .unwrap();
        drop(h);

        // The next start reads the preference and asks nothing.
        let mut h = harness(&config, &server, true);
        assert!(!h.state().checks_updates_at_start());
        run_for(&mut h, Duration::from_millis(800));
        assert_eq!(server.connections(), 1, "nothing is asked at the next start");
        assert!(h.query_by_label_contains("is available").is_none());
        help_menu(&mut h, CHECK);
        wait_for(&mut h, "Taglibyte 99.0.0 is available");
        assert_eq!(server.connections(), 2, "a check on request still asks");
    }

    /// A Nightly is updated by Fortibyte Studio: no check at start, no check from the menu, and
    /// Help shows neither item.
    #[test]
    fn the_nightly_never_checks() {
        let config = TempConfig::new("taglibyte-nightly");
        let server = CatalogServer::start(newer());
        let mut app = StencilApp::new(None);
        app.set_update_settings(config.settings(&server));
        app.enable_update_checks(true);
        app.disable_updates();
        app.enable_update_checks(true);
        assert!(app.updates_managed());
        let items = help_items(&app);
        assert!(
            !items
                .iter()
                .any(|(label, _, _)| label == CHECK || label == AT_START),
            "{items:?}"
        );
        app.handle_menu_action(A::HelpCheckForUpdates);
        let ctx = egui::Context::default();
        for _ in 0..20 {
            app.update_notice_frame(&ctx);
            std::thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(server.connections(), 0, "a Nightly never checks");
        assert!(app.update_notice().is_none());
    }
}
