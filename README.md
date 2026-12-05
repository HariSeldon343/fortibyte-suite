# Fortibyte suite

Free, open-source desktop apps for Windows: the launcher Fortibyte Studio and seven apps. Each one is a rebranded fork of an open-source app by [storytold](https://github.com/storytold), the ArtCraft Team, released under the MIT license or the Apache License 2.0. Fortibyte is not affiliated with storytold or the ArtCraft Team.

| App | What it does | Version | Based on | Folder |
|---|---|---|---|---|
| Fortibyte Studio | lists the apps and opens them | 0.20.4 | [ArtCraft Launcher](https://github.com/storytold/craft-launcher) | [craft-launcher](craft-launcher) |
| Fotobyte | layered photo editor | 0.23.1 | [PhotoCraft](https://github.com/storytold/photocraft) | [fotobyte-workspace/fotobyte](fotobyte-workspace/fotobyte) |
| Pdfbyte | PDF reader and editor | 0.22.0 | [PdfCraft](https://github.com/storytold/pdfcraft) | [pdfcraft](pdfcraft) |
| Testobyte | word processor | 0.7.0 | [WordCraft](https://github.com/storytold/wordcraft) | [wordcraft](wordcraft) |
| Cellabyte | spreadsheet | 0.7.0 | [GridCraft](https://github.com/storytold/gridcraft) | [gridcraft](gridcraft) |
| Slidebyte | presentations | 0.7.0 | [DeckCraft](https://github.com/storytold/deckcraft) | [deckcraft](deckcraft) |
| Suonobyte | audio recording and editing | 0.7.0 | [SoundCraft](https://github.com/storytold/soundcraft) | [soundcraft](soundcraft) |
| Disegnobyte | CAD technical drawing | 0.7.0 | [CADCraft](https://github.com/storytold/cadcraft) | [cadcraft](cadcraft) |

## Download

The [releases page](https://github.com/HariSeldon343/fortibyte-suite/releases/latest) has one zip with the whole suite and one zip per app, for Windows 64-bit. Unzip the suite into a folder and open `fortibyte-studio.exe`; the apps are in the subfolders next to it. The programs are not digitally signed, so Windows may show a warning the first time they run. There are no automatic updates: new versions, if any, are published on the same page.

Italian page: [www.fortibyte.it/suite](https://www.fortibyte.it/suite).

## Source layout

- One folder per app, named after the original app (`craft-launcher`, `pdfcraft`, `wordcraft`, `gridcraft`, `deckcraft`, `soundcraft`, `cadcraft`). Each has its own README with what the fork changes and how to build it.
- `craft-libs@<revision>/` and `craft-ai-integrations@<revision>/`: rebranded copies of storytold's shared libraries at the revisions the apps use, referenced by relative paths.
- `fotobyte-workspace/`: Fotobyte with its own copies of the shared libraries.

Fortibyte builds and tests the suite on Windows with Rust 1.100.0.

## Licenses and trademarks

The code keeps the license of the original apps: MIT or Apache-2.0, at your option. Each folder has its `LICENSE-MIT`, `LICENSE-APACHE`, `NOTICE` and `ATTRIBUTION.md`. The Fortibyte name, logo and icons are trademarks and are not covered by those licenses: the terms are in `assets/brand/LICENSE-brand.txt` of each app. A fork of this suite must remove them.

The apps are early versions of early-stage originals and may contain the same defects. The suite is offered free of charge as a showcase, without guaranteed support.

## Issues

Problems with the Fortibyte builds: [issues](https://github.com/HariSeldon343/fortibyte-suite/issues). Security problems: [private report](https://github.com/HariSeldon343/fortibyte-suite/security/advisories/new).
