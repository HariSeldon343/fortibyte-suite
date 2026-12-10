//! Fortibyte: what an app's card draws stays clear of its buttons and inside it, at every width and
//! in Italian too. In its own test binary: the UI language is process-wide.
//! `ARTCRAFT_LAUNCHER_SNAPSHOTS=<dir>` also saves screenshots.
#![cfg(not(target_arch = "wasm32"))]

use artcraft_launcher_core::protocol::{Backend, Capabilities, Command, Event, JobPhase, LatestRelease, Origin, Source};
use artcraft_launcher_core::release::{Asset, Release};
use artcraft_launcher_core::{Arch, Os, Platform, version};
use artcraft_launcher_ui_egui::{Host, LauncherUi, Settings};
use egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;

const NOW: i64 = 1_791_500_000;
const SUITE_FOLDER: &str = r"C:\Users\someone\Fortibyte Suite";

/// A backend with a suite folder, like the desktop one.
struct SuiteBackend {
    events: Vec<Event>,
}

impl Backend for SuiteBackend {
    fn send(&mut self, _: Command) {}
    fn poll(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
    }
    fn capabilities(&self) -> Capabilities {
        Capabilities { manage_apps: true, reveal_label: "Show in Explorer", self_update: false, desktop_shortcuts: false }
    }
    fn platform(&self) -> Option<Platform> {
        Some(Platform { os: Os::Windows, arch: Arch::X64 })
    }
    fn now(&self) -> i64 {
        NOW
    }
    fn suite_folder(&self) -> Option<String> {
        Some(SUITE_FOLDER.into())
    }
    fn can_make_default(&self) -> bool {
        true
    }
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

/// Slidebyte offered by the catalog, nothing installed.
fn catalog_events() -> Vec<Event> {
    let found =
        Event::Latest { app: "deckcraft".into(), latest: LatestRelease::Found(catalog_release("Slidebyte", "0.7.0")), from: Origin::ArtCraftApi };
    let mut ev = vec![found];
    for app in &artcraft_launcher_core::SUITE {
        ev.push(Event::Detected { app: app.id.into(), installed: None });
    }
    ev.push(Event::Installable { app: "deckcraft".into(), installable: true });
    ev.push(Event::CheckFinished { at: NOW - 60, source: Source::Feed, rate_limited_until: None });
    ev
}

fn harness(lang: &'static str, width: f32, events: Vec<Event>) -> Harness<'static, Option<LauncherUi>> {
    let mut backend = Some(SuiteBackend { events });
    egui_kittest::HarnessBuilder::default()
        .with_accessibility_check(true)
        .with_render_cursor(false)
        .with_size(egui::vec2(width, 3200.0))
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
                        language: lang.into(),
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
        )
}

fn snapshot(h: &mut Harness<'_, Option<LauncherUi>>, name: &str) {
    let Some(dir) = std::env::var_os("ARTCRAFT_LAUNCHER_SNAPSHOTS") else { return };
    assert!(!name.is_empty() && !name.contains(['/', '\\']));
    let img = h.render().unwrap();
    img.save(std::path::Path::new(&dir).join(format!("{name}.png"))).unwrap();
}

/// The texts drawn in `h`, each with where it is and the part of the window it may be drawn in.
fn texts(h: &Harness<'_, Option<LauncherUi>>) -> Vec<(String, egui::Rect, egui::Rect)> {
    fn add(shape: &egui::Shape, clip: egui::Rect, out: &mut Vec<(String, egui::Rect, egui::Rect)>) {
        match shape {
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| add(shape, clip, out)),
            egui::Shape::Text(text) => out.push((text.galley.job.text.clone(), text.visual_bounding_rect(), clip)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    h.output().shapes.iter().for_each(|shape| add(&shape.shape, shape.clip_rect, &mut out));
    out
}

#[test]
fn nothing_on_a_card_is_drawn_over_its_buttons_or_cut_off() {
    let mut shown = false;
    for (lang, pause, by) in [("en", "Pause download", "BY FORTIBYTE"), ("it", "Sospendi il download", "DI FORTIBYTE")] {
        for width in [900.0, 1000.0, 1100.0, 1180.0, 1260.0, 1340.0, 1500.0, 1700.0] {
            for (done, reconnecting) in [(0, false), (46_900_000, false), (49_770_000, false), (46_900_000, true)] {
                let mut events = catalog_events();
                let total = 49_773_584;
                let phase = if reconnecting { JobPhase::Reconnecting { done, total } } else { JobPhase::Downloading { done, total } };
                events.push(Event::Progress { app: "deckcraft".into(), phase });
                let mut h = harness(lang, width, events);
                h.run_steps(8);
                snapshot(&mut h, &format!("fortibyte-card-{lang}-{width}-{done}-{reconnecting}"));
                let case = format!("{lang} {width} {done} {reconnecting}");
                let button = h.get_by_role_and_label(Role::Button, pause).rect();
                let row: Vec<_> =
                    texts(&h).into_iter().filter(|(_, at, _)| at.left() < button.left() && button.y_range().contains(at.center().y)).collect();
                let caption = row.iter().max_by(|a, b| a.1.left().total_cmp(&b.1.left()));
                let caption = caption.unwrap_or_else(|| panic!("{case}: no caption"));
                assert!(caption.1.right() <= button.left(), "{case}: {:?} runs under the button at {button:?}", caption);
                for (_, at, clip) in texts(&h).iter().filter(|(text, ..)| text == "…") {
                    let menu = h
                        .get_all_by_role(Role::Button)
                        .map(|b| b.rect())
                        .find(|b| b.width() < 60.0 && b.contains(at.center()))
                        .expect("the menu's button");
                    assert!(menu.right() <= clip.right() - 19.0, "{case}: the menu at {menu:?} is past the margin of {clip:?}");
                }
                let badges: Vec<_> = texts(&h).into_iter().filter(|(text, ..)| text == by).collect();
                assert!([0, artcraft_launcher_core::SUITE.len()].contains(&badges.len()), "{case}: {} badges", badges.len());
                shown |= !badges.is_empty();
                for (_, at, clip) in badges {
                    assert!(at.right() <= clip.right(), "{case}: badge at {at:?} cut at {clip:?}");
                }
            }
        }
    }
    assert!(shown, "no window wide enough for the bylines");
}
