//! Software updates, through `fortibyte-update`: the check at start (at most once a day, and only
//! while Help › "Check for updates when Vettorbyte starts" is ticked), Help › Check for Updates…,
//! and a notice in the bottom-right corner of the window with Download, which opens the release
//! page in the browser. Nothing is downloaded or installed, and the notice leaves the window
//! working. A nightly never checks: Fortibyte Studio updates it.

use serde_json::Value;

use crate::VectorcraftApp;

use craft::ui::dialog::{Alert, HostedAlert};

/// Help › "Check for updates when Vettorbyte starts".
pub(crate) const AT_START: &str = "help.checkForUpdatesAtStart";

/// Vettorbyte in the Fortibyte catalog.
#[cfg(not(target_arch = "wasm32"))]
pub const CATALOG_APP: fortibyte_update::App = fortibyte_update::App { id: "vectorcraft", name: "Vettorbyte", version: env!("CARGO_PKG_VERSION") };

/// Whether this build checks for Vettorbyte's releases itself. A nightly does not: Fortibyte
/// Studio manages its updates.
#[cfg(not(target_arch = "wasm32"))]
const fn app_updates_allowed_for(identity: crate::os_window::LaunchIdentity) -> bool {
    crate::os_window::stable_services_for(identity)
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) struct Runtime {
    /// Off, and off the network, until the desktop app turns it on, so tests never reach it.
    notice: fortibyte_update::Notice,
    /// Whether this build checks at all: not in a nightly.
    allowed: bool,
    /// Help › Check for Updates… asked for a check; the next frame starts it.
    check_requested: bool,
}

#[cfg(not(target_arch = "wasm32"))]
impl Runtime {
    /// The runtime `identity` uses: a nightly never checks, so nothing here reaches the network.
    fn for_identity(identity: crate::os_window::LaunchIdentity) -> Self {
        Self { notice: fortibyte_update::Notice::new(CATALOG_APP), allowed: app_updates_allowed_for(identity), check_requested: false }
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl Default for Runtime {
    fn default() -> Self {
        Self::for_identity(crate::os_window::identity())
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl VectorcraftApp {
    /// Turns the checks on with this process's environment, as the desktop app does; `on`: the
    /// first frame starts the check at start, unless Help › "Check for updates when Vettorbyte
    /// starts" is unticked. A nightly stays off.
    pub fn set_startup_update_check(&mut self, on: bool) {
        if !self.updates_rt.allowed {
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

    /// Help › "Check for updates when Vettorbyte starts": the preference, on by default.
    pub fn checks_updates_at_start(&self) -> bool {
        self.updates_rt.notice.start_preference()
    }

    /// Turns the check at start on or off from the next start; kept in the configuration folder
    /// (`Fortibyte/update-check-apps.json`).
    pub fn set_checks_updates_at_start(&mut self, on: bool) {
        let _ = self.updates_rt.notice.set_start_preference(on);
    }

    /// Kept for the desktop app's exit: nothing is ever downloaded or installed, so nothing waits.
    pub fn start_pending_update(&mut self) {}
}

/// Whether the menus show Help › "Check for updates when Vettorbyte starts": not in a nightly,
/// which never checks, nor in the web browser.
pub(crate) fn start_box_shown(app: &VectorcraftApp) -> bool {
    #[cfg(not(target_arch = "wasm32"))]
    return app.updates_rt.allowed;
    #[cfg(target_arch = "wasm32")]
    {
        let _ = app;
        false
    }
}

pub(crate) fn check(app: &mut VectorcraftApp) -> Result<Value, String> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        if !app.updates_rt.allowed {
            // A nightly's updates come from Fortibyte Studio: say so, rather than ask the catalog.
            let dialogs = app.dialogs().ok_or("no window")?;
            dialogs.with(|h| {
                // One notice is enough: a second Check while it is open shows nothing new.
                if !h.is_open::<HostedAlert>() {
                    h.open(HostedAlert::new(Alert::new(
                        tl!("Vettorbyte Updates").to_string(),
                        tl!("Vettorbyte Nightly's updates come from Fortibyte Studio.").to_string(),
                    )));
                }
            });
            return Ok(Value::Null);
        }
        app.updates_rt.check_requested = true;
        if let Some(ctx) = &app.ui_ctx {
            ctx.request_repaint();
        }
        Ok(Value::Null)
    }
    #[cfg(target_arch = "wasm32")]
    {
        let dialogs = app.dialogs().ok_or("no window")?;
        dialogs.with(|h| {
            h.open(HostedAlert::new(Alert::new(
                tl!("Vettorbyte Updates").to_string(),
                tl!("Update check is not supported in the web browser.").to_string(),
            )));
        });
        Ok(Value::Null)
    }
}

/// Help › "Check for updates when Vettorbyte starts": `{on?: bool}`, a toggle without it.
pub(crate) fn set_check_at_start(app: &mut VectorcraftApp, p: &Value) -> Result<Value, String> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        if !app.updates_rt.allowed {
            return Err(format!("{AT_START}: Vettorbyte Nightly's updates come from Fortibyte Studio"));
        }
        let on = p.get("on").and_then(Value::as_bool).unwrap_or(!app.checks_updates_at_start());
        app.set_checks_updates_at_start(on);
        Ok(serde_json::json!(app.checks_updates_at_start()))
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _ = (app, p);
        Err(format!("{AT_START}: the web browser has no update check"))
    }
}

/// Repaints when a check's thread has its answer.
#[cfg(not(target_arch = "wasm32"))]
fn waker(ctx: &egui::Context) -> impl FnOnce() + Send + 'static {
    let ctx = ctx.clone();
    move || ctx.request_repaint()
}

/// Before the shell pass, each frame: a requested check, the check at start on the first frame,
/// and the answers. A nightly does nothing here.
pub(crate) fn tick(app: &mut VectorcraftApp, ctx: &egui::Context) {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let rt = &mut app.updates_rt;
        if !rt.allowed {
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

/// After the shell pass: the notice in the bottom-right corner of the window, over the canvas and
/// the panels; Download opens the release page in the browser.
pub(crate) fn pump(app: &mut VectorcraftApp, ctx: &egui::Context) {
    #[cfg(not(target_arch = "wasm32"))]
    {
        if !app.updates_rt.allowed {
            return;
        }
        if let Some(url) = show_notice(&mut app.updates_rt.notice, ctx) {
            app.open_url(&url);
        }
    }
    #[cfg(target_arch = "wasm32")]
    let _ = (app, ctx);
}

/// Draws `notice` in the bottom-right corner, not modal, and returns the release page when
/// Download was clicked.
#[cfg(not(target_arch = "wasm32"))]
fn show_notice(notice: &mut fortibyte_update::Notice, ctx: &egui::Context) -> Option<String> {
    use fortibyte_update::Shown;
    let shown = notice.shown()?.clone();
    let (mut download, mut dismiss) = (false, false);
    // Above the canvas and the panels, clear of the status bar.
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
    use std::cell::{RefCell, RefMut};
    use std::rc::Rc;
    use std::time::{Duration, Instant};

    use craft::ui::contract::Role;
    use craft::ui::testing::{Fixture, Target};
    use fortibyte_update::testing::{CatalogServer, Reply, TempConfig, catalog, release_url};
    use serde_json::json;
    use vectorcraft_engine::Session;

    use super::*;

    const COMMAND: &str = "help.checkForUpdates";
    const CHECK_LABEL: &str = "Check for Updates…";
    const BOX_LABEL: &str = "Check for updates when Vettorbyte starts";

    fn newer() -> String {
        catalog("vectorcraft", "Vettorbyte", "99.0.0", &release_url("vettorbyte-v99.0.0"))
    }

    /// An app in English, whatever the computer's language, whose checks read the catalog from
    /// `server` and keep their files in `config`; `at_start`: the desktop app's check at start.
    fn app(config: &TempConfig, server: &CatalogServer, at_start: bool) -> VectorcraftApp {
        let mut app = VectorcraftApp::new(Session::new(), crate::Services::default());
        app.run("app.language", json!({"lang": "en"})).unwrap();
        crate::i18n::set_current(crate::i18n::Lang::EN);
        app.set_update_settings(config.settings(server));
        app.set_startup_update_check(at_start);
        app
    }

    /// The whole window (the frame's work, then the menu bar, the start screen and the panels) in
    /// the framework's fixture, driven by accessible names; clicks reach the app as in production.
    struct Window {
        fixture: Fixture,
        app: Rc<RefCell<VectorcraftApp>>,
    }

    impl Window {
        fn new(app: VectorcraftApp) -> Self {
            let app = Rc::new(RefCell::new(app));
            let shown = Rc::clone(&app);
            let mut fixture = Fixture::new(move |ui| {
                let mut app = shown.borrow_mut();
                app.tick(ui.ctx());
                app.ui(ui);
            });
            fixture.room(egui::vec2(1440.0, 900.0));
            // The fixture's context is the app's window, as a host's is.
            app.borrow_mut().ui_ctx = Some(fixture.ctx().clone());
            let mut w = Self { fixture, app };
            w.frames(2);
            w
        }

        fn app(&self) -> RefMut<'_, VectorcraftApp> {
            self.app.borrow_mut()
        }

        /// One frame, with the app's frame input as the hosts give it: the commands the frames
        /// before fired run first.
        fn frame(&mut self) {
            crate::testing::fixture_input(&mut self.app.borrow_mut(), &mut self.fixture);
            self.fixture.frame(vec![]);
            crate::testing::fixture_input(&mut self.app.borrow_mut(), &mut self.fixture);
        }

        fn frames(&mut self, n: usize) {
            for _ in 0..n {
                self.frame();
            }
        }

        fn shows(&self, text: &str) -> bool {
            self.fixture.by_label(text).is_some() || self.fixture.texts().iter().any(|t| t.text.contains(text))
        }

        /// Runs frames until the window shows `text`, then a few more: a new notice is laid out
        /// on its first frame and drawn in its place from the next.
        fn wait_for(&mut self, text: &str) {
            let deadline = Instant::now() + Duration::from_secs(30);
            while !self.shows(text) {
                assert!(Instant::now() < deadline, "timed out waiting for {text:?}");
                std::thread::sleep(Duration::from_millis(5));
                self.frame();
            }
            self.frames(3);
        }

        fn run_for(&mut self, time: Duration) {
            let deadline = Instant::now() + time;
            while Instant::now() < deadline {
                self.frame();
                std::thread::sleep(Duration::from_millis(5));
            }
        }

        /// Clicks the control named `name`.
        fn click(&mut self, name: &str) {
            self.frame();
            let target = self.fixture.by_label(name).unwrap_or_else(|| panic!("no {name:?} in the window"));
            self.fixture.click(&target);
            self.frames(2);
        }

        /// The items of the open menu with their names: plain items and items with a check mark.
        fn menu_entries(&self) -> Vec<(Target, String)> {
            let tree = self.fixture.tree();
            [Role::MENU_ITEM, Role::MENU_ITEM_CHECK_BOX]
                .into_iter()
                .flat_map(|role| self.fixture.by_role(role))
                .filter_map(|t| tree.name_of(t.node).map(|name| (t, name.to_owned())))
                .collect()
        }

        /// Opens Help in the window's menu bar and clicks its item `name`. On macOS the menus are in
        /// the system's menu bar, which the fixture has no part of: the item of the Mac bar runs as a
        /// click in the native menu runs it ([`crate::menus::native::run`]).
        fn help(&mut self, name: &str) {
            if cfg!(target_os = "macos") {
                self.frame();
                let command = {
                    let app = self.app();
                    let bar = craft::menu::mac_layout(&crate::menus::native::stated(&app), &crate::menus::native::options()).bar;
                    let help = bar.menus.iter().find(|m| m.title == "Help").expect("a Help menu in the Mac menu bar");
                    let item = help.children.iter().find_map(|n| match n {
                        craft::menu::Node::Item(it) if it.label == name => Some(it),
                        _ => None,
                    });
                    let item = item.unwrap_or_else(|| panic!("the Mac Help menu has no {name:?}"));
                    assert!(item.enabled, "{name:?} is off in the Mac Help menu");
                    item.command.clone()
                };
                let ctx = self.fixture.ctx().clone();
                let time = ctx.input(|i| i.time);
                let fired = craft::ui::runtime::commands::Fired::new(
                    command,
                    craft::ui::runtime::commands::FireSource::Menu,
                    craft::ui::runtime::commands::FirePhase::Press,
                    time,
                );
                crate::shortcuts::run_fired(&mut self.app(), &ctx, &fired);
                self.frames(2);
                return;
            }
            self.click("Help");
            let entries = self.menu_entries();
            let item = entries.iter().find(|(_, n)| n == name).map(|(t, _)| *t);
            let item = item.unwrap_or_else(|| panic!("Help has no {name:?}: {:?}", entries.iter().map(|(_, n)| n.as_str()).collect::<Vec<_>>()));
            self.fixture.click(&item);
            self.frames(2);
        }

        /// The links the window asked the browser to open.
        fn opened(&self) -> Vec<String> {
            self.fixture.opened().iter().map(|(url, _)| url.clone()).collect()
        }
    }

    #[test]
    fn default_runtime_is_idle() {
        let rt = Runtime::default();
        assert!(!rt.check_requested);
        assert!(!rt.notice.enabled(), "off, and off the network, until the desktop app turns it on");
        assert!(rt.notice.shown().is_none());
    }

    /// Help lists Check for Updates… where VectorCraft had it, right above About, with the box
    /// between them, ticked by default; both work from the start screen.
    #[test]
    fn help_lists_check_for_updates_and_its_box_before_about() {
        let help = crate::menus::menu_tree().into_iter().find(|(title, _)| *title == "Help").expect("a Help menu").1;
        let ids: Vec<String> = help
            .iter()
            .filter_map(|n| match n {
                crate::menus::Node::Item(it) => Some(it.command.id.to_string()),
                _ => None,
            })
            .collect();
        let at = |id: &str| ids.iter().position(|i| i == id).unwrap_or_else(|| panic!("Help has no {id}: {ids:?}"));
        assert_eq!(at(COMMAND) + 1, at(AT_START));
        assert_eq!(at(AT_START) + 1, at("help.about"));
        let label = |id: &str| {
            help.iter().find_map(|n| match n {
                crate::menus::Node::Item(it) if it.command.id == id => Some(it.label.clone()),
                _ => None,
            })
        };
        assert_eq!(label(COMMAND).as_deref(), Some(CHECK_LABEL));
        assert_eq!(label(AT_START).as_deref(), Some(BOX_LABEL));
        let app = VectorcraftApp::new(Session::new(), crate::Services::default());
        assert_eq!(crate::menus::shown_state(&app, AT_START, &Value::Null), Some((true, Some(true))), "on by default, with its check mark");
        assert_eq!(crate::menus::shown_state(&app, COMMAND, &Value::Null).map(|s| s.0), Some(true));
    }

    /// A nightly never checks: with checks on and a catalog to ask, no frame, no Help › Check for
    /// Updates… and no box reaches the network; the check names Fortibyte Studio, and the box is
    /// not in the menus.
    #[test]
    fn a_nightly_never_checks() {
        use crate::os_window::LaunchIdentity;
        assert!(Runtime::for_identity(LaunchIdentity::Stable).allowed);
        assert!(!Runtime::for_identity(LaunchIdentity::NightlyV1).allowed);

        let config = TempConfig::new("vettorbyte-nightly");
        let server = CatalogServer::start(newer());
        let mut app = VectorcraftApp::new(Session::new(), crate::Services::default());
        app.updates_rt = Runtime::for_identity(LaunchIdentity::NightlyV1);
        app.set_update_settings(config.settings(&server));
        app.set_startup_update_check(true);
        let ctx = crate::unsaved::ready_for_test(&mut app);
        assert_eq!(crate::menus::shown_state(&app, AT_START, &Value::Null), None, "no box in a nightly");
        assert!(set_check_at_start(&mut app, &json!({"on": false})).is_err());
        check(&mut app).unwrap();
        assert!(app.dialogs().unwrap().with(|h| h.is_open::<HostedAlert>()), "the check names Fortibyte Studio");
        for _ in 0..40 {
            crate::testing::app_frame(&mut app, &ctx, egui::RawInput::default());
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(app.update_notice().is_none());
        assert_eq!(server.connections(), 0, "a nightly never checks");
    }

    #[test]
    fn the_check_at_start_shows_the_notice_and_download_opens_the_release_page() {
        let config = TempConfig::new("vettorbyte-start");
        let server = CatalogServer::start(newer());
        let mut w = Window::new(app(&config, &server, true));
        w.wait_for("Vettorbyte 99.0.0 is available");
        assert_eq!(server.connections(), 1);
        w.click("Download");
        w.frames(2);
        let page = release_url("vettorbyte-v99.0.0");
        assert_eq!(w.opened(), vec![page.clone()], "Download opens the release page");
        assert_eq!(w.app().ui.status, format!("Opened {page}"));
        assert!(!w.shows("is available"), "Download closes the notice");
    }

    #[test]
    fn the_check_at_start_runs_only_when_the_desktop_app_turns_it_on() {
        for on in [false, true] {
            let config = TempConfig::new(if on { "vettorbyte-start-on" } else { "vettorbyte-start-off" });
            let server = CatalogServer::start(newer());
            let mut w = Window::new(app(&config, &server, on));
            w.run_for(Duration::from_millis(800));
            assert_eq!(server.connections(), usize::from(on), "check at start {on}");
        }
    }

    #[test]
    fn help_check_for_updates_reports_its_outcome() {
        let config = TempConfig::new("vettorbyte-menu");
        let server = CatalogServer::start(catalog("vectorcraft", "Vettorbyte", env!("CARGO_PKG_VERSION"), &release_url("x")));
        let mut w = Window::new(app(&config, &server, false));
        w.help(CHECK_LABEL);
        w.wait_for("is the newest version");
        assert_eq!(server.connections(), 1, "the check asked the catalog");
        w.click("Dismiss");
        assert!(!w.shows("is the newest version"), "Dismiss closes the notice");

        let failing = CatalogServer::reply(Reply::Raw(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec()));
        w.app().set_update_settings(config.settings(&failing));
        w.help(CHECK_LABEL);
        w.wait_for("Could not check for updates");
    }

    #[test]
    fn with_the_switch_off_nothing_reaches_the_network() {
        let config = TempConfig::new("vettorbyte-off");
        config.turn_off();
        let server = CatalogServer::start(newer());
        let mut w = Window::new(app(&config, &server, true));
        w.run_for(Duration::from_millis(800));
        assert!(!w.shows("is available"));
        w.help(CHECK_LABEL);
        w.wait_for("Checking for updates is turned off");
        assert_eq!(server.connections(), 0, "no request with update-check.json off");
    }

    /// Unticking Help › "Check for updates when Vettorbyte starts" keeps the next start off the
    /// network; Help › Check for Updates… still asks.
    #[test]
    fn the_start_box_keeps_the_next_start_off_the_network() {
        let config = TempConfig::new("vettorbyte-pref");
        let server = CatalogServer::start(newer());
        let mut w = Window::new(app(&config, &server, true));
        assert!(w.app().checks_updates_at_start(), "on by default");
        w.wait_for("Vettorbyte 99.0.0 is available");
        w.help(BOX_LABEL);
        assert!(!w.app().checks_updates_at_start());
        assert_eq!(crate::menus::checked(&w.app(), AT_START, &Value::Null), Some(false), "the check mark goes");
        assert!(!fortibyte_update::at_start_on(config.path(), "vectorcraft"), "kept in the configuration folder");
        // A day later: without this the 24 hours since the first start would keep the next one
        // quiet whatever the preference says.
        std::fs::remove_file(config.path().join(fortibyte_update::FOLDER).join(fortibyte_update::STATE_FILE)).unwrap();
        drop(w);

        // The next start reads the preference and asks nothing.
        let mut w = Window::new(app(&config, &server, true));
        assert!(!w.app().checks_updates_at_start());
        w.run_for(Duration::from_millis(800));
        assert_eq!(server.connections(), 1, "nothing is asked at the next start");
        assert!(!w.shows("is available"));
        w.help(CHECK_LABEL);
        w.wait_for("Vettorbyte 99.0.0 is available");
        assert_eq!(server.connections(), 2, "a check on request still asks");
        assert_eq!(w.app().run(AT_START, json!({"on": true})), Ok(json!(true)), "the command takes `on` too");
    }
}
