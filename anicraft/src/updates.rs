//! Native release checks and verified installation through craft-update's platform helpers.
//! In this edition the checks go to the Fortibyte catalog through `fortibyte-update`: the check at
//! start (at most once a day, and only while Help › "Check for updates when Animabyte starts" is
//! ticked) and Help › Check for Updates show a notice in a corner of the window, whose Download
//! opens the release page in the browser. Nothing is downloaded or installed.
use craft_update::pins::{Choice, Pins};
use craft_update::{App, Http, Paths, Platform, Release, Stop, self_update};
use std::sync::mpsc::{Receiver, TryRecvError, channel};

// i18n-exempt: stable release identity, not interface text.
pub const APP: App = App::new("anicraft", "Animabyte", "Animation", "storytold/anicraft");
const VERSION: &str = env!("CARGO_PKG_VERSION");
// i18n-exempt: catalog identity, not interface text.
pub const CATALOG_APP: fortibyte_update::App = fortibyte_update::App { id: "anicraft", name: "Animabyte", version: VERSION };

/// The Fortibyte update notice: off, and off the network, until the desktop app turns it on
/// ([`Updates::enable_checks`]), so tests never reach it.
struct CatalogNotice(fortibyte_update::Notice);

impl Default for CatalogNotice {
    fn default() -> Self {
        Self(fortibyte_update::Notice::new(CATALOG_APP))
    }
}

/// A pinned, nightly, or unknown launcher choice must never be replaced by a stable update.
fn stable_choice() -> Result<(), String> {
    // The Nightly build's version is the Launcher's alone (`docs/nightly-release-preparation.md`),
    // so its own updates are off whatever the pins say: it never reads the shared pins store.
    if !crate::platform::stable_services_allowed() {
        return Err(tr!("Animabyte Nightly is updated by Fortibyte Studio. Change its version there.").into());
    }
    if Pins::load_default().choice(APP.id) == Choice::Stable {
        Ok(())
    } else {
        Err(tr!("Fortibyte Studio manages this app's version. Change its version there.").into())
    }
}

/// Whether an update may close the editor without losing pending document work.
pub(crate) fn safe_to_install(app: &crate::app::App) -> bool {
    !crate::tabs::any_dirty(app)
        && !app.s.in_gesture()
        && !app.playing
        && app.text_edit.is_none()
        && app.pen.is_none()
        && app.pencil.is_empty()
        && app.brush_samples.is_empty()
        && app.ink.is_empty()
        && app.raw_touched.is_empty()
        && app.drag == crate::app::Drag::None
        && app.motion_drag.is_none()
        && app.tl_drag == crate::timeline::TlDrag::None
        && app.me_drag.is_none()
        && app.plugin_dialog.is_none()
        && app.audio_keys.is_none()
        && app.envelope.is_none()
}

enum Reply {
    Checked(Result<Option<Release>, String>, bool),
    Installed(Result<self_update::Restart, String>),
}
#[derive(Default)]
pub struct Updates {
    open: bool,
    read_outcome_requested: bool,
    requested: bool,
    message: String,
    release: Option<Release>,
    installable: bool,
    worker: Option<Receiver<Reply>>,
    installing: bool,
    restart: Option<self_update::Restart>,
    notice: CatalogNotice,
}
impl Updates {
    /// Turns the Fortibyte checks on with `settings` ([`fortibyte_update::Settings::from_env`] in
    /// the desktop app); `at_start`: the first frame starts the check at start, at most once a day
    /// and unless the preference says not to.
    pub fn enable_checks(&mut self, settings: fortibyte_update::Settings, at_start: bool) {
        self.notice.0.enable(settings, at_start);
    }

    /// Help › "Check for updates when Animabyte starts": the preference, on by default.
    pub fn checks_at_start(&self) -> bool {
        self.notice.0.start_preference()
    }

    /// Turns the check at start on or off from the next start; kept in the configuration folder
    /// (`Fortibyte/update-check-apps.json`).
    pub fn set_checks_at_start(&mut self, on: bool) {
        let _ = self.notice.0.set_start_preference(on);
    }

    /// What the update notice shows, if it is open.
    pub fn notice(&self) -> Option<&fortibyte_update::Shown> {
        self.notice.0.shown()
    }

    /// Read the previous update result when the first desktop frame can show it.
    pub fn startup(&mut self) {
        self.read_outcome_requested = true;
    }

    /// Queue a check from the command-line panel selector.
    pub fn request(&mut self) {
        self.requested = true;
    }

    /// Help › Check for Updates: asks the Fortibyte catalog off the UI thread; the notice shows
    /// the answer.
    pub fn check(&mut self, ctx: &egui::Context) {
        self.notice.0.check_now(waker(ctx));
    }

    #[cfg_attr(not(test), allow(dead_code))]
    fn check_using(&mut self, ctx: &egui::Context, check: impl FnOnce() -> (Result<Option<Release>, String>, bool) + Send + 'static) {
        self.open = true;
        if self.worker.is_some() {
            return;
        }
        self.message = tr!("Checking for updates…").into();
        self.release = None;
        self.installable = false;
        let (tx, rx) = channel();
        self.worker = Some(rx);
        let ctx = ctx.clone();
        let result = std::thread::Builder::new().name("release-check".into()).spawn(move || {
            let (result, installable) = check();
            let _ = tx.send(Reply::Checked(result, installable));
            ctx.request_repaint();
        });
        if let Err(error) = result {
            self.worker = None;
            self.message = error.to_string();
        }
    }
    fn install(&mut self, ctx: &egui::Context, release: Release) {
        self.install_using(ctx, move || {
            let install = self_update::current(&APP)
                .ok_or(tr!("This installation is managed externally. Update it with its package manager or open Releases."))?;
            let platform = Platform::current().ok_or(tr!("No installer is available for this platform."))?;
            let http = Http::new(concat!("Animabyte/", env!("CARGO_PKG_VERSION")))?;
            let paths = Paths::for_app(&APP)?;
            self_update::prepare_update(
                &APP,
                &install,
                &release,
                platform,
                &http,
                &paths,
                &Stop::default(),
                &mut |_| {},
                &stable_choice,
                Some(VERSION),
            )
        });
    }

    fn install_using(&mut self, ctx: &egui::Context, install: impl FnOnce() -> Result<self_update::Restart, String> + Send + 'static) {
        self.installing = true;
        self.message = tr!("Downloading and verifying the update…").into();
        let (tx, rx) = channel();
        self.worker = Some(rx);
        let ctx = ctx.clone();
        let result = std::thread::Builder::new().name("release-install".into()).spawn(move || {
            let result = install();
            let _ = tx.send(Reply::Installed(result));
            ctx.request_repaint();
        });
        if let Err(error) = result {
            self.worker = None;
            self.installing = false;
            self.message = error.to_string();
        }
    }
    /// Returns true while installing: the caller pauses editing and starting work until restart.
    pub fn show(&mut self, ctx: &egui::Context, safe_to_install: bool) -> bool {
        if std::mem::take(&mut self.requested) {
            self.check(ctx);
        }
        // The Fortibyte notice: the check at start on the first frame, the answers, and the
        // release page in the browser on Download.
        self.notice.0.tick(self.notice.0.start_preference(), waker(ctx));
        if let Some(url) = show_notice(&mut self.notice.0, ctx) {
            ctx.open_url(egui::OpenUrl::new_tab(url));
        }
        if std::mem::take(&mut self.read_outcome_requested)
            && let Ok(paths) = Paths::for_app(&APP)
        {
            self.apply_outcome(self_update::take_outcome(&paths, VERSION));
        }
        let reply = self.worker.as_ref().map(Receiver::try_recv);
        match reply {
            Some(Ok(Reply::Checked(result, installable))) => {
                self.installable = installable;
                self.worker = None;
                self.checked(result);
            }
            Some(Ok(Reply::Installed(result))) => {
                self.worker = None;
                match result {
                    Ok(restart) => {
                        self.restart = Some(restart);
                        self.message = tr!("Update ready. Restarting…").into();
                    }
                    Err(error) => {
                        self.installing = false;
                        self.message = error;
                    }
                }
            }
            Some(Err(TryRecvError::Disconnected)) => {
                self.worker = None;
                self.installing = false;
                self.message = tr!("The update worker stopped unexpectedly. Try checking again.").into();
            }
            _ => {}
        }
        if self.restart.is_some() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        } else if self.installing && ctx.input(|i| i.viewport().close_requested()) {
            // The platform helper may be replacing files. Keep this process alive until it finishes.
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
        }
        if self.worker.is_some() {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }
        if self.open {
            let mut open = true;
            let mut install = false;
            let mut again = false;
            crate::windows::new(ctx, tr!("Check for Updates"))
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
                .default_width(440.0)
                .max_width((ctx.content_rect().width() - 32.0).max(160.0))
                .show(ctx, |ui| {
                    ui.label(tr!("Animabyte {version}", version = VERSION));
                    ui.label(&self.message);
                    if !safe_to_install && self.release.is_some() {
                        ui.label(tr!("Save your work and stop running tasks before installing an update."));
                    }
                    if self.release.is_some() && !self.installable {
                        ui.label(tr!("Use Releases or your package manager to update this installation."));
                    }
                    ui.horizontal(|ui| {
                        if let Some(release) = &self.release {
                            let _ = release; // Fortibyte fork: no releases page.
                            install = ui
                                .add_enabled(
                                    safe_to_install && self.installable && self.worker.is_none() && self.restart.is_none(),
                                    egui::Button::new(tr!("Update and restart")),
                                )
                                .clicked();
                        } else {
                            // Fortibyte fork: no releases page.
                        }
                        again = ui.add_enabled(self.worker.is_none() && !self.installing, egui::Button::new(tr!("Check again"))).clicked();
                    });
                });
            self.open = open || self.installing;
            if install && let Some(release) = self.release.clone() {
                self.install(ctx, release);
            }
            if again {
                self.check(ctx);
            }
        }
        self.installing
    }
    fn apply_outcome(&mut self, outcome: Option<self_update::Outcome>) {
        match outcome {
            Some(self_update::Outcome::Installed(version)) => {
                self.open = true;
                self.message = tr!("Updated to {version}.", version = version);
            }
            Some(self_update::Outcome::Failed(error)) => {
                self.open = true;
                self.message = tr!("The update failed: {error}", error = error);
            }
            None => {}
        }
    }

    fn checked(&mut self, result: Result<Option<Release>, String>) {
        match result {
            Ok(Some(release)) => {
                self.message = tr!("{version} is available.", version = release.version_label());
                self.release = Some(release);
            }
            Ok(None) => {
                self.message = tr!("You're up to date.").into();
                self.release = None;
            }
            Err(error) => {
                self.message = tr!("Couldn't check for updates: {error}", error = error);
                self.release = None;
            }
        }
    }
    /// Start the prepared helper only after the app's normal exit path has accepted closing.
    pub fn finish(&mut self) {
        if let Some(restart) = self.restart.take()
            && let Err(error) = restart.start()
        {
            eprintln!("Couldn't restart after updating: {error}");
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
    // Above the stage and panels, in the bottom-right corner of the window.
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

/// Runs the Windows installation helper before opening a normal application window.
pub fn finish_helper() -> Option<Result<(), String>> {
    self_update::finish(&APP, &std::env::args_os().skip(1).collect::<Vec<_>>())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn draw(updates: &mut Updates, safe: bool, close: bool) -> egui::FullOutput {
        let ctx = egui::Context::default();
        let mut input =
            egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(640.0, 400.0))), ..Default::default() };
        if close {
            input.viewports.entry(egui::ViewportId::ROOT).or_default().events.push(egui::ViewportEvent::Close);
        }
        let mut output = ctx.run_ui(input, |ui| {
            updates.show(ui.ctx(), safe);
        });
        output.textures_delta.clear();
        output
    }

    #[test]
    fn a_launcher_pin_stops_the_real_check_before_network_access() {
        const CHILD: &str = "CRAFT_UPDATE_PIN_TEST_CHILD";
        if std::env::var_os(CHILD).is_some() {
            assert!(stable_choice().is_err());
            let mut updates = Updates::default();
            updates.check(&egui::Context::default());
            let reply = updates
                .worker
                .as_ref()
                .expect("check worker")
                .recv_timeout(std::time::Duration::from_secs(5))
                .expect("pin check finishes without network");
            let (tx, rx) = channel();
            tx.send(reply).expect("receiver");
            updates.worker = Some(rx);
            draw(&mut updates, true, false);
            assert!(updates.message.contains("Fortibyte Studio"));
            assert!(updates.release.is_none());
            assert!(!updates.installable);
            assert!(finish_helper().is_none());
            #[cfg(target_os = "linux")]
            {
                // This child has an isolated XDG data folder; never consume a user's update record.
                let paths = Paths::for_app(&APP).expect("isolated app folders");
                std::fs::create_dir_all(paths.logs()).expect("test logs");
                let failure = paths.logs().join("self-update-error.txt");
                std::fs::write(&failure, "test installer failure").expect("test failure record");
                let mut restarted = Updates::default();
                restarted.startup();
                draw(&mut restarted, true, false);
                assert!(restarted.open);
                assert!(restarted.message.contains("test installer failure"));
                assert!(!failure.exists(), "the helper result is consumed exactly once");
                restarted.open = false;
                restarted.startup();
                draw(&mut restarted, true, false);
                assert!(!restarted.open, "the old failure must not reappear on the next start");
            }

            return;
        }
        // Keep the process environment and the user's actual version choices untouched.
        let dir = std::env::temp_dir().join(format!("{}-updater-pin-test-{}", APP.id, std::process::id()));
        std::fs::create_dir_all(&dir).expect("test folder");
        let path = dir.join("versions.json");
        std::fs::write(&path, format!(r#"{{"apps":{{"{}":{{"Pinned":"0.1.0"}}}}}}"#, APP.id)).expect("test pin");
        let status = std::process::Command::new(std::env::current_exe().expect("test binary"))
            .args(["--exact", "updates::tests::a_launcher_pin_stops_the_real_check_before_network_access"])
            .env(CHILD, "1")
            .env(craft_update::pins::PATH_ENV, &path)
            .env("XDG_DATA_HOME", dir.join("data"))
            .status()
            .expect("isolated pin test");
        std::fs::remove_dir_all(dir).expect("remove test folder");
        assert!(status.success());
    }
    #[test]
    fn available_release_is_shown_but_never_installed_without_confirmation() {
        let release = Release { tag: "v99.0.0".into(), html_url: APP.releases_url(), ..Release::default() };
        let (tx, rx) = channel();
        tx.send(Reply::Checked(Ok(Some(release)), false)).expect("receiver is alive");
        let mut updates = Updates { open: true, worker: Some(rx), ..Updates::default() };
        let output = draw(&mut updates, false, false);
        assert!(updates.message.contains("99.0.0"));
        assert!(!output.shapes.is_empty(), "the result window must be rendered");
        assert!(updates.worker.is_none());
        assert!(!updates.installing);
        assert!(!updates.installable, "externally managed installs must only offer Releases");
        updates.installable = true;
        draw(&mut updates, true, false);
        assert!(!updates.installing, "an available update alone must never install");
    }

    #[test]
    fn checks_run_off_thread_and_repeated_requests_share_the_worker() {
        let ctx = egui::Context::default();
        let (started, wait) = channel();
        let mut updates = Updates::default();
        updates.check_using(&ctx, move || {
            wait.recv().expect("release test worker");
            (Ok(None), false)
        });
        assert!(updates.worker.is_some());
        updates.check_using(&ctx, || panic!("must not start a second check"));
        draw(&mut updates, false, false);
        started.send(()).expect("worker waiting");
        let reply = updates.worker.as_ref().expect("worker").recv_timeout(std::time::Duration::from_secs(5)).expect("worker finishes");
        let (tx, rx) = channel();
        tx.send(reply).expect("receiver");
        updates.worker = Some(rx);
        draw(&mut updates, true, false);
        assert_eq!(updates.message, "You're up to date.");
        assert!(updates.worker.is_none());
    }

    #[test]
    fn an_install_failure_unlocks_editing_and_close_is_cancelled_until_it_finishes() {
        let ctx = egui::Context::default();
        let (finish, wait) = channel();
        let mut updates = Updates { open: true, ..Updates::default() };
        updates.install_using(&ctx, move || {
            wait.recv().expect("release test worker");
            Err("signature verification failed".into())
        });
        assert!(updates.installing);
        let output = draw(&mut updates, false, true);
        assert!(output.viewport_output.values().any(|v| v.commands.contains(&egui::ViewportCommand::CancelClose)));
        finish.send(()).expect("worker waiting");
        let reply = updates.worker.as_ref().expect("worker").recv_timeout(std::time::Duration::from_secs(5)).expect("worker finishes");
        let (tx, rx) = channel();
        tx.send(reply).expect("receiver");
        updates.worker = Some(rx);
        draw(&mut updates, false, false);
        assert!(!updates.installing);
        assert!(updates.worker.is_none());
        assert!(updates.restart.is_none(), "failed verification must never schedule a restart");
        assert!(updates.message.contains("signature verification failed"));
        updates.finish();
        updates.apply_outcome(None);
    }
    #[test]
    fn unsaved_inactive_documents_prevent_installation() {
        let ctx = egui::Context::default();
        let session = anicraft_engine::Session::new(anicraft_engine::doc::sample::demo());
        let mut app = crate::app::App::with_context(&ctx, session, Some(std::path::PathBuf::from("unused.png")));
        assert!(safe_to_install(&app));

        assert!(app.run("draw.rect", serde_json::json!({"x": 0, "y": 0, "w": 10, "h": 10})).is_some());
        assert!(app.perform("file.new", serde_json::json!({})).is_some());

        assert_eq!(app.tabs.len(), 2);
        assert!(!app.s.is_dirty(), "the active document is clean");
        assert!(!safe_to_install(&app), "the inactive document has unsaved changes");
    }

    #[test]
    fn uncommitted_stage_text_and_pen_paths_prevent_installation() {
        let ctx = egui::Context::default();
        let session = anicraft_engine::Session::new(anicraft_engine::doc::sample::demo());
        let mut app = crate::app::App::with_context(&ctx, session, Some(std::path::PathBuf::from("unused.png")));
        assert!(!app.s.is_dirty());
        assert!(safe_to_install(&app));
        let mut te = crate::app::TextEditing::new(egui::Pos2::ZERO, None, None, &app.s.text_style);
        te.text = "Uncommitted stage text".into();
        te.focus = false;
        app.text_edit = Some(te);
        assert!(!app.s.is_dirty(), "the edit has not reached Session yet");
        assert!(!safe_to_install(&app), "restarting would discard the text buffer");
        app.text_edit = None;
        app.pen = Some(crate::pathtools::PenPath { knots: vec![[anicraft_engine::geom::Vec2::ZERO; 3]], ..Default::default() });
        assert!(!app.s.is_dirty());
        assert!(!safe_to_install(&app), "an unfinished Pen path is also pending work");
        app.pen = None;
        assert!(safe_to_install(&app));
        app.s.begin_gesture("pending edit");
        assert!(!safe_to_install(&app), "an engine gesture must finish first");
    }

    #[test]
    fn a_failed_helper_is_reported_when_the_old_app_restarts() {
        let mut updates = Updates::default();
        updates.apply_outcome(Some(self_update::Outcome::Failed("installer refused the update".into())));
        assert!(updates.open);
        assert!(updates.message.contains("installer refused the update"));
        assert!(updates.worker.is_none());
        assert!(!updates.installing);
    }

    #[test]
    fn a_successful_restart_reports_the_installed_version() {
        let mut updates = Updates::default();
        let version = craft_update::version::parse("1.2.3").expect("valid test version");
        updates.apply_outcome(Some(self_update::Outcome::Installed(version)));
        assert!(updates.open);
        assert!(updates.message.contains("1.2.3"));
    }

    #[test]
    fn a_manual_check_reports_success_and_failure() {
        let mut updates = Updates::default();
        updates.checked(Ok(None));
        assert_eq!(updates.message, "You're up to date.");
        updates.checked(Err("network unavailable".into()));
        assert!(updates.message.contains("network unavailable"));
        assert!(updates.release.is_none());
    }
    #[test]
    fn a_dropped_worker_reports_failure_and_unblocks_the_app() {
        let (tx, rx) = channel();
        drop(tx);
        let mut updates = Updates { worker: Some(rx), installing: true, ..Updates::default() };
        assert!(!updates.show(&egui::Context::default(), false));
        assert!(updates.message.contains("stopped unexpectedly"));
    }

    // The Fortibyte update notice, in the whole app: a catalog on 127.0.0.1 and a temporary
    // configuration folder stand in for the real ones.
    use fortibyte_update::testing::{CatalogServer, Reply as CatalogReply, TempConfig, catalog, release_url};
    use std::time::{Duration, Instant};

    fn newer() -> String {
        catalog("anicraft", "Animabyte", "99.0.0", &release_url("animabyte-v99.0.0"))
    }

    /// The whole app, headless, its checks reading the catalog from `server` and keeping their
    /// files in `config`; `at_start`: the desktop app's check at start.
    fn notice_app(config: &TempConfig, server: &CatalogServer, at_start: bool) -> (crate::app::App, egui::Context) {
        let ctx = egui::Context::default();
        let session = anicraft_engine::Session::new(anicraft_engine::doc::sample::demo());
        // Screenshot mode: default preferences, no autosave, no plug-in folder.
        let mut app = crate::app::App::with_context(&ctx, session, Some(std::path::PathBuf::from("unused.png")));
        app.updates.enable_checks(config.settings(server), at_start);
        (app, ctx)
    }

    /// One headless frame of the whole app with `events`.
    fn app_frame(ctx: &egui::Context, app: &mut crate::app::App, events: Vec<egui::Event>) -> egui::FullOutput {
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1600.0, 940.0))), events, ..Default::default() };
        let mut output = ctx.run_ui(input, |ui| app.frame(ui));
        output.textures_delta.clear();
        output
    }

    /// Where a drawn text containing `text` is, if the frame drew one.
    fn drawn(output: &egui::FullOutput, text: &str) -> Option<egui::Pos2> {
        fn find(shape: &egui::Shape, text: &str) -> Option<egui::Pos2> {
            match shape {
                egui::Shape::Text(t) if t.galley.text().contains(text) => Some(shape.visual_bounding_rect().center()),
                egui::Shape::Vec(shapes) => shapes.iter().find_map(|s| find(s, text)),
                _ => None,
            }
        }
        output.shapes.iter().find_map(|clipped| find(&clipped.shape, text))
    }

    /// Runs frames until the app draws `text`, then a few more: a new notice is laid out on its
    /// first frame and drawn in its place from the next. Returns the last frame.
    fn wait_for_text(ctx: &egui::Context, app: &mut crate::app::App, text: &str) -> egui::FullOutput {
        let deadline = Instant::now() + Duration::from_secs(30);
        loop {
            let output = app_frame(ctx, app, Vec::new());
            if drawn(&output, text).is_some() {
                break;
            }
            assert!(Instant::now() < deadline, "timed out waiting for {text:?}");
            std::thread::sleep(Duration::from_millis(5));
        }
        app_frame(ctx, app, Vec::new());
        app_frame(ctx, app, Vec::new());
        app_frame(ctx, app, Vec::new())
    }

    fn run_for(ctx: &egui::Context, app: &mut crate::app::App, time: Duration) -> egui::FullOutput {
        let deadline = Instant::now() + time;
        let mut output = app_frame(ctx, app, Vec::new());
        while Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(5));
            output = app_frame(ctx, app, Vec::new());
        }
        output
    }

    /// A click at `at`; returns what the frames after it asked the platform to do.
    fn click(ctx: &egui::Context, app: &mut crate::app::App, at: egui::Pos2) -> Vec<egui::OutputCommand> {
        let button = |pressed| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE };
        let mut commands = Vec::new();
        for events in [vec![egui::Event::PointerMoved(at)], vec![button(true)], vec![button(false)], Vec::new(), Vec::new()] {
            commands.extend(app_frame(ctx, app, events).platform_output.commands);
        }
        commands
    }

    /// Clicks Help in the menu bar, then the item whose label contains `item`.
    fn help_item(ctx: &egui::Context, app: &mut crate::app::App, item: &str) {
        let help = crate::menus::TOP_MENUS.iter().position(|t| *t == "Help").expect("a Help menu");
        let title = app.menu_keys.top_ids().get(help).copied().expect("the Help title");
        let at = ctx.read_response(title).map(|r| r.rect.center()).expect("the Help title is drawn");
        click(ctx, app, at);
        let output = app_frame(ctx, app, Vec::new());
        let at = drawn(&output, item).unwrap_or_else(|| panic!("Help has {item:?}"));
        click(ctx, app, at);
    }

    #[test]
    fn the_check_at_start_shows_the_notice_and_download_opens_the_release_page() {
        let config = TempConfig::new("animabyte-start");
        let server = CatalogServer::start(newer());
        let (mut app, ctx) = notice_app(&config, &server, true);
        let output = wait_for_text(&ctx, &mut app, "Animabyte 99.0.0 is available");
        assert_eq!(server.connections(), 1);
        let at = drawn(&output, fortibyte_update::DOWNLOAD).expect("a Download button");
        let opened: Vec<String> = click(&ctx, &mut app, at)
            .into_iter()
            .filter_map(|c| match c {
                egui::OutputCommand::OpenUrl(open) => Some(open.url),
                _ => None,
            })
            .collect();
        assert_eq!(opened, [release_url("animabyte-v99.0.0")]);
        assert!(app.updates.notice().is_none(), "Download closes the notice");
        assert!(!app.updates.installing, "nothing is installed");
    }

    #[test]
    fn the_check_at_start_runs_only_when_the_desktop_app_turns_it_on() {
        for on in [false, true] {
            let config = TempConfig::new(if on { "animabyte-start-on" } else { "animabyte-start-off" });
            let server = CatalogServer::start(newer());
            let (mut app, ctx) = notice_app(&config, &server, on);
            run_for(&ctx, &mut app, Duration::from_millis(800));
            assert_eq!(server.connections(), usize::from(on), "check at start {on}");
        }
    }

    #[test]
    fn help_check_for_updates_reports_its_outcome() {
        let config = TempConfig::new("animabyte-menu");
        let server = CatalogServer::start(catalog("anicraft", "Animabyte", VERSION, &release_url("x")));
        let (mut app, ctx) = notice_app(&config, &server, false);
        run_for(&ctx, &mut app, Duration::from_millis(100));
        help_item(&ctx, &mut app, "Check for Updates");
        wait_for_text(&ctx, &mut app, "is the newest version");
        assert_eq!(server.connections(), 1, "the check asked the catalog");

        let failing = CatalogServer::reply(CatalogReply::Raw(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec()));
        app.updates.enable_checks(config.settings(&failing), false);
        app.updates.check(&ctx);
        wait_for_text(&ctx, &mut app, "Could not check for updates");
    }

    #[test]
    fn with_the_switch_off_nothing_reaches_the_network() {
        let config = TempConfig::new("animabyte-off");
        config.turn_off();
        let server = CatalogServer::start(newer());
        let (mut app, ctx) = notice_app(&config, &server, true);
        let output = run_for(&ctx, &mut app, Duration::from_millis(800));
        assert!(drawn(&output, "is available").is_none());
        help_item(&ctx, &mut app, "Check for Updates");
        wait_for_text(&ctx, &mut app, "Checking for updates is turned off");
        assert_eq!(server.connections(), 0, "no request with update-check.json off");
    }

    /// Unticking Help › "Check for updates when Animabyte starts" keeps the next start off the
    /// network; Help › Check for Updates still asks.
    #[test]
    fn the_start_box_keeps_the_next_start_off_the_network() {
        let config = TempConfig::new("animabyte-pref");
        let server = CatalogServer::start(newer());
        let (mut app, ctx) = notice_app(&config, &server, true);
        assert!(app.updates.checks_at_start(), "on by default");
        wait_for_text(&ctx, &mut app, "Animabyte 99.0.0 is available");
        help_item(&ctx, &mut app, "Check for updates when Animabyte starts");
        assert!(!app.updates.checks_at_start());
        assert!(!fortibyte_update::at_start_on(config.path(), "anicraft"), "kept in the configuration folder");
        // A day later: without this the 24 hours since the first start would keep the next one
        // quiet whatever the preference says.
        std::fs::remove_file(config.path().join(fortibyte_update::FOLDER).join(fortibyte_update::STATE_FILE)).expect("the state file");
        drop(app);

        // The next start reads the preference and asks nothing.
        let (mut app, ctx) = notice_app(&config, &server, true);
        assert!(!app.updates.checks_at_start());
        let output = run_for(&ctx, &mut app, Duration::from_millis(800));
        assert_eq!(server.connections(), 1, "nothing is asked at the next start");
        assert!(drawn(&output, "is available").is_none());
        help_item(&ctx, &mut app, "Check for Updates");
        wait_for_text(&ctx, &mut app, "Animabyte 99.0.0 is available");
        assert_eq!(server.connections(), 2, "a check on request still asks");
    }
}
