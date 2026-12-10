# Pdfbyte

Pdfbyte is the PDF reader and editor of the [Fortibyte suite](../README.md). It is a rebranded fork of [PdfCraft](https://github.com/storytold/pdfcraft) by the ArtCraft Team. Pdfbyte 0.22.3 installs newer versions from their notice through Fortibyte Studio and retains the OCR fixes introduced in Pdfbyte 0.22.1. Every Pdfbyte version from 0.22.0 to 0.22.3 is based on PdfCraft 0.22.0.

The code is free software under the MIT license or the Apache License 2.0, at your option. See [LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE) and [NOTICE](NOTICE). The Fortibyte name, logo and icons are trademarks and are not covered by those licenses: see [assets/brand/LICENSE-brand.txt](assets/brand/LICENSE-brand.txt). Third-party files are listed in [ATTRIBUTION.md](ATTRIBUTION.md).

## What the fork changes

- Name, icons and brand: Pdfbyte and Fortibyte instead of PdfCraft and ArtCraft. The About dialog and `NOTICE` credit the original app.
- Pdfbyte checks for new versions at startup, at most once every 24 hours, and shows a notice when one is available. "Download" asks Fortibyte Studio to download the new version. Fortibyte Studio waits until Pdfbyte is closed, installs the update and opens the app again. If the app is not in a folder next to Fortibyte Studio, "Download" opens the GitHub release page.
- Use "Help" > "Check for updates…" to check immediately. The command reports the result even if the app is up to date or the check fails. Turn off "Check for updates when Pdfbyte starts" in the preferences.
- The "Check for updates" setting of Fortibyte Studio, `FORTIBYTE_NO_UPDATE_CHECK` and `{"enabled": false}` in `Fortibyte/update-check.json` in the user configuration folder turn off all checks of Pdfbyte.
- Links to storytold's website and community are removed.
- Internal crate, module and identifier names stay as upstream.
- The tests were aligned to the new names with the same renaming as the code.
- The Discord link is removed.
- The ArtCraft logos in `assets/brand/neutral/` are replaced by plain grey placeholders, which are not marks.
- In `ATTRIBUTION.toml`, icons and logos carry the licence `LicenseRef-Fortibyte-Trademark`.
- OCR processes scans stored at one point per pixel without resolution metadata when cleanup or deskew is enabled. From PR storytold/pdfcraft#7682, still unmerged.
- The app, batch OCR and command line report unreadable pages by number and reason. Pdfbyte 0.22.0 counted unreadable pages as pages that already contained text. The job fails if no page can be read. From PR storytold/pdfcraft#9270, still unmerged, with the interface changes ported by hand.
- The open document's OCR progress notice has a "Cancel" button. OCR stops after the current page and keeps the text already recognized.
- With the Edit tool active, a manual OCR request stops automatic OCR of the visible scanned page and starts the requested job.
- When Tesseract is selected as the OCR engine, the dialog lets users choose from the languages installed with it. From PR storytold/pdfcraft#7510, still unmerged, with the interface changes ported by hand.
- An OCR job that cannot start ends and reports why. See issue storytold/pdfcraft#1819.
- Batch OCR asks for the output folder again after an output filename conflict. From PR storytold/pdfcraft#8784, still unmerged.

Features and file formats are the work of the PdfCraft contributors. The original README, unchanged, is in [README.upstream.md](README.upstream.md). The other documents in this folder come from the original project: in places they still describe its release process, links and services, which the fork does not use.

## Text recognition

Tesseract is not included in the suite and requires a separate installation. Pdfbyte finds it on `PATH` or at the path set in the `PDFCRAFT_TESSERACT` environment variable. For Italian, install Tesseract with the Italian language data, then select Tesseract as the engine and Italian in the OCR dialog. The built-in OCR engine reads English only and cannot recognize accented letters. Sideways or upside-down scans produce garbled text with the default settings.

## Build

Fortibyte builds and tests the suite on Windows with Rust 1.100.0. From this folder:

```
cargo build --release -p pdfcraft
```

The program is `target/release/pdfcraft.exe`. The dependencies of Pdfbyte on craft-libs point to rebranded copies in the sibling folders `../craft-libs@010702ee/`, `../craft-libs@1546550b/`, `../craft-libs@23acc704/`, `../craft-libs@8503f24c/`, `../craft-libs@9eb02be8/`, `../craft-libs@a7c6c9d6/`, `../craft-libs@b8eaa8e2/`, `../craft-libs@bc4aae37/`, `../craft-libs@e2dc681a/`, `../craft-libs@e7873217/`, `../craft-libs@fbb2d4b2/`, `../craft-libs@fbb3f47f/`, `../craft-libs@fd5e2fef/`. To build Pdfbyte, Cargo fetches `storytold/egui`, `storytold/winit` and `storytold/winprint.rs` from GitHub.

Tests: `cargo test --workspace`. Tests of features the fork turns off fail by design.

## Issues

Problems with the Fortibyte build: [https://github.com/HariSeldon343/fortibyte-suite/issues](https://github.com/HariSeldon343/fortibyte-suite/issues). A problem that also happens in PdfCraft belongs upstream, in [storytold/pdfcraft](https://github.com/storytold/pdfcraft).
