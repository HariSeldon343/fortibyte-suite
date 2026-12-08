//! Software updates, through `fortibyte-update`: the check at start (at most once a day, and only
//! while Help ▸ "Check for updates when Effettobyte starts" is ticked), Help ▸ Check for Updates,
//! and a notice in a corner of the window with Download, which opens the release page in the
//! browser. Nothing is downloaded or installed: craft-update's installer stays off in this edition,
//! and the notice leaves the window working.

use crate::EffectcraftApp;

/// Effettobyte in the Fortibyte catalog.
#[cfg(not(target_arch = "wasm32"))]
pub const CATALOG_APP: fortibyte_update::App = fortibyte_update::App { id: "effectcraft", name: "Effettobyte", version: env!("CARGO_PKG_VERSION") };

pub(crate) struct Runtime {
    /// Off, and off the network, until the desktop app turns it on, so tests never reach it.
    #[cfg(not(target_arch = "wasm32"))]
    notice: fortibyte_update::Notice,
    #[cfg(not(target_arch = "wasm32"))]
    check_requested: bool,
    /// The context of the last frame, to wake the UI when a check is queued from a menu command.
    #[cfg(not(target_arch = "wasm32"))]
    repaint: Option<egui::Context>,
    /// The web build's Help ▸ Check for Updates window is open.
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
impl EffectcraftApp {
    /// Turns the checks on with this process's environment, as the desktop app does; `on`: the
    /// first frame starts the check at start, unless the preference says not to (an agent's run
    /// passes `false`, and Help ▸ Check for Updates still works). A Nightly stays off.
    pub fn set_startup_update_check(&mut self, on: bool) {
        if !crate::channel::stable_services_allowed() {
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

    /// What the update notice shows, if it is open.
    pub fn update_notice(&self) -> Option<&fortibyte_update::Shown> {
        self.updates_rt.notice.shown()
    }

    /// Help ▸ "Check for updates when Effettobyte starts": the preference, on by default.
    pub fn checks_updates_at_start(&self) -> bool {
        self.updates_rt.notice.start_preference()
    }

    /// Turns the check at start on or off from the next start; kept in the configuration folder
    /// (`Fortibyte/update-check-apps.json`).
    pub fn set_checks_updates_at_start(&mut self, on: bool) {
        let _ = self.updates_rt.notice.set_start_preference(on);
    }
}

pub(crate) fn check(app: &mut EffectcraftApp) {
    // A Nightly session is replaced by the Fortibyte Studio, never by the Fortibyte catalog.
    if !crate::channel::stable_services_allowed() {
        app.ui.status = "Updates come with the Fortibyte Studio's Nightly channel.".into();
        return;
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        app.updates_rt.check_requested = true;
        if let Some(ctx) = &app.updates_rt.repaint {
            ctx.request_repaint();
        }
    }
    #[cfg(target_arch = "wasm32")]
    {
        app.updates_rt.manual_window_open = true;
        app.updates_rt.status_message = Some(crate::i18n::tr("Update check is not supported in the web browser.").to_string());
    }
}

/// Help ▸ "Check for updates when Effettobyte starts": `{on?}`, a toggle without it.
pub(crate) fn set_check_at_start(app: &mut EffectcraftApp, p: &serde_json::Value) -> Result<serde_json::Value, String> {
    if !crate::channel::stable_services_allowed() {
        return Err("Updates come with the Fortibyte Studio's Nightly channel.".into());
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let on = p.get("on").and_then(serde_json::Value::as_bool).unwrap_or(!app.checks_updates_at_start());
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

/// Each tick: a requested check, the check at start on the first tick, and the answers.
pub(crate) fn tick(app: &mut EffectcraftApp, ctx: &egui::Context) {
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

/// The notice, drawn over the panels; on the web, Help ▸ Check for Updates' window.
pub(crate) fn show(app: &mut EffectcraftApp, ctx: &egui::Context) {
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(url) = show_notice(&mut app.updates_rt.notice, ctx) {
        ctx.open_url(egui::OpenUrl::new_tab(url));
    }

    #[cfg(target_arch = "wasm32")]
    if app.updates_rt.manual_window_open {
        let mut open = true;
        let mut close = false;
        egui::Window::new(crate::i18n::tr("Check for Updates"))
            .open(&mut open)
            .resizable(false)
            .collapsible(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .show(ctx, |ui| {
                if let Some(msg) = &app.updates_rt.status_message {
                    ui.label(msg);
                }
                ui.add_space(8.0);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button(crate::i18n::tr("Close")).clicked() {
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
    // Above the panels and the floating windows, in the bottom-right corner of the window.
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

    use effectcraft_engine::Session;
    use effectcraft_engine::menus::MenuNode;
    use egui::{Event, Pos2};
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable as _;
    use fortibyte_update::testing::{CatalogServer, Reply, TempConfig, catalog, release_url};
    use serde_json::json;

    use super::*;

    const COMMAND: &str = "help.checkForUpdates";
    const AT_START: &str = "help.checkForUpdatesAtStart";
    const ITEM: &str = "Check for Updates...";
    const BOX: &str = "Check for updates when Effettobyte starts";

    fn newer() -> String {
        catalog("effectcraft", "Effettobyte", "99.0.0", &release_url("effettobyte-v99.0.0"))
    }

    /// The whole window, reading the catalog from `server` and keeping its files in `config`;
    /// `at_start`: the desktop app's check at start.
    fn harness(config: &TempConfig, server: &CatalogServer, at_start: bool) -> Harness<'static, EffectcraftApp> {
        let mut app = EffectcraftApp::new(Session::default());
        app.ui.start_screen = false;
        app.set_update_settings(config.settings(server));
        app.set_startup_update_check(at_start);
        let mut h = Harness::builder()
            .with_size(egui::vec2(1400.0, 900.0))
            .with_context_setup(crate::framework::install_headless)
            .build_eframe(|_| app);
        h.run_steps(3);
        h
    }

    /// Runs frames until a label contains `text`, then a few more: a new notice is laid out on its
    /// first frame and drawn in its place from the next.
    fn wait_for(h: &mut Harness<'static, EffectcraftApp>, text: &str) {
        let deadline = Instant::now() + Duration::from_secs(30);
        while h.query_by_label_contains(text).is_none() {
            h.step();
            assert!(Instant::now() < deadline, "timed out waiting for {text:?}");
            std::thread::sleep(Duration::from_millis(5));
        }
        h.run_steps(3);
    }

    fn run_for(h: &mut Harness<'static, EffectcraftApp>, time: Duration) {
        let deadline = Instant::now() + time;
        while Instant::now() < deadline {
            h.step();
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    /// A press and a release of the primary button at `p`, as a pointer clicks.
    fn click_at(h: &mut Harness<'static, EffectcraftApp>, p: Pos2) {
        h.input_mut().events.push(Event::PointerMoved(p));
        h.input_mut().events.push(Event::PointerButton { pos: p, button: egui::PointerButton::Primary, pressed: true, modifiers: Default::default() });
        h.step();
        h.input_mut().events.push(Event::PointerButton { pos: p, button: egui::PointerButton::Primary, pressed: false, modifiers: Default::default() });
        h.run_steps(3);
    }

    /// A click on the widget whose label contains `text`.
    fn click_label(h: &mut Harness<'static, EffectcraftApp>, text: &str) {
        let at = h.query_by_label_contains(text).unwrap_or_else(|| panic!("nothing labelled {text:?}")).rect().center();
        click_at(h, at);
    }

    /// Help ▸ the entry labelled `label`, chosen with the pointer in the window's menu bar.
    fn menu(h: &mut Harness<'static, EffectcraftApp>, label: &str) {
        let e = h.state().auto.find("menu.Help").expect("the Help menu title").clone();
        click_at(h, egui::pos2(e.rect[0] + e.rect[2] / 2.0, e.rect[1] + e.rect[3] / 2.0));
        click_label(h, label);
    }

    /// The link the frames after a click asked the browser to open.
    fn opened_url(h: &mut Harness<'static, EffectcraftApp>) -> Option<String> {
        for _ in 0..6 {
            for command in &h.output().platform_output.commands {
                if let egui::OutputCommand::OpenUrl(open) = command {
                    return Some(open.url.clone());
                }
            }
            h.step();
        }
        None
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
        let help = effectcraft_engine::menus::menu_bar()
            .into_iter()
            .find_map(|n| match n {
                MenuNode::Submenu { label, children } if label == "Help" => Some(children),
                _ => None,
            })
            .expect("a Help menu");
        let at = |command: &str| {
            help.iter()
                .position(|n| matches!(n, MenuNode::Item(e) if e.command == command))
                .unwrap_or_else(|| panic!("Help has no {command}"))
        };
        assert_eq!(at(COMMAND) + 1, at(AT_START), "the box follows Check for Updates");
        if let Some(about) = help.iter().position(|n| matches!(n, MenuNode::Item(e) if e.command == "app.about")) {
            assert!(at(AT_START) < about, "both before About");
        }
        let entry = |i: usize| match &help[i] {
            MenuNode::Item(e) => e.clone(),
            other => panic!("not an entry: {other:?}"),
        };
        let app = EffectcraftApp::new(Session::default());
        let (item, boxed) = (entry(at(COMMAND)), entry(at(AT_START)));
        assert_eq!((item.label.as_str(), boxed.label.as_str()), (ITEM, BOX));
        assert_eq!(crate::menus::entry_checked(&app, &item), None);
        assert_eq!(crate::menus::entry_checked(&app, &boxed), Some(true), "on by default, with its check mark");
        assert!(crate::menus::entry_enabled(&app, &item) && crate::menus::entry_enabled(&app, &boxed));
    }

    #[test]
    fn the_check_at_start_shows_the_notice_and_download_opens_the_release_page() {
        let config = TempConfig::new("effettobyte-start");
        let server = CatalogServer::start(newer());
        let mut h = harness(&config, &server, true);
        wait_for(&mut h, "Effettobyte 99.0.0 is available");
        assert_eq!(server.connections(), 1);
        let at = h.get_by_label("Download").rect().center();
        h.input_mut().events.push(Event::PointerMoved(at));
        h.input_mut().events.push(Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed: true, modifiers: Default::default() });
        h.step();
        h.input_mut().events.push(Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed: false, modifiers: Default::default() });
        h.step();
        assert_eq!(opened_url(&mut h).as_deref(), Some(release_url("effettobyte-v99.0.0").as_str()), "Download opens the release page");
        h.run_steps(2);
        assert!(h.query_by_label_contains("is available").is_none(), "Download closes the notice");
    }

    #[test]
    fn the_check_at_start_runs_only_when_the_desktop_app_turns_it_on() {
        for on in [false, true] {
            let config = TempConfig::new(if on { "effettobyte-start-on" } else { "effettobyte-start-off" });
            let server = CatalogServer::start(newer());
            let mut h = harness(&config, &server, on);
            run_for(&mut h, Duration::from_millis(800));
            assert_eq!(server.connections(), usize::from(on), "check at start {on}");
        }
    }

    #[test]
    fn help_check_for_updates_reports_its_outcome() {
        let config = TempConfig::new("effettobyte-menu");
        let server = CatalogServer::start(catalog("effectcraft", "Effettobyte", env!("CARGO_PKG_VERSION"), &release_url("x")));
        let mut h = harness(&config, &server, false);
        menu(&mut h, ITEM);
        wait_for(&mut h, "is the newest version");
        assert_eq!(server.connections(), 1, "the check asked the catalog");
        click_label(&mut h, "Dismiss");
        assert!(h.query_by_label_contains("is the newest version").is_none(), "Dismiss closes the notice");

        let failing = CatalogServer::reply(Reply::Raw(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec()));
        h.state_mut().set_update_settings(config.settings(&failing));
        menu(&mut h, ITEM);
        wait_for(&mut h, "Could not check for updates");
    }

    #[test]
    fn with_the_switch_off_nothing_reaches_the_network() {
        let config = TempConfig::new("effettobyte-off");
        config.turn_off();
        let server = CatalogServer::start(newer());
        let mut h = harness(&config, &server, true);
        run_for(&mut h, Duration::from_millis(800));
        assert!(h.query_by_label_contains("is available").is_none());
        menu(&mut h, ITEM);
        wait_for(&mut h, "Checking for updates is turned off");
        assert_eq!(server.connections(), 0, "no request with update-check.json off");
    }

    /// Unticking Help ▸ "Check for updates when Effettobyte starts" keeps the next start off the
    /// network; Help ▸ Check for Updates still asks.
    #[test]
    fn the_start_box_keeps_the_next_start_off_the_network() {
        let config = TempConfig::new("effettobyte-pref");
        let server = CatalogServer::start(newer());
        let mut h = harness(&config, &server, true);
        assert!(h.state().checks_updates_at_start(), "on by default");
        wait_for(&mut h, "Effettobyte 99.0.0 is available");
        menu(&mut h, BOX);
        assert!(!h.state().checks_updates_at_start());
        assert!(!fortibyte_update::at_start_on(config.path(), "effectcraft"), "kept in the configuration folder");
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
        menu(&mut h, ITEM);
        wait_for(&mut h, "Effettobyte 99.0.0 is available");
        assert_eq!(server.connections(), 2, "a check on request still asks");
        let ctx = h.ctx.clone();
        assert_eq!(crate::menus::invoke(h.state_mut(), &ctx, AT_START, json!({"on": true})).map(|_| ()), Ok(()), "the command takes `on` too");
        h.run_steps(3);
        assert!(h.state().checks_updates_at_start());
        assert!(fortibyte_update::at_start_on(config.path(), "effectcraft"));
    }
}
