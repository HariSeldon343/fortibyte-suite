# Asset attribution

Every non-code asset in this repository (images, icons, fonts, example drawings, presets) is listed
here with its author, source and licence. `cargo xtask assets` (part of `cargo xtask ci`) fails if
an asset file is missing from this table.

**Policy (mandatory):** CADCraft contains **no Autodesk, Adobe or Avid iconography, images,
artwork, fonts, hatch patterns, linetypes, templates or presets.** Every asset is original work by
CADCraft contributors or third-party material under an open licence (OSI open source, public domain
/ CC0, or Creative Commons that allows redistribution). Screenshots of Autodesk software are never
committed. Font files are not added here: shared fonts live in
[storytold/craft-fonts](https://github.com/storytold/craft-fonts), an optional build input. The one exception is the Fortibyte Marks (the logos `assets/brand/fortibyte-*.svg` and the app icons in `assets/app-icon/`): not open source, under `assets/brand/LICENSE-brand.txt`; the files are listed in the section "Fortibyte fork" below.

Generated-in-code assets are original and have no file to list:
- the UI icon set (`crates/ui-egui/src/icons.rs`);
- the "CADCraft Stroke" single-stroke drafting font (`crates/fonts/src/stroke.rs`);
- the standard linetype and hatch-pattern libraries (`crates/doc/src/library.rs`; industry-common
  names, our own dash/spacing values);
- the colour index palette, generated from its structure (`crates/color/src/lib.rs`);
- the sample drawings (`crates/engine/src/sample.rs`).

| Asset | Author | Source | Licence | Notes |
|---|---|---|---|---|
| `examples/apartment.dxf` | CADCraft contributors | sample drawing made with cadcraft-cli commands | MIT OR Apache-2.0 | Original |
| `docs/images/ui-apartment.png` | CADCraft contributors | screenshot of CADCraft itself (examples/apartment.dxf) | MIT OR Apache-2.0 | Original; no Autodesk UI |
| `docs/images/ui-layout.png` | CADCraft contributors | screenshot of CADCraft itself (a layout of examples/apartment.dxf) | MIT OR Apache-2.0 | Original; no Autodesk UI |
| `docs/images/ui-bracket.png` | CADCraft contributors | screenshot of CADCraft itself (sample drawing generated in code) | MIT OR Apache-2.0 | Original; no Autodesk UI |

## Interface translations

| Asset | Author | Source | Licence | Notes |
|---|---|---|---|---|
| `crates/ui-egui/src/i18n/uk.tsv` | @dmatviichuk | Original Ukrainian translations of CADCraft English strings | MIT OR Apache-2.0 (`LICENSE-MIT`, `LICENSE-APACHE`) | No proprietary localization resources copied |
| `crates/ui-egui/src/i18n/de.tsv` | the CADCraft contributors | Original German translations of CADCraft English strings | MIT OR Apache-2.0 (`LICENSE-MIT`, `LICENSE-APACHE`) | No proprietary localization resources copied |
| `crates/ui-egui/src/i18n/es.tsv` | @PedroGuille | Original Spanish translations of CADCraft English strings | MIT OR Apache-2.0 (`LICENSE-MIT`, `LICENSE-APACHE`) | No proprietary localization resources copied |
| `crates/ui-egui/src/i18n/pt_br.tsv` | @WladmirJunior | Original Brazilian Portuguese translations of CADCraft English strings | MIT OR Apache-2.0 (`LICENSE-MIT`, `LICENSE-APACHE`) | No proprietary localization resources copied |
| `crates/ui-egui/src/i18n/cs.tsv` | @Losminek (AI-assisted) | Original Czech translations of CADCraft English strings | MIT OR Apache-2.0 (`LICENSE-MIT`, `LICENSE-APACHE`) | No proprietary localization resources copied |
| `crates/ui-egui/src/i18n/ru.tsv` | @pechnikov2026-star | Original Russian translations of CADCraft English strings | MIT OR Apache-2.0 (`LICENSE-MIT`, `LICENSE-APACHE`) | No proprietary localization resources copied |
| `crates/ui-egui/src/i18n/fr.tsv` | @pechnikov2026-star | Original French translations of CADCraft English strings | MIT OR Apache-2.0 (`LICENSE-MIT`, `LICENSE-APACHE`) | No proprietary localization resources copied |
| `crates/ui-egui/src/i18n/zh.tsv` | @mayloglog | Original Simplified Chinese translations of CADCraft English strings | MIT OR Apache-2.0 (`LICENSE-MIT`, `LICENSE-APACHE`) | No proprietary localization resources copied |
| `crates/ui-egui/src/i18n/sv.tsv` | Erik Holmbom (@holmbom) with Claude Code (AI-assisted) | Original Swedish translations of CADCraft English strings | MIT OR Apache-2.0 (`LICENSE-MIT`, `LICENSE-APACHE`) | No proprietary localization resources copied; terminology and the running app reviewed by a native speaker |
| `crates/ui-egui/src/i18n/it.tsv` | Emanuele Bottelli (AI-assisted) | Original Italian translations of CADCraft English strings | MIT OR Apache-2.0 (`LICENSE-MIT`, `LICENSE-APACHE`) | No proprietary localization resources copied |
| `crates/ui-egui/src/i18n/ko.tsv` | @huk082 (AI-assisted) | Original Korean translations of CADCraft English strings | MIT OR Apache-2.0 (`LICENSE-MIT`, `LICENSE-APACHE`) | No proprietary localization resources copied; no font assets added |
| `crates/ui-egui/src/i18n/ar.tsv` | @hasan-sdaif | Original Arabic translations of CADCraft English strings | MIT OR Apache-2.0 (`LICENSE-MIT`, `LICENSE-APACHE`) | No proprietary localization resources copied |

## Fortibyte fork

The entries below list the files added, replaced or modified in Disegnobyte as part of the Fortibyte
fork. Each entry describes the version of the file supplied with Disegnobyte. Where a path also appears
in the entries above, those entries still apply to any upstream material that remains in the file.

| File | Author | Source | Licence |
|---|---|---|---|
| `assets/app-icon/LEGGIMI.txt` | Fortibyte fork | licence and description text | see the file |
| `assets/app-icon/cadcraft-1024.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/cadcraft-256.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/cadcraft-64.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/cadcraft-macos-512.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/cadcraft.icns` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/cadcraft.ico` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/128x128/apps/ai.storyteller.cadcraft.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/128x128/apps/it.fortibyte.disegnobyte.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/16x16/apps/ai.storyteller.cadcraft.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/16x16/apps/it.fortibyte.disegnobyte.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/24x24/apps/ai.storyteller.cadcraft.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/24x24/apps/it.fortibyte.disegnobyte.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/256x256/apps/ai.storyteller.cadcraft.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/256x256/apps/it.fortibyte.disegnobyte.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/32x32/apps/ai.storyteller.cadcraft.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/32x32/apps/it.fortibyte.disegnobyte.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/48x48/apps/ai.storyteller.cadcraft.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/48x48/apps/it.fortibyte.disegnobyte.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/512x512/apps/ai.storyteller.cadcraft.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/512x512/apps/it.fortibyte.disegnobyte.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/64x64/apps/ai.storyteller.cadcraft.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/64x64/apps/it.fortibyte.disegnobyte.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/brand/LICENSE-brand.txt` | Fortibyte fork | licence and description text | see the file |
| `assets/brand/fortibyte-logo.svg` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/brand/fortibyte-wordmark-white.svg` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/brand/fortibyte-wordmark.svg` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/brand/neutral/logo-white.png` | Fortibyte fork | generated plain grey placeholder, not a mark | MIT OR Apache-2.0 |
| `assets/brand/neutral/logo-white.svg` | Fortibyte fork | generated plain grey placeholder, not a mark | MIT OR Apache-2.0 |
| `assets/brand/neutral/logo.png` | Fortibyte fork | generated plain grey placeholder, not a mark | MIT OR Apache-2.0 |
| `assets/brand/neutral/logo.svg` | Fortibyte fork | generated plain grey placeholder, not a mark | MIT OR Apache-2.0 |
| `assets/brand/neutral/mark-black.png` | Fortibyte fork | generated plain grey placeholder, not a mark | MIT OR Apache-2.0 |
| `assets/brand/neutral/mark-black.svg` | Fortibyte fork | generated plain grey placeholder, not a mark | MIT OR Apache-2.0 |
| `assets/brand/neutral/mark.png` | Fortibyte fork | generated plain grey placeholder, not a mark | MIT OR Apache-2.0 |
| `assets/brand/neutral/mark.svg` | Fortibyte fork | generated plain grey placeholder, not a mark | MIT OR Apache-2.0 |
| `packaging/macos/dmg/background.svg` | Fortibyte fork | generated plain grey placeholder, not a mark | MIT OR Apache-2.0 |
| `packaging/macos/dmg/background.tiff` | Fortibyte fork | generated plain grey placeholder, not a mark | MIT OR Apache-2.0 |
