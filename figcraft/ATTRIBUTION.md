# Attribution

Every asset bundled in this repository (images, icons, fonts, data files) is listed here with its
author, source and licence. `cargo xtask assets` fails if a file under `assets/`, `docs/brand/` or
`docs/images/` is missing from this list.

FigCraft's user-interface icons are drawn in code (`crates/ui-egui/src/icons.rs`): original work,
MIT OR Apache-2.0. No third-party icon sets are used.

## Assets in this repository

| Path | Author | Source | Licence | Notes |
|---|---|---|---|---|
| `assets/app-icon/` (all files: `figcraft.svg`, `figcraft-small.svg`, `figcraft-*.png`, `figcraft.ico`, `hicolor/`) | The project owner (engraving-style drawing, vectorised) | Original work, see [`assets/app-icon/README.md`](assets/app-icon/README.md); derived files rendered by `cargo xtask icon` | MIT OR Apache-2.0, [`assets/app-icon/LICENSE.txt`](assets/app-icon/LICENSE.txt) | FigCraft app icon (chameleon) |
| `docs/images/` (all screenshots and exports: `shot-*.png`, `art-*.png`) | FigCraft contributors | Screenshots of FigCraft showing synthetic demo documents made in FigCraft, and PNG exports of those documents by FigCraft's renderer | MIT OR Apache-2.0 | No third-party artwork |
| `examples/*.figcraft` | FigCraft contributors | Synthetic demo documents built through FigCraft's command API; invented copy, shapes and vectors drawn from scratch, no images or embedded fonts | MIT OR Apache-2.0 | Text uses Inter (OFL, from craft-fonts or the system); no third-party artwork |

## Fonts (build input, not in this repository)

Release builds embed fonts from the optional craft-fonts build input
([storytold/craft-fonts](https://github.com/storytold/craft-fonts), `CRAFT_FONTS_DIR`). Its own
`ATTRIBUTION.md` and licence files are authoritative; the packages ship each font's licence.

| Family | Licence | Upstream |
|---|---|---|
| Inter | SIL Open Font License 1.1 | https://github.com/rsms/inter |
| Archivo | SIL Open Font License 1.1 | [Google Fonts / Archivo](https://github.com/google/fonts/tree/6c70c829f09ea345d3590406693220ea35c6553f/ofl/archivo) |
| Roboto, Montserrat, Lato, Open Sans, Poppins, Nunito Sans, Merriweather, Playfair Display, Carlito, Caladea | SIL Open Font License 1.1 | Google Fonts / upstream repositories (see craft-fonts) |
| Liberation Sans, Serif, Mono | SIL Open Font License 1.1 | https://github.com/liberationfonts |
| BIZ UDPGothic, BIZ UDMincho, Shippori Mincho, Noto Sans Arabic, Noto Sans Georgian | SIL Open Font License 1.1 | Google Fonts (see craft-fonts) |

The central catalog also contains Adobe-authored Source Sans 3 and Source Serif 4.
FigCraft filters both families from every build in accordance with its asset policy.

egui's default fonts (compiled into the `egui`/`epaint` crates) keep their own licences (OFL / Apache-2.0 / Ubuntu Font Licence); see those crates.

## egui dependency font icons

| Asset | Author | Source | Licence | Use |
|---|---|---|---|---|
| `epaint_default_fonts::EGUI_ICONS`, `epaint_default_fonts::EMOJI_ICON` (dependency font inputs) | John Slegers | [egui 6d518fc7](https://github.com/storytold/egui/tree/6d518fc799681571963842f95b55a6b68431b15a/crates/epaint_default_fonts/fonts), [emoji-icon-font](https://github.com/jslegers/emoji-icon-font) | MIT (Copyright (c) 2014 John Slegers; full upstream text in `NOTICE`) | egui-icons.ttf is the five-glyph subset, included by default_fonts independently of monochrome_emoji_fonts; emoji-icon-font.ttf is the full monochrome fallback. Dependency assets unmodified here; no font file copied into this repository. |

## Arabic interface catalog

| Path | Contributor | Source | Licence | Review |
|---|---|---|---|---|
| `crates/ui-egui/locales/ar.toml` | @hussain-hz with OpenAI Codex (AI-assisted) | Original Arabic wording from FigCraft's English catalog and engine command labels; no proprietary localisation consulted | MIT OR Apache-2.0 | Draft; native-speaker review and maintainer approval pending |

## Fortibyte fork

The entries below list the files added, replaced or modified in Prototipobyte as part of the Fortibyte
fork. Each entry describes the version of the file supplied with Prototipobyte. Where a path also appears
in the entries above, those entries still apply to any upstream material that remains in the file.

| File | Author | Source | Licence |
|---|---|---|---|
| `assets/app-icon/LICENSE.txt` | Fortibyte fork | licence and description text | see the file |
| `assets/app-icon/README.md` | Fortibyte fork | licence and description text | see the file |
| `assets/app-icon/figcraft-1024.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/figcraft-128.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/figcraft-16.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/figcraft-256.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/figcraft-32.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/figcraft-48.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/figcraft-512.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/figcraft-64.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/figcraft-nightly-1024.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/figcraft-nightly-128.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/figcraft-nightly-16.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/figcraft-nightly-256.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/figcraft-nightly-32.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/figcraft-nightly-48.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/figcraft-nightly-512.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/figcraft-nightly-64.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/figcraft-nightly.icns` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/figcraft-nightly.ico` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/figcraft-nightly.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/figcraft-small.svg` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/figcraft.ico` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/figcraft.svg` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/128x128/apps/ai.storyteller.figcraft.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/128x128/apps/it.fortibyte.prototipobyte.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/16x16/apps/ai.storyteller.figcraft.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/16x16/apps/it.fortibyte.prototipobyte.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/256x256/apps/ai.storyteller.figcraft.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/256x256/apps/it.fortibyte.prototipobyte.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/32x32/apps/ai.storyteller.figcraft.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/32x32/apps/it.fortibyte.prototipobyte.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/48x48/apps/ai.storyteller.figcraft.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/48x48/apps/it.fortibyte.prototipobyte.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/512x512/apps/ai.storyteller.figcraft.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/512x512/apps/it.fortibyte.prototipobyte.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/64x64/apps/ai.storyteller.figcraft.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/64x64/apps/it.fortibyte.prototipobyte.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/scalable/apps/ai.storyteller.figcraft.svg` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/scalable/apps/it.fortibyte.prototipobyte.svg` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/nightly-provenance.json` | Fortibyte fork | licence and description text | see the file |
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
