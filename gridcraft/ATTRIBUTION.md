# Asset attribution

Every non-code asset in this repository (images, icons, fonts, example files, presets) is listed here with its author, source and licence. `cargo xtask assets` (part of `cargo xtask ci`) fails if an asset file is missing from this table.

**Policy (mandatory):** GridCraft contains **no Microsoft, Adobe, Avid or Autodesk iconography, images, artwork, fonts, templates, themes, table styles or sample files**. Every asset is original work by GridCraft contributors or third-party material under an open licence (OSI open source, public domain / CC0, or Creative Commons that allows redistribution). Screenshots of Microsoft software are never committed. Font files are not added here: shared fonts live in [storytold/craft-fonts](https://github.com/storytold/craft-fonts), an optional build input (`CRAFT_FONTS_DIR`). The one exception is the Fortibyte Marks (the logos `assets/brand/fortibyte-*.svg` and the app icons in `assets/app-icon/`): not open source, under `assets/brand/LICENSE-brand.txt`; the files are listed in the section "Fortibyte fork" below.

Generated-in-code art is original and has no file to list: the UI icon set (`crates/ui-egui/src/icons.rs`), themes (`crates/engine/src/cmd/view.rs`), cell styles (`crates/engine/src/cmd/format.rs`), table styles (`crates/engine/src/tables.rs`), chart palettes and the sample workbooks (`crates/engine/src/sample.rs`).

| Asset | Author | Source | Licence | Notes |
|---|---|---|---|---|
| `docs/images/hero-sales.png` | GridCraft contributors | screenshot of GridCraft rendered offscreen (`crates/ui-egui/examples/snapshot.rs`) showing an original sample workbook | MIT OR Apache-2.0 | README screenshot; no third-party content |
| `docs/images/budget.png` | GridCraft contributors | screenshot of GridCraft rendered offscreen (`crates/ui-egui/examples/snapshot.rs`) showing an original sample workbook | MIT OR Apache-2.0 | README screenshot; no third-party content |
| `docs/images/grades-formulas.png` | GridCraft contributors | screenshot of GridCraft rendered offscreen (`crates/ui-egui/examples/snapshot.rs`) showing an original sample workbook | MIT OR Apache-2.0 | README screenshot; no third-party content |
| `docs/images/dark-insert.png` | GridCraft contributors | screenshot of GridCraft rendered offscreen (`crates/ui-egui/examples/snapshot.rs`) showing an original sample workbook | MIT OR Apache-2.0 | README screenshot; no third-party content |
| `docs/images/pivot.png` | GridCraft contributors | screenshot of GridCraft rendered offscreen (`crates/ui-egui/examples/snapshot.rs`) showing an original sample workbook | MIT OR Apache-2.0 | README screenshot; no third-party content |
| `docs/images/format-chart.png` | GridCraft contributors | screenshot of GridCraft rendered offscreen (`crates/ui-egui/examples/snapshot.rs`) showing an original sample workbook | MIT OR Apache-2.0 | README screenshot; no third-party content |
| `docs/images/page-break.png` | GridCraft contributors | screenshot of GridCraft rendered offscreen (`crates/ui-egui/examples/snapshot.rs`) showing an original sample workbook | MIT OR Apache-2.0 | README screenshot; no third-party content |

## Fortibyte fork

The entries below list the files added, replaced or modified in Cellabyte as part of the Fortibyte
fork. Each entry describes the version of the file supplied with Cellabyte. Where a path also appears
in the entries above, those entries still apply to any upstream material that remains in the file.

| File | Author | Source | Licence |
|---|---|---|---|
| `assets/app-icon/LEGGIMI.txt` | Fortibyte fork | licence and description text | see the file |
| `assets/app-icon/LICENSE.txt` | Fortibyte fork | licence and description text | see the file |
| `assets/app-icon/README.md` | Fortibyte fork | licence and description text | see the file |
| `assets/app-icon/gridcraft-1024.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/gridcraft-macos-512.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/gridcraft.icns` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/gridcraft.ico` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/gridcraft.svg` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/128x128/apps/ai.storyteller.gridcraft.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/128x128/apps/it.fortibyte.cellabyte.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/16x16/apps/ai.storyteller.gridcraft.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/16x16/apps/it.fortibyte.cellabyte.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/24x24/apps/ai.storyteller.gridcraft.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/24x24/apps/it.fortibyte.cellabyte.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/256x256/apps/ai.storyteller.gridcraft.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/256x256/apps/it.fortibyte.cellabyte.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/32x32/apps/ai.storyteller.gridcraft.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/32x32/apps/it.fortibyte.cellabyte.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/48x48/apps/ai.storyteller.gridcraft.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/48x48/apps/it.fortibyte.cellabyte.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/512x512/apps/ai.storyteller.gridcraft.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/512x512/apps/it.fortibyte.cellabyte.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/64x64/apps/ai.storyteller.gridcraft.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/64x64/apps/it.fortibyte.cellabyte.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/scalable/apps/ai.storyteller.gridcraft.svg` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/scalable/apps/it.fortibyte.cellabyte.svg` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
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
