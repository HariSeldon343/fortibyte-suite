//! The Craft App Suite as releases know it: each app's id, name and repository.
//!
//! An app that updates itself takes its own entry (`suite::PHOTOCRAFT`); the launcher takes all
//! of them. Installers use the list to tell a Craft App's package from anyone else's.

use crate::app::App;

pub const PHOTOCRAFT: App = App::new("photocraft", "Fotobyte", "editor di foto a livelli", "storytold/photocraft");
pub const VECTORCRAFT: App = App::new("vectorcraft", "Vettorbyte", "grafica vettoriale", "storytold/vectorcraft");
pub const FILMCRAFT: App = App::new("filmcraft", "Videobyte", "montaggio video", "storytold/filmcraft");
pub const LIGHTCRAFT: App = App::new("lightcraft", "Lucebyte", "sviluppo foto non distruttivo", "storytold/lightcraft");
pub const PDFCRAFT: App = App {
    former_ids: &["printcraft"],
    former_names: &["PrintCraft"],
    ..App::new("pdfcraft", "Pdfbyte", "lettore ed editor PDF", "storytold/pdfcraft")
};
pub const EFFECTCRAFT: App = App::new("effectcraft", "Effettobyte", "grafica animata ed effetti", "storytold/effectcraft");
pub const DESIGNCRAFT: App = App::new("designcraft", "Paginabyte", "impaginazione", "storytold/designcraft");
pub const FIGCRAFT: App = App::new("figcraft", "Prototipobyte", "progettazione di interfacce", "storytold/figcraft");
pub const WORDCRAFT: App = App::new("wordcraft", "Testobyte", "elaboratore di testi", "storytold/wordcraft");
pub const SOUNDCRAFT: App = App::new("soundcraft", "Suonobyte", "registrazione e montaggio audio", "storytold/soundcraft");
pub const DECKCRAFT: App = App::new("deckcraft", "Slidebyte", "presentazioni", "storytold/deckcraft");
pub const CADCRAFT: App = App::new("cadcraft", "Disegnobyte", "disegno tecnico CAD", "storytold/cadcraft");
pub const GRIDCRAFT: App = App::new("gridcraft", "Cellabyte", "foglio di calcolo", "storytold/gridcraft");

/// ArtCraft Launcher, described like a Craft App so it updates itself with the same machinery
/// (asset names `artcraft-launcher-<ver>-…`, bundle id `ai.storyteller.artcraft-launcher`,
/// `ArtCraft Launcher.app`). Not part of [`SUITE`].
pub const LAUNCHER: App = App::new("artcraft-launcher", "Fortibyte Studio", "lanciatore della suite", "storytold/craft-launcher");

/// The Craft App Suite, in getartcraft.com's display order.
pub const SUITE: [App; 13] = [
    PHOTOCRAFT,
    VECTORCRAFT,
    FILMCRAFT,
    LIGHTCRAFT,
    PDFCRAFT,
    EFFECTCRAFT,
    DESIGNCRAFT,
    FIGCRAFT,
    WORDCRAFT,
    SOUNDCRAFT,
    DECKCRAFT,
    CADCRAFT,
    GRIDCRAFT,
];

/// The suite's app with this id.
pub fn by_id(id: &str) -> Option<&'static App> {
    SUITE.iter().find(|a| a.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thirteen_apps_with_unique_ids_in_their_own_repos() {
        let mut ids: Vec<_> = SUITE.iter().map(|a| a.id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), SUITE.len());
        for a in &SUITE {
            assert_eq!(a.repo, format!("storytold/{}", a.id));
            assert_eq!(a.name.to_lowercase(), a.id);
        }
        assert!(by_id(LAUNCHER.id).is_none());
        assert_eq!(by_id("pdfcraft").map(|a| a.former_ids), Some(&["printcraft"][..]));
    }
}
