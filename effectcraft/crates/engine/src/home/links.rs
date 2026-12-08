//! Community and project links (shown in Help ▸, the About dialog, the start screen and the
//! header's Discord button).

pub const APP_NAME: &str = "Effettobyte";
pub const APP_SLUG: &str = "effectcraft";
#[cfg(test)]
pub const DISCORD: &str = "https://discord.gg/artcraft";
#[cfg(test)]
pub const WEBSITE: &str = "https://getartcraft.com";
#[cfg(test)]
pub const APP_PAGE: &str = "https://getartcraft.com/apps/effectcraft";
#[cfg(test)]
pub const GITHUB: &str = "https://github.com/storytold/effectcraft";
// Fortibyte fork: problems are reported to the fork.
pub const ISSUES: &str = "https://github.com/HariSeldon343/fortibyte-suite/issues";

/// Sibling apps of the ArtCraft family: (name, what it is, GitHub repo, app page).
pub const SIBLINGS: &[(&str, &str)] = &[
    ("Fotobyte", "photocraft"),
    ("Vettorbyte", "vectorcraft"),
    ("Videobyte", "filmcraft"),
    ("Lucebyte", "lightcraft"),
    ("Pdfbyte", "pdfcraft"),
    ("Paginabyte", "designcraft"),
];

#[cfg(test)]
pub fn github_of(slug: &str) -> String {
    format!("https://github.com/storytold/{slug}")
}
#[cfg(test)]
pub fn page_of(slug: &str) -> String {
    format!("https://getartcraft.com/apps/{slug}")
}
