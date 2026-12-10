//! Fortibyte: the file types each app can be the system's default for, as the original app's own
//! installers and desktop entries declare them. An app that isn't here opens no files by itself,
//! or declares none, and Fortibyte Studio doesn't offer to make it the default.

/// One type: the extension without its dot, and its MIME type.
pub type FileType = (&'static str, &'static str);

/// The types of the app `id`, the best known first (the question shows the first few).
pub fn of(id: &str) -> &'static [FileType] {
    match id {
        "pdfcraft" => &[("pdf", "application/pdf")],
        "wordcraft" => &[
            ("docx", "application/vnd.openxmlformats-officedocument.wordprocessingml.document"),
            ("doc", "application/msword"),
            ("odt", "application/vnd.oasis.opendocument.text"),
            ("rtf", "application/rtf"),
            ("docm", "application/vnd.ms-word.document.macroEnabled.12"),
            ("dotx", "application/vnd.openxmlformats-officedocument.wordprocessingml.template"),
            ("dotm", "application/vnd.ms-word.template.macroEnabled.12"),
            ("dot", "application/msword-template"),
        ],
        "gridcraft" => &[
            ("xlsx", "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"),
            ("csv", "text/csv"),
            ("xlsm", "application/vnd.ms-excel.sheet.macroEnabled.12"),
            ("tsv", "text/tab-separated-values"),
        ],
        "deckcraft" => &[
            ("pptx", "application/vnd.openxmlformats-officedocument.presentationml.presentation"),
            ("ppsx", "application/vnd.openxmlformats-officedocument.presentationml.slideshow"),
            ("potx", "application/vnd.openxmlformats-officedocument.presentationml.template"),
            ("deckcraft", "application/x-deckcraft"),
        ],
        "photocraft" => &[
            ("psd", "image/vnd.adobe.photoshop"),
            ("jpg", "image/jpeg"),
            ("jpeg", "image/jpeg"),
            ("png", "image/png"),
            ("webp", "image/webp"),
            ("tif", "image/tiff"),
            ("tiff", "image/tiff"),
            ("bmp", "image/bmp"),
            ("gif", "image/gif"),
            ("avif", "image/avif"),
            ("psb", "image/vnd.adobe.photoshop"),
            ("kra", "application/x-krita"),
            ("ora", "image/openraster"),
            ("pcraft", "application/x-photocraft"),
        ],
        "soundcraft" => &[
            ("wav", "audio/x-wav"),
            ("mp3", "audio/mpeg"),
            ("flac", "audio/flac"),
            ("aiff", "audio/x-aiff"),
            ("aif", "audio/x-aiff"),
            ("mid", "audio/midi"),
            ("midi", "audio/midi"),
            ("scraft", "application/x-soundcraft-session"),
        ],
        "cadcraft" => &[("dwg", "image/vnd.dwg"), ("dxf", "image/vnd.dxf")],
        "vectorcraft" => &[("svg", "image/svg+xml"), ("ai", "application/illustrator"), ("svgz", "image/svg+xml-compressed")],
        "lightcraft" => &[
            ("dng", "image/x-adobe-dng"),
            ("cr2", "image/x-canon-cr2"),
            ("cr3", "image/x-canon-cr3"),
            ("nef", "image/x-nikon-nef"),
            ("arw", "image/x-sony-arw"),
            ("raf", "image/x-fuji-raf"),
            ("orf", "image/x-olympus-orf"),
            ("rw2", "image/x-panasonic-rw2"),
            ("pef", "image/x-pentax-pef"),
            ("heic", "image/heic"),
            ("heif", "image/heif"),
        ],
        "filmcraft" => &[
            ("mp4", "video/mp4"),
            ("mov", "video/quicktime"),
            ("mkv", "video/x-matroska"),
            ("avi", "video/vnd.avi"),
            ("webm", "video/webm"),
            ("m4v", "video/x-m4v"),
            ("mxf", "application/mxf"),
        ],
        "designcraft" => &[("idml", "application/vnd.adobe.indesign-idml-package"), ("designcraft", "application/x-designcraft")],
        "figcraft" => &[
            ("fig", "application/x-fig-design"),
            ("sketch", "application/x-sketch"),
            ("jam", "application/x-jam-board"),
            ("figcraft", "application/x-figcraft"),
        ],
        "anicraft" => &[("fla", "application/x-fla"), ("xfl", "application/x-xfl"), ("anicraft", "application/x-anicraft")],
        "materialcraft" => &[("mcraft", "application/x-materialcraft")],
        "texturecraft" => &[("tcraft", "application/x-texturecraft")],
        _ => &[],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_type_is_plain_and_belongs_to_an_app_of_the_suite() {
        let mut apps = 0;
        for app in crate::catalog::SUITE {
            let types = of(app.id);
            apps += usize::from(!types.is_empty());
            let mut seen = std::collections::BTreeSet::new();
            for (ext, mime) in types {
                assert!(!ext.is_empty() && ext.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit()), "{}: {ext}", app.id);
                assert!(mime.contains('/') && !mime.contains(';'), "{}: {mime}", app.id);
                assert!(seen.insert(ext), "{}: {ext} twice", app.id);
            }
        }
        assert_eq!(apps, 15, "the apps with file types");
        assert!(of("craft-anything").is_empty());
    }
}
