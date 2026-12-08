//! Software updates, through `fortibyte-update`: the check at start (at most once a day, and only
//! while ? > "Check for updates when Prototipobyte starts" is ticked), ? > Check for updates, and a
//! notice in a corner of the window with Download, which opens the release page in the browser.
//! Nothing is downloaded or installed: craft-update's installer stays off in this edition, and the
//! notice leaves the window working. The Nightly, which the Launcher updates, never checks.

use crate::FigApp;

#[cfg(target_arch = "wasm32")]
use crate::i18n::tr;

/// Prototipobyte in the Fortibyte catalog.
#[cfg(not(target_arch = "wasm32"))]
pub const CATALOG_APP: fortibyte_update::App = fortibyte_update::App { id: "figcraft", name: "Prototipobyte", version: env!("CARGO_PKG_VERSION") };

pub(crate) struct Runtime {
    /// Off, and off the network, until the desktop app turns it on, so tests never reach it.
    #[cfg(not(target_arch = "wasm32"))]
    notice: fortibyte_update::Notice,
    /// The Launcher-managed Nightly: no check, on request or at start.
    #[cfg(not(target_arch = "wasm32"))]
    disabled: bool,
    #[cfg(not(target_arch = "wasm32"))]
    check_requested: bool,
    /// The context of the last frame, to wake the UI when a check is queued from a menu callback.
    #[cfg(not(target_arch = "wasm32"))]
    repaint: Option<egui::Context>,
    /// The result dialog of a manual check is open.
    #[cfg(target_arch = "wasm32")]
    pub(crate) manual_window_open: bool,
    /// The web build has no updater; its only result is that checks are unsupported.
    #[cfg(target_arch = "wasm32")]
    pub(crate) status_message: Option<String>,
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
            #[cfg(target_arch = "wasm32")]
            status_message: None,
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl FigApp {
    /// Turns the checks on with this process's environment, as the desktop app does; `on`: the
    /// first frame starts the check at start, unless the preference says not to. The Nightly
    /// stays off.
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

    /// The desktop app calls this when it exits. Nothing waits there to be installed in this
    /// edition (Download opens the release page), so it does nothing.
    pub fn start_pending_update(&mut self) {}

    /// Never check for an update: the Launcher owns the Nightly's version. The desktop app calls
    /// this before the first frame of a Nightly build.
    pub fn disable_updates(&mut self) {
        self.updates_rt.disabled = true;
        self.updates_rt.notice = fortibyte_update::Notice::new(CATALOG_APP);
        self.updates_rt.check_requested = false;
    }

    /// What the update notice shows, if it is open.
    pub fn update_notice(&self) -> Option<&fortibyte_update::Shown> {
        self.updates_rt.notice.shown()
    }

    /// ? > "Check for updates when Prototipobyte starts": the preference, on by default.
    pub fn checks_updates_at_start(&self) -> bool {
        self.updates_rt.notice.start_preference()
    }

    /// Turns the check at start on or off from the next start; kept in the configuration folder
    /// (`Fortibyte/update-check-apps.json`).
    pub fn set_checks_updates_at_start(&mut self, on: bool) {
        let _ = self.updates_rt.notice.set_start_preference(on);
    }
}

/// ? > Check for updates: the next frame asks the catalog; the notice shows the answer.
pub(crate) fn check(app: &mut FigApp) {
    #[cfg(not(target_arch = "wasm32"))]
    {
        // The Nightly has no check to run (the Launcher updates it).
        if !app.updates_rt.disabled {
            app.updates_rt.check_requested = true;
            if let Some(ctx) = &app.updates_rt.repaint {
                ctx.request_repaint();
            }
        }
    }
    #[cfg(target_arch = "wasm32")]
    {
        app.updates_rt.manual_window_open = true;
        app.updates_rt.status_message = Some(tr("Update check is not supported in the web browser.").to_string());
    }
}

/// ? > "Check for updates when Prototipobyte starts": turns the preference over.
pub(crate) fn toggle_check_at_start(app: &mut FigApp) {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let on = !app.checks_updates_at_start();
        app.set_checks_updates_at_start(on);
    }
    #[cfg(target_arch = "wasm32")]
    let _ = app;
}

/// Repaints when a check's thread has its answer.
#[cfg(not(target_arch = "wasm32"))]
fn waker(ctx: &egui::Context) -> impl FnOnce() + Send + 'static {
    let ctx = ctx.clone();
    move || ctx.request_repaint()
}

/// Each frame: a requested check, the check at start on the first frame, and the answers.
pub(crate) fn tick(app: &mut FigApp, ctx: &egui::Context) {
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

/// One frame of the update notice, in the main window only, then the dialog host.
pub(crate) fn show(app: &mut FigApp, ui: &mut egui::Ui) {
    let ctx = ui.ctx().clone();
    #[cfg(not(target_arch = "wasm32"))]
    {
        if ctx.viewport_id() != egui::ViewportId::ROOT {
            return;
        }
        if let Some(url) = show_notice(&mut app.updates_rt.notice, &ctx) {
            ctx.open_url(egui::OpenUrl::new_tab(url));
        }
        app.framework_dialogs.run(ui);
    }

    #[cfg(target_arch = "wasm32")]
    if app.updates_rt.manual_window_open {
        let mut open = true;
        let mut close = false;
        egui::Window::new(tr("Check for Updates"))
            .open(&mut open)
            .resizable(false)
            .collapsible(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .show(&ctx, |ui| {
                if let Some(msg) = &app.updates_rt.status_message {
                    ui.label(msg);
                }
                ui.add_space(8.0);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button(tr("Close")).clicked() {
                        close = true;
                    }
                });
            });
        if !open || close {
            app.updates_rt.manual_window_open = false;
            app.updates_rt.status_message = None;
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
    // Above the canvas and panels, in the bottom-right corner of the window.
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

    use figcraft_engine::Session;
    use fortibyte_update::testing::{CatalogServer, Reply, TempConfig, catalog, release_url};

    use super::*;
    use crate::layers_drag_tests::Ui;

    fn newer() -> String {
        catalog("figcraft", "Prototipobyte", "99.0.0", &release_url("prototipobyte-v99.0.0"))
    }

    /// The whole window with a fresh app, reading the catalog from `server` and keeping its files
    /// in `config`; `at_start`: the desktop app's check at start, set before the first frame as
    /// the desktop app does.
    fn ui(config: &TempConfig, server: &CatalogServer, at_start: bool) -> Ui {
        let mut u = Ui::new(Session::new());
        let mut app = FigApp::new(Session::new(), Box::new(crate::NoServices));
        app.set_update_settings(config.settings(server));
        app.set_startup_update_check(at_start);
        u.app = app;
        for _ in 0..3 {
            u.frame(vec![]);
        }
        u
    }

    /// Where a drawn text containing `text` is, if the frame drew one; with several, the one
    /// furthest down and to the right.
    fn drawn(output: &egui::FullOutput, text: &str) -> Option<egui::Pos2> {
        fn find(shape: &egui::Shape, text: &str, out: &mut Vec<egui::Pos2>) {
            match shape {
                egui::Shape::Text(t) if t.galley.text().contains(text) => out.push(shape.visual_bounding_rect().center()),
                egui::Shape::Vec(shapes) => shapes.iter().for_each(|s| find(s, text, out)),
                _ => {}
            }
        }
        let mut found = Vec::new();
        output.shapes.iter().for_each(|clipped| find(&clipped.shape, text, &mut found));
        found.into_iter().max_by(|a, b| (a.x + a.y).total_cmp(&(b.x + b.y)))
    }

    /// Runs frames until the window draws `text`, then a few more: a new notice is laid out on its
    /// first frame and drawn in its place from the next. Returns the last frame.
    fn wait_for(u: &mut Ui, text: &str) -> egui::FullOutput {
        let deadline = Instant::now() + Duration::from_secs(30);
        loop {
            let output = u.frame_output(vec![]);
            if drawn(&output, text).is_some() {
                break;
            }
            assert!(Instant::now() < deadline, "timed out waiting for {text:?}");
            std::thread::sleep(Duration::from_millis(5));
        }
        u.frame(vec![]);
        u.frame(vec![]);
        u.frame_output(vec![])
    }

    fn run_for(u: &mut Ui, time: Duration) -> egui::FullOutput {
        let deadline = Instant::now() + time;
        let mut output = u.frame_output(vec![]);
        while Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(5));
            output = u.frame_output(vec![]);
        }
        output
    }

    /// A click at `at`; returns what the frames after it asked the platform to do.
    fn click(u: &mut Ui, at: egui::Pos2) -> Vec<egui::OutputCommand> {
        let button = |pressed| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE };
        let mut commands = Vec::new();
        for events in [vec![egui::Event::PointerMoved(at)], vec![button(true)], vec![button(false)], vec![], vec![]] {
            commands.extend(u.frame_output(events).platform_output.commands);
        }
        commands
    }

    /// Opens the ? menu at the bottom right of the canvas and clicks the item reading `item`.
    fn help_item(u: &mut Ui, item: &str) {
        let output = u.frame_output(vec![]);
        let help = drawn(&output, "?").expect("the ? button is drawn");
        click(u, help);
        let output = u.frame_output(vec![]);
        let at = drawn(&output, item).unwrap_or_else(|| panic!("the ? menu has {item:?}"));
        click(u, at);
    }

    #[test]
    fn default_runtime_is_idle() {
        let rt = Runtime::default();
        assert!(!rt.check_requested && !rt.disabled);
        assert!(!rt.notice.enabled(), "off, and off the network, until the desktop app turns it on");
        assert!(rt.notice.shown().is_none());
    }

    #[test]
    fn the_check_at_start_shows_the_notice_and_download_opens_the_release_page() {
        let config = TempConfig::new("prototipobyte-start");
        let server = CatalogServer::start(newer());
        let mut u = ui(&config, &server, true);
        let output = wait_for(&mut u, "Prototipobyte 99.0.0 is available");
        assert_eq!(server.connections(), 1);
        let at = drawn(&output, fortibyte_update::DOWNLOAD).expect("a Download button");
        let opened: Vec<String> = click(&mut u, at)
            .into_iter()
            .filter_map(|c| match c {
                egui::OutputCommand::OpenUrl(open) => Some(open.url),
                _ => None,
            })
            .collect();
        assert_eq!(opened, [release_url("prototipobyte-v99.0.0")]);
        assert!(u.app.update_notice().is_none(), "Download closes the notice");
    }

    #[test]
    fn the_check_at_start_runs_only_when_the_desktop_app_turns_it_on() {
        for on in [false, true] {
            let config = TempConfig::new(if on { "prototipobyte-start-on" } else { "prototipobyte-start-off" });
            let server = CatalogServer::start(newer());
            let mut u = ui(&config, &server, on);
            run_for(&mut u, Duration::from_millis(800));
            assert_eq!(server.connections(), usize::from(on), "check at start {on}");
        }
    }

    #[test]
    fn the_nightly_never_checks() {
        let config = TempConfig::new("prototipobyte-nightly");
        let server = CatalogServer::start(newer());
        let mut u = Ui::new(Session::new());
        let mut app = FigApp::new(Session::new(), Box::new(crate::NoServices));
        // Checks on, as in a stable build, and then the desktop app's call for a Nightly.
        app.set_update_settings(config.settings(&server));
        app.disable_updates();
        app.set_startup_update_check(true);
        u.app = app;
        check(&mut u.app);
        run_for(&mut u, Duration::from_millis(500));
        assert_eq!(server.connections(), 0, "the Nightly asks nothing, at start or on request");
        assert!(u.app.update_notice().is_none());
    }

    #[test]
    fn help_check_for_updates_reports_its_outcome() {
        let config = TempConfig::new("prototipobyte-menu");
        let server = CatalogServer::start(catalog("figcraft", "Prototipobyte", env!("CARGO_PKG_VERSION"), &release_url("x")));
        let mut u = ui(&config, &server, false);
        help_item(&mut u, "Check for updates…");
        wait_for(&mut u, "is the newest version");
        assert_eq!(server.connections(), 1, "the check asked the catalog");

        let failing = CatalogServer::reply(Reply::Raw(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec()));
        u.app.set_update_settings(config.settings(&failing));
        crate::menus::invoke(&mut u.app, "help.checkForUpdates");
        wait_for(&mut u, "Could not check for updates");
    }

    #[test]
    fn with_the_switch_off_nothing_reaches_the_network() {
        let config = TempConfig::new("prototipobyte-off");
        config.turn_off();
        let server = CatalogServer::start(newer());
        let mut u = ui(&config, &server, true);
        let output = run_for(&mut u, Duration::from_millis(800));
        assert!(drawn(&output, "is available").is_none());
        help_item(&mut u, "Check for updates…");
        wait_for(&mut u, "Checking for updates is turned off");
        assert_eq!(server.connections(), 0, "no request with update-check.json off");
    }

    /// Unticking ? > "Check for updates when Prototipobyte starts" keeps the next start off the
    /// network; ? > Check for updates still asks.
    #[test]
    fn the_start_box_keeps_the_next_start_off_the_network() {
        let config = TempConfig::new("prototipobyte-pref");
        let server = CatalogServer::start(newer());
        let mut u = ui(&config, &server, true);
        assert!(u.app.checks_updates_at_start(), "on by default");
        wait_for(&mut u, "Prototipobyte 99.0.0 is available");
        help_item(&mut u, "Check for updates when Prototipobyte starts");
        assert!(!u.app.checks_updates_at_start());
        assert!(!fortibyte_update::at_start_on(config.path(), "figcraft"), "kept in the configuration folder");
        // A day later: without this the 24 hours since the first start would keep the next one
        // quiet whatever the preference says.
        std::fs::remove_file(config.path().join(fortibyte_update::FOLDER).join(fortibyte_update::STATE_FILE)).unwrap();
        drop(u);

        // The next start reads the preference and asks nothing.
        let mut u = ui(&config, &server, true);
        assert!(!u.app.checks_updates_at_start());
        let output = run_for(&mut u, Duration::from_millis(800));
        assert_eq!(server.connections(), 1, "nothing is asked at the next start");
        assert!(drawn(&output, "is available").is_none());
        help_item(&mut u, "Check for updates…");
        wait_for(&mut u, "Prototipobyte 99.0.0 is available");
        assert_eq!(server.connections(), 2, "a check on request still asks");
    }
}
