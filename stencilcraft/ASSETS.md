# Assets

Every image, icon, font, cursor or other creative asset bundled into this repository must
have a row here: path, author, source URL, licence, notes. Origins allowed: original work
by a contributor (licensing it MIT OR Apache-2.0), OSI open source, public domain / CC0,
or Creative Commons with redistribution allowed. `cargo xtask ci` fails on an
unattributed asset.

Prefer art generated in code for defaults (cursors, panel icons,
sample documents' content); if the provenance of an asset is unclear, don't add it.

| Path | Author | Source | Licence | Notes |
| --- | --- | --- | --- | --- |
| `assets/app-icon/stencilcraft-1024.png`, `stencilcraft-macos-512.png`, `stencilcraft.ico`, `stencilcraft.icns`, `hicolor/**/ai.storyteller.stencilcraft.{png,svg}` | StencilCraft contributors (project owner) | rendered from `assets/app-icon/stencilcraft.svg` by `packaging/icons.sh` | MIT OR Apache-2.0 | Platform icon renders; regenerable |
| `assets/app-icon/stencilcraft-nightly.{svg,png,ico,icns}`, `assets/app-icon/stencilcraft-nightly-1024.png`, `assets/app-icon/nightly-provenance.json` | StencilCraft contributors (project owner) | code-generated deep-background derivative of `assets/app-icon/stencilcraft.svg` (method and hashes in `assets/app-icon/nightly-provenance.json`) | MIT OR Apache-2.0 | Nightly build window, tar, Windows EXE, and macOS bundle icons plus provenance record |
| `docs/images/starter-preview.png` | StencilCraft contributors (project owner) | rendered by `stencilcraft-svg` export of `examples/starter.stencilcraft` | MIT OR Apache-2.0 | Developer fixture preview; regenerable (`cargo run -p stencilcraft-cli -- run … --export` + `rsvg-convert`) |
| `docs/images/stencil-frame-preview.png` | StencilCraft contributors (project owner) | rendered by `stencilcraft-svg` export of `examples/stencil-frame.stencilcraft` | MIT OR Apache-2.0 | Developer fixture preview; regenerable same way |
| `docs/images/poster-tile-preview.png` | StencilCraft contributors (project owner) | rendered by `stencilcraft-tiling` + `stencilcraft-svg` export of `examples/poster.stencilcraft` tile 0 | MIT OR Apache-2.0 | Developer fixture preview; regenerable same way |
| `docs/images/poster-tile-01-preview.png` | StencilCraft contributors (project owner) | rendered by `stencilcraft-tiling` + `stencilcraft-svg` export of `examples/poster.stencilcraft` tile 1 | MIT OR Apache-2.0 | Developer fixture preview (spare tile render); regenerable same way |
| `docs/images/stencilcraft-botanical-stencil-dark.png`, `docs/images/stencilcraft-botanical-stencil-light.png` | StencilCraft contributors | genuine desktop UI screenshots of an original botanical design, captured from StencilCraft on Linux | MIT OR Apache-2.0 | README hero, light and dark modes |
| `docs/images/stencilcraft-editor-rosette-dark.png`, `docs/images/stencilcraft-editor-rosette-light.png`, `docs/images/stencilcraft-editor-herbs-label-dark.png`, `docs/images/stencilcraft-editor-herbs-label-light.png` | StencilCraft contributors | genuine desktop screenshots of the editor-created projects below, captured after saving and reopening in StencilCraft on Linux | MIT OR Apache-2.0 | README artwork showcase |
| `examples/editor-rosette.stencilcraft`, `examples/editor-herbs-label.stencilcraft` | Taglibyte contributors | original artwork built from blank documents using Taglibyte’s live editor commands; label lettering created by its text tool with DejaVu fonts | MIT OR Apache-2.0 | Editable showcase project files |

## Fortibyte fork

The entries below list the files added, replaced or modified in Taglibyte as part of the Fortibyte
fork. Each entry describes the version of the file supplied with Taglibyte. Where a path also appears
in the entries above, those entries still apply to any upstream material that remains in the file.

| File | Author | Source | Licence |
|---|---|---|---|
| `assets/app-icon/README.md` | Fortibyte fork | licence and description text | see the file |
| `assets/app-icon/hicolor/128x128/apps/ai.storyteller.stencilcraft.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/128x128/apps/it.fortibyte.taglibyte.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/16x16/apps/ai.storyteller.stencilcraft.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/16x16/apps/it.fortibyte.taglibyte.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/24x24/apps/ai.storyteller.stencilcraft.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/24x24/apps/it.fortibyte.taglibyte.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/256x256/apps/ai.storyteller.stencilcraft.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/256x256/apps/it.fortibyte.taglibyte.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/32x32/apps/ai.storyteller.stencilcraft.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/32x32/apps/it.fortibyte.taglibyte.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/48x48/apps/ai.storyteller.stencilcraft.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/48x48/apps/it.fortibyte.taglibyte.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/512x512/apps/ai.storyteller.stencilcraft.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/512x512/apps/it.fortibyte.taglibyte.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/64x64/apps/ai.storyteller.stencilcraft.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/64x64/apps/it.fortibyte.taglibyte.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/scalable/apps/ai.storyteller.stencilcraft.svg` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/scalable/apps/it.fortibyte.taglibyte.svg` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/nightly-provenance.json` | Fortibyte fork | licence and description text | see the file |
| `assets/app-icon/stencilcraft-1024.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/stencilcraft-macos-512.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/stencilcraft-nightly-1024.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/stencilcraft-nightly.icns` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/stencilcraft-nightly.ico` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/stencilcraft-nightly.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/stencilcraft-nightly.svg` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/stencilcraft.icns` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/stencilcraft.ico` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/stencilcraft.svg` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/brand/LICENSE-brand.txt` | Fortibyte fork | licence and description text | see the file |
| `assets/brand/fortibyte-logo.svg` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/brand/fortibyte-wordmark-white.svg` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/brand/fortibyte-wordmark.svg` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/brand/neutral/logo-white.svg` | Fortibyte fork | generated plain grey placeholder, not a mark | MIT OR Apache-2.0 |
| `assets/brand/neutral/logo.svg` | Fortibyte fork | generated plain grey placeholder, not a mark | MIT OR Apache-2.0 |
| `packaging/macos/dmg/background.svg` | Fortibyte fork | generated plain grey placeholder, not a mark | MIT OR Apache-2.0 |
| `packaging/macos/dmg/background.tiff` | Fortibyte fork | generated plain grey placeholder, not a mark | MIT OR Apache-2.0 |
