//! Fortibyte: the apps of the version catalog as a backend with a suite folder shows them. An app
//! the catalog offers and isn't installed can be installed, one installed at an older version is
//! announced with its new version and can be updated, every installed app can be removed, and the
//! Check for updates switch tells the backend to stop reading the catalog. A newer Fortibyte Studio
//! is announced with a button that opens its release page, and an app the suite hasn't published
//! yet is offered as soon as the catalog lists it.
//! `ARTCRAFT_LAUNCHER_SNAPSHOTS=<dir>` also saves screenshots.
#![cfg(not(target_arch = "wasm32"))]

use std::cell::RefCell;
use std::rc::Rc;

use artcraft_launcher_core::protocol::{Backend, Capabilities, Command, Event, JobPhase, LatestRelease, Origin, Source};
use artcraft_launcher_core::release::{Asset, Release};
use artcraft_launcher_core::{Arch, InstallSource, Installed, Os, Platform, version};
use artcraft_launcher_ui_egui::{Host, LauncherUi, Settings};
use egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;

const NOW: i64 = 1_791_500_000;
const SUITE_FOLDER: &str = r"C:\Users\someone\Fortibyte Suite";

/// A backend with a suite folder, like the desktop one, that remembers what it was asked.
struct SuiteBackend {
    events: Rc<RefCell<Vec<Event>>>,
    sent: Rc<RefCell<Vec<Command>>>,
}

impl Backend for SuiteBackend {
    fn send(&mut self, command: Command) {
        self.sent.borrow_mut().push(command);
    }
    fn poll(&mut self) -> Vec<Event> {
        std::mem::take(&mut *self.events.borrow_mut())
    }
    fn capabilities(&self) -> Capabilities {
        Capabilities { manage_apps: true, reveal_label: "Show in Explorer", self_update: false, desktop_shortcuts: false }
    }
    fn platform(&self) -> Option<Platform> {
        Some(Platform { os: Os::Windows, arch: Arch::X64 })
    }
    fn now(&self) -> i64 {
        NOW + LATER.get()
    }
    fn suite_folder(&self) -> Option<String> {
        Some(SUITE_FOLDER.into())
    }
    fn can_make_default(&self) -> bool {
        true
    }
}

thread_local! {
    /// How long after [`NOW`] the backend's clock is.
    static LATER: std::cell::Cell<i64> = const { std::cell::Cell::new(0) };
}

struct NoHost;
impl Host for NoHost {}

/// The catalog's release of `name` (`Slidebyte`) at `v`, with its Windows archive.
fn catalog_release(name: &str, v: &str) -> Release {
    let file = format!("{}-{v}-windows-x64.zip", name.to_lowercase());
    Release {
        tag: format!("v{v}"),
        version: version::parse(v),
        name: format!("{name} {v}"),
        html_url: "https://github.com/HariSeldon343/fortibyte-suite/releases/tag/v2026.12.06".into(),
        assets: vec![Asset {
            url: format!("https://github.com/HariSeldon343/fortibyte-suite/releases/download/v2026.12.06/{file}"),
            name: file,
            size: 16_571_266,
            sha256: Some("1df60b45b72da7ab78ce5ae3e48b4ce502ae7dea3d5da03dd8e202736e75703c".into()),
        }],
        ..Release::default()
    }
}

fn in_suite(id: &str, v: &str) -> Installed {
    Installed {
        version: version::parse(v),
        source: InstallSource::Launcher,
        location: format!(r"{SUITE_FOLDER}\{id}\{id}.exe"),
        package: None,
        externally_managed: false,
        origin: None,
        installation: None,
    }
}

/// Slidebyte offered and not installed, Cellabyte installed at 0.7.0 with 0.7.1 out, Testobyte up
/// to date, Pdfbyte not in the catalog; nothing else installed.
fn catalog_events() -> Vec<Event> {
    let found = |id: &str, name: &str, v: &str| Event::Latest { app: id.into(), latest: LatestRelease::Found(catalog_release(name, v)), from: Origin::ArtCraftApi };
    let mut ev = vec![found("deckcraft", "Slidebyte", "0.7.0"), found("gridcraft", "Cellabyte", "0.7.1"), found("wordcraft", "Testobyte", "0.7.0")];
    ev.push(Event::Latest { app: "pdfcraft".into(), latest: LatestRelease::None, from: Origin::ArtCraftApi });
    for app in &artcraft_launcher_core::SUITE {
        let installed = match app.id {
            "gridcraft" => Some(in_suite("gridcraft", "0.7.0")),
            "wordcraft" => Some(in_suite("wordcraft", "0.7.0")),
            _ => None,
        };
        ev.push(Event::Detected { app: app.id.into(), installed });
    }
    ev.push(Event::Installable { app: "gridcraft".into(), installable: true });
    ev.push(Event::Installable { app: "wordcraft".into(), installable: true });
    ev.push(Event::CheckFinished { at: NOW - 60, source: Source::Feed, rate_limited_until: None });
    ev
}

fn harness(events: Vec<Event>) -> (Harness<'static, Option<LauncherUi>>, Rc<RefCell<Vec<Command>>>, Rc<RefCell<Vec<Event>>>) {
    artcraft_launcher_ui_egui::i18n::set_test_lang(artcraft_launcher_ui_egui::i18n::Lang::EN);
    let sent = Rc::new(RefCell::new(Vec::new()));
    let queue = Rc::new(RefCell::new(events));
    let mut backend = Some(SuiteBackend { events: queue.clone(), sent: sent.clone() });
    let harness = egui_kittest::HarnessBuilder::default()
        .with_accessibility_check(true)
        .with_render_cursor(false)
        .with_size(egui::vec2(1180.0, 3200.0))
        .with_context_setup(|ctx| {
            artcraft_launcher_ui_egui::framework::install_headless(ctx);
            artcraft_launcher_ui_egui::theme::install_fonts(ctx, None);
            egui_extras::install_image_loaders(ctx);
            artcraft_launcher_ui_egui::theme::apply(ctx, artcraft_launcher_ui_egui::theme::ThemeChoice::Light);
        })
        .build_ui_state(
            move |ui, state: &mut Option<LauncherUi>| {
                if state.is_none()
                    && let Some(b) = backend.take()
                {
                    let settings = Settings {
                        notify: false,
                        theme: artcraft_launcher_ui_egui::theme::ThemeChoice::Light,
                        ..Settings::default()
                    };
                    *state = Some(LauncherUi::new(ui.ctx(), Box::new(b), settings));
                }
                if let Some(l) = state.as_mut() {
                    l.logic(&ui.ctx().clone(), &mut NoHost);
                    l.ui(ui, &mut NoHost);
                }
            },
            None,
        );
    (harness, sent, queue)
}

fn snapshot(h: &mut Harness<'_, Option<LauncherUi>>, name: &str) {
    let Some(dir) = std::env::var_os("ARTCRAFT_LAUNCHER_SNAPSHOTS") else { return };
    assert!(!name.is_empty() && !name.contains(['/', '\\']));
    let img = h.render().unwrap();
    img.save(std::path::Path::new(&dir).join(format!("{name}.png"))).unwrap();
}

#[test]
fn catalog_apps_offer_install_update_and_uninstall() {
    let (mut h, sent, _) = harness(catalog_events());
    h.run_steps(8);
    snapshot(&mut h, "fortibyte-catalog-grid");
    // The new version is announced on the card, with Update beside Open.
    assert!(h.query_all_by_label("Update available").count() >= 1, "the update isn't announced");
    h.get_by_label("Update to 0.7.1").click();
    h.run_steps(3);
    // Slidebyte installs at once: there is no folder to choose, the suite folder is fixed.
    assert_eq!(h.query_all_by_label("Install").count(), 1, "only Slidebyte is offered to install");
    h.get_by_label("Install").click();
    h.run_steps(3);
    assert!(h.query_by_label("Choose…").is_none() && h.query_by_label("Install Slidebyte").is_none(), "no install folder dialog");
    {
        let sent = sent.borrow();
        assert!(sent.iter().any(|c| matches!(c, Command::Install { app } if app == "gridcraft")), "{sent:?}");
        assert!(sent.iter().any(|c| matches!(c, Command::Install { app } if app == "deckcraft")), "{sent:?}");
    }
    // An app the catalog doesn't list is still "Coming soon".
    assert!(h.query_all_by_label("Coming soon").count() >= 1);
    // Testobyte is up to date: Open, and Uninstall in its menu, after a question.
    h.get_by_role_and_label(Role::Button, "More actions for Testobyte").click();
    h.run_steps(3);
    assert!(h.query_by_label("Choose version").is_none(), "the catalog has no version list");
    h.get_by_label("Uninstall…").click();
    h.run_steps(4);
    h.get_by_role_and_label(Role::Label, "Uninstall Testobyte?");
    snapshot(&mut h, "fortibyte-uninstall-prompt");
    assert!(!sent.borrow().iter().any(|c| matches!(c, Command::Uninstall { .. })), "nothing is removed before the answer");
    h.get_by_label("Uninstall").click();
    h.run_steps(3);
    assert!(sent.borrow().iter().any(|c| matches!(c, Command::Uninstall { app } if app == "wordcraft")));
}

#[test]
fn the_switch_in_settings_turns_update_checks_off() {
    let (mut h, sent, _) = harness(catalog_events());
    h.run_steps(8);
    // At first the backend is told to read the catalog.
    assert!(sent.borrow().iter().any(|c| matches!(c, Command::Configure(o) if !o.update_checks_off)));
    h.get_by_label("Settings").click();
    h.run_steps(4);
    // The suite folder is shown, not a folder to choose; the old schedule is not offered.
    h.get_by_label(SUITE_FOLDER);
    assert!(h.query_by_label("Browse…").is_none());
    assert!(h.query_by_label("Only when I ask").is_none() && h.query_by_label("Automatically").is_none());
    snapshot(&mut h, "fortibyte-settings");
    h.get_by_role_and_label(Role::CheckBox, "Check for updates").click();
    h.run_steps(3);
    assert!(!h.state().as_ref().unwrap().settings.check_updates);
    assert!(sent.borrow().iter().any(|c| matches!(c, Command::Configure(o) if o.update_checks_off)));
}

#[test]
fn turned_off_the_offers_are_withdrawn() {
    let (mut h, _, queue) = harness(catalog_events());
    h.run_steps(8);
    assert_eq!(h.query_all_by_label("Install").count(), 1);
    // What the desktop backend sends once Check for updates is off.
    for app in &artcraft_launcher_core::SUITE {
        queue.borrow_mut().push(Event::Latest {
            app: app.id.into(),
            latest: LatestRelease::Failed(artcraft_launcher_core::fortibyte::CHECKS_OFF.into()),
            from: Origin::ArtCraftApi,
        });
    }
    h.run_steps(6);
    assert!(h.query_by_label("Install").is_none(), "Install is still offered");
    assert!(h.query_by_label("Update to 0.7.1").is_none(), "Update is still offered");
    assert!(h.query_all_by_label("Not available").count() >= 1);
    snapshot(&mut h, "fortibyte-checks-off");
}

const LAUNCHER_PAGE: &str = "https://github.com/HariSeldon343/fortibyte-suite/releases/tag/v2027.01.01";

/// What the desktop backend says when the catalog announces Fortibyte Studio `v` with `page`.
fn launcher_offer(v: &str, page: &str) -> Event {
    Event::FortibyteLauncher(Some(artcraft_launcher_core::fortibyte::LauncherRelease {
        version: version::Version::parse(v).unwrap(),
        release_url: page.into(),
        archives: Default::default(),
    }))
}

/// [`launcher_offer`] to a copy that can be replaced: with its archive.
fn launcher_update(v: &str) -> Event {
    let archive = artcraft_launcher_core::fortibyte::Archive {
        url: format!("https://github.com/HariSeldon343/fortibyte-suite/releases/download/v2027.01.01/fortibyte-studio-{v}-windows-x64.zip"),
        name: format!("fortibyte-studio-{v}-windows-x64.zip"),
        size: 20_000_000,
        sha256: "0".repeat(64),
    };
    let Event::FortibyteLauncher(Some(mut offer)) = launcher_offer(v, LAUNCHER_PAGE) else { unreachable!() };
    offer.archives.insert("windows-x64".into(), archive);
    Event::FortibyteLauncher(Some(offer))
}

/// Clicks `label` and returns the URLs the app asked to open in the frames after the click.
fn click_opens(h: &mut Harness<'_, Option<LauncherUi>>, role: Role, label: &str) -> Vec<String> {
    h.get_by_role_and_label(role, label).click();
    let mut opened = Vec::new();
    for _ in 0..3 {
        h.step();
        opened.extend(h.output().platform_output.commands.iter().filter_map(|c| match c {
            egui::OutputCommand::OpenUrl(o) => Some(o.url.clone()),
            _ => None,
        }));
    }
    opened
}

#[test]
fn a_newer_launcher_is_announced_and_download_opens_its_release_page() {
    let mut events = catalog_events();
    events.push(launcher_offer("99.0.0", LAUNCHER_PAGE));
    let (mut h, sent, queue) = harness(events);
    h.run_steps(8);
    h.get_by_label("Fortibyte Studio 99.0.0 is available.");
    snapshot(&mut h, "fortibyte-launcher-announced");
    assert_eq!(click_opens(&mut h, Role::Button, "Download"), [LAUNCHER_PAGE]);
    // Only the page: the launcher doesn't download, install or replace itself.
    assert!(!sent.borrow().iter().any(|c| matches!(c, Command::UpdateLauncher | Command::Install { .. })), "{:?}", sent.borrow());
    // Dismissed, it stays closed even when a later check announces the same version again.
    h.get_by_role_and_label(Role::Button, "Dismiss").click();
    h.run_steps(3);
    assert!(h.query_by_label("Fortibyte Studio 99.0.0 is available.").is_none(), "still shown after Dismiss");
    queue.borrow_mut().push(launcher_offer("99.0.0", LAUNCHER_PAGE));
    h.run_steps(4);
    assert!(h.query_by_label("Fortibyte Studio 99.0.0 is available.").is_none(), "the same announcement came back");
    // A newer version is a new announcement.
    queue.borrow_mut().push(launcher_offer("99.1.0", LAUNCHER_PAGE));
    h.run_steps(4);
    h.get_by_label("Fortibyte Studio 99.1.0 is available.");
    // A check that finds nothing newer withdraws it.
    queue.borrow_mut().push(Event::FortibyteLauncher(None));
    h.run_steps(4);
    assert!(h.query_by_label("Fortibyte Studio 99.1.0 is available.").is_none());
}

#[test]
fn a_launcher_that_can_be_replaced_updates_from_its_announcement() {
    use artcraft_launcher_core::catalog::LAUNCHER_ID;
    let mut events = catalog_events();
    events.push(launcher_update("99.0.0"));
    let (mut h, sent, queue) = harness(events);
    h.run_steps(8);
    h.get_by_label("Fortibyte Studio 99.0.0 is available.");
    assert!(h.query_by_role_and_label(Role::Button, "Download").is_none(), "the page instead of the update");
    // The desktop notification has told of it.
    let notified = h.state().as_ref().unwrap().settings.notified.clone();
    assert_eq!(notified.get(LAUNCHER_ID).map(String::as_str), Some("99.0.0"));
    snapshot(&mut h, "fortibyte-launcher-update");
    assert_eq!(click_opens(&mut h, Role::Button, "Update and restart"), Vec::<String>::new());
    assert_eq!(sent.borrow().iter().filter(|c| matches!(c, Command::UpdateLauncher)).count(), 1);
    // Its progress takes the buttons' place, and comes back to them when it fails.
    queue.borrow_mut().push(Event::Progress { app: LAUNCHER_ID.into(), phase: JobPhase::Downloading { done: 5_000_000, total: 20_000_000 } });
    h.run_steps(4);
    assert!(h.query_by_role_and_label(Role::Button, "Update and restart").is_none());
    snapshot(&mut h, "fortibyte-launcher-updating");
    queue.borrow_mut().push(Event::JobFinished { app: LAUNCHER_ID.into(), result: Err("no".into()) });
    h.run_steps(4);
    h.get_by_role_and_label(Role::Button, "Update and restart");
}

/// What the tests' app, Cellabyte at 0.7.0 with 0.7.1 in the catalog, or another one, gets when its
/// notice asks for its update.
fn asked_update(h: &mut Harness<'_, Option<LauncherUi>>, queue: &RefCell<Vec<Event>>, app: &str) {
    h.state_mut().as_mut().unwrap().update_app(app);
    h.run_steps(2);
    queue.borrow_mut().push(Event::CheckFinished { at: NOW, source: Source::Feed, rate_limited_until: None });
    h.run_steps(4);
}

fn updates_asked(sent: &RefCell<Vec<Command>>) -> Vec<String> {
    sent.borrow().iter().filter_map(|c| if let Command::UpdateAndOpen { app } = c { Some(app.clone()) } else { None }).collect()
}

#[test]
fn an_app_that_asks_for_its_update_gets_it_after_a_fresh_check() {
    let (mut h, sent, queue) = harness(catalog_events());
    h.run_steps(8);
    sent.borrow_mut().clear();
    h.state_mut().as_mut().unwrap().update_app("gridcraft");
    h.run_steps(3);
    assert!(sent.borrow().iter().any(|c| matches!(c, Command::CheckForUpdates { force: true })), "{:?}", sent.borrow());
    assert!(updates_asked(&sent).is_empty(), "updated before the check was done");
    queue.borrow_mut().push(Event::CheckFinished { at: NOW, source: Source::Feed, rate_limited_until: None });
    h.run_steps(4);
    assert_eq!(updates_asked(&sent), ["gridcraft"]);
    // The app is open: its card asks to close it, and the wait can be called off.
    queue.borrow_mut().push(Event::Progress { app: "gridcraft".into(), phase: JobPhase::AppOpen });
    h.run_steps(4);
    assert!(h.query_all_by_label_contains("Close Cellabyte to finish").count() >= 1);
    snapshot(&mut h, "fortibyte-app-open");
    h.get_by_role_and_label(Role::Button, "Cancel").click();
    h.run_steps(3);
    assert!(sent.borrow().iter().any(|c| matches!(c, Command::Cancel { app } if app == "gridcraft")));
}

#[test]
fn an_app_without_an_update_or_not_installed_is_left_as_it_is() {
    let (mut h, sent, queue) = harness(catalog_events());
    h.run_steps(8);
    for app in ["wordcraft", "deckcraft", "no-such-app"] {
        asked_update(&mut h, &queue, app);
        assert!(updates_asked(&sent).is_empty(), "{app}");
        assert!(h.query_by_label_contains("There is no update of").is_none(), "it may still turn up");
        LATER.set(LATER.get() + 4);
        h.run_steps(3);
        assert!(updates_asked(&sent).is_empty(), "{app}");
        assert_eq!(h.query_by_label_contains("There is no update of").is_some(), app != "no-such-app", "{app}");
        // The toast goes before the next request.
        h.run_steps(40);
        LATER.set(LATER.get() + 4);
    }
    // With checks off, it says so.
    queue.borrow_mut().push(Event::Latest { app: "gridcraft".into(), latest: LatestRelease::Failed(artcraft_launcher_core::fortibyte::CHECKS_OFF.into()), from: Origin::ArtCraftApi });
    asked_update(&mut h, &queue, "gridcraft");
    LATER.set(LATER.get() + 4);
    h.run_steps(3);
    assert!(h.query_by_label_contains("Update checks are off").is_some());
    assert!(updates_asked(&sent).is_empty());
}

#[test]
fn the_launcher_is_not_announced_with_checks_off_or_a_page_elsewhere() {
    // A page outside the public repository's releases is neither announced nor opened.
    let mut events = catalog_events();
    events.push(launcher_offer("99.0.0", "https://example.com/fortibyte-studio-99.0.0.zip"));
    let (mut h, _, queue) = harness(events);
    h.run_steps(8);
    assert!(h.query_by_label("Fortibyte Studio 99.0.0 is available.").is_none(), "announced with a page elsewhere");
    assert!(h.query_by_role_and_label(Role::Button, "Download").is_none());
    // Announced, then Check for updates turned off (the switch in Settings): gone at once, before
    // the backend's answer withdraws it.
    queue.borrow_mut().push(launcher_offer("99.0.0", LAUNCHER_PAGE));
    h.run_steps(4);
    h.get_by_label("Fortibyte Studio 99.0.0 is available.");
    h.state_mut().as_mut().unwrap().settings.check_updates = false;
    h.run_steps(4);
    assert!(h.query_by_label("Fortibyte Studio 99.0.0 is available.").is_none(), "announced with checks off");
    assert!(h.query_by_role_and_label(Role::Button, "Download").is_none());
}

#[test]
fn an_app_coming_soon_offers_install_once_the_catalog_lists_it() {
    // Every app of the suite, none installed; the catalog lists only Slidebyte.
    let mut events: Vec<Event> = artcraft_launcher_core::SUITE.iter().map(|app| Event::Detected { app: app.id.into(), installed: None }).collect();
    for app in &artcraft_launcher_core::SUITE {
        let latest = if app.id == "deckcraft" { LatestRelease::Found(catalog_release("Slidebyte", "0.7.0")) } else { LatestRelease::None };
        events.push(Event::Latest { app: app.id.into(), latest, from: Origin::ArtCraftApi });
    }
    events.push(Event::CheckFinished { at: NOW - 60, source: Source::Feed, rate_limited_until: None });
    let (mut h, sent, queue) = harness(events);
    h.run_steps(8);
    assert_eq!(h.query_all_by_label("Install").count(), 1, "only Slidebyte is offered");
    let coming_soon = h.query_all_by_label("Coming soon").count();
    assert!(coming_soon >= 1);
    // The catalog now lists Animabyte 0.3.0 with an archive for this system.
    queue.borrow_mut().push(Event::Latest { app: "anicraft".into(), latest: LatestRelease::Found(catalog_release("Animabyte", "0.3.0")), from: Origin::ArtCraftApi });
    h.run_steps(6);
    snapshot(&mut h, "fortibyte-coming-soon-listed");
    assert_eq!(h.query_all_by_label("Install").count(), 2, "Animabyte isn't offered");
    assert!(h.query_all_by_label("Coming soon").count() < coming_soon, "Animabyte is still coming soon");
    for install in h.get_all_by_label("Install").collect::<Vec<_>>() {
        install.click();
    }
    h.run_steps(3);
    assert!(sent.borrow().iter().any(|c| matches!(c, Command::Install { app } if app == "anicraft")), "{:?}", sent.borrow());
}

const CELLABYTE: &str = "Open 0.7.0 without updating. 0.7.1 stays available.";
const TESTOBYTE: &str = "Open";

fn launches(sent: &RefCell<Vec<Command>>) -> Vec<String> {
    sent.borrow().iter().filter_map(|c| matches!(c, Command::Launch { .. }).then(|| format!("{c:?}"))).collect()
}

fn defaults(sent: &RefCell<Vec<Command>>) -> Vec<String> {
    sent.borrow()
        .iter()
        .filter_map(|c| match c {
            Command::MakeDefault { app } => Some(app.clone()),
            _ => None,
        })
        .collect()
}

/// Clicks the Open of a card, by its accessible name.
fn open_app(h: &mut Harness<'_, Option<LauncherUi>>, label: &str) {
    h.get_by_label(label).click();
    h.run_steps(4);
}

/// The name of the app the question on screen is about.
fn asked(h: &Harness<'_, Option<LauncherUi>>) -> Option<&'static str> {
    ["Cellabyte", "Testobyte"].into_iter().find(|n| h.query_by_role_and_label(Role::Label, &format!("Make {n} your default app?")).is_some())
}

fn id_of(name: &str) -> &'static str {
    if name == "Cellabyte" { "gridcraft" } else { "wordcraft" }
}

#[test]
fn the_first_time_an_app_opens_it_asks_to_be_the_default() {
    let (mut h, sent, _) = harness(catalog_events());
    h.run_steps(8);
    open_app(&mut h, CELLABYTE);
    let first = asked(&h).expect("the question isn't on screen");
    snapshot(&mut h, "fortibyte-make-default");
    assert!(launches(&sent).is_empty(), "opened before the answer");
    // Closed without an answer: nothing opens, and it asks again.
    h.key_press(egui::Key::Escape);
    h.run_steps(4);
    assert_eq!(asked(&h), None);
    assert!(launches(&sent).is_empty() && defaults(&sent).is_empty(), "{:?}", sent.borrow());
    open_app(&mut h, CELLABYTE);
    assert_eq!(asked(&h), Some(first));
    h.get_by_label("Make default").click();
    h.run_steps(4);
    assert_eq!(asked(&h), None);
    assert_eq!(defaults(&sent), [id_of(first)]);
    assert_eq!(launches(&sent).len(), 1, "{:?}", sent.borrow());
    // Answered: from now on it just opens.
    open_app(&mut h, CELLABYTE);
    assert_eq!(asked(&h), None, "asked twice");
    assert_eq!((launches(&sent).len(), defaults(&sent).len()), (2, 1));
    // The other app has its own question, and "Just open it" changes nothing in the system.
    open_app(&mut h, TESTOBYTE);
    let second = asked(&h).expect("the other app doesn't ask");
    assert_ne!(first, second);
    h.get_by_label("Just open it").click();
    h.run_steps(4);
    assert_eq!((launches(&sent).len(), defaults(&sent).len()), (3, 1));
    open_app(&mut h, TESTOBYTE);
    assert_eq!(asked(&h), None, "asked again after Just open it");
    // The menu asks whenever it is chosen.
    h.get_by_role_and_label(Role::Button, &format!("More actions for {second}")).click();
    h.run_steps(3);
    h.get_by_label("Make default app…").click();
    h.run_steps(4);
    assert_eq!(asked(&h), Some(second));
}

#[test]
fn an_app_without_file_types_never_asks() {
    let mut events = catalog_events();
    events.push(Event::Detected { app: "wordcraft".into(), installed: None });
    events.push(Event::Detected { app: "gridcraft".into(), installed: None });
    events.push(Event::Detected { app: "effectcraft".into(), installed: Some(in_suite("effectcraft", "0.3.0")) });
    let (mut h, sent, _) = harness(events);
    h.run_steps(8);
    open_app(&mut h, "Open 0.3.0");
    assert!(h.query_by_label("Make default").is_none());
    assert_eq!(launches(&sent).len(), 1, "{:?}", sent.borrow());
}
