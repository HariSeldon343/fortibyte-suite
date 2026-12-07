# Fortibyte suite

The free, open-source Fortibyte suite includes the Fortibyte Studio launcher and eleven desktop apps for 64-bit Windows, Linux x86_64 and macOS on Apple silicon. Each one is a rebranded fork of an open-source app by [storytold](https://github.com/storytold), the ArtCraft Team, released under the MIT license or the Apache License 2.0. Fortibyte is not affiliated with storytold or the ArtCraft Team.

| App | What it does | Version | Based on | Folder |
|---|---|---|---|---|
| Fortibyte Studio | lists and opens the apps and can install, update and uninstall them | 0.21.0 | [ArtCraft Launcher](https://github.com/storytold/craft-launcher) | [craft-launcher](craft-launcher) |
| Fotobyte | layered photo editor | 0.23.2 | [PhotoCraft](https://github.com/storytold/photocraft) | [fotobyte-workspace/fotobyte](fotobyte-workspace/fotobyte) |
| Pdfbyte | PDF reader and editor | 0.22.2 | [PdfCraft](https://github.com/storytold/pdfcraft) | [pdfcraft](pdfcraft) |
| Testobyte | word processor | 0.7.1 | [WordCraft](https://github.com/storytold/wordcraft) | [wordcraft](wordcraft) |
| Cellabyte | spreadsheet | 0.7.1 | [GridCraft](https://github.com/storytold/gridcraft) | [gridcraft](gridcraft) |
| Slidebyte | presentations | 0.7.1 | [DeckCraft](https://github.com/storytold/deckcraft) | [deckcraft](deckcraft) |
| Suonobyte | audio recording and editing | 0.7.1 | [SoundCraft](https://github.com/storytold/soundcraft) | [soundcraft](soundcraft) |
| Disegnobyte | CAD technical drawing | 0.7.1 | [CADCraft](https://github.com/storytold/cadcraft) | [cadcraft](cadcraft) |
| Animabyte | 2D vector animation | 0.3.0 | [AniCraft](https://github.com/storytold/anicraft) | [anicraft](anicraft) |
| Texturebyte | 3D texture painting | 0.6.1 | [TextureCraft](https://github.com/storytold/texturecraft) | [texturecraft](texturecraft) |
| Materiabyte | node-based 3D materials | 0.4.1 | [MaterialCraft](https://github.com/storytold/materialcraft) | [materialcraft](materialcraft) |
| Radiobyte | software inspection and rebuilding | 0.6.1 | [Craft Anything](https://github.com/storytold/craft-anything) | [craft-anything](craft-anything) |

## Download

For each platform, the [releases page](https://github.com/HariSeldon343/fortibyte-suite/releases/latest) has one archive for the whole suite, one for Fortibyte Studio alone and one for each of the eleven apps.

- Windows 64-bit. Extract `fortibyte-suite-2026.12.07.2-windows-x64.zip` to a folder and open `fortibyte-studio.exe`. Windows may show a security warning the first time the programs run because they lack digital signatures.
- Linux x86_64. Extract `fortibyte-suite-2026.12.07.2-linux-x64.tar.gz` and run `fortibyte-studio` in `Fortibyte Suite`. Linux requires glibc 2.35 or later.
- macOS on Apple silicon. Extract `fortibyte-suite-2026.12.07.2-macos-arm64.zip` and open `Fortibyte Studio.app` in `Fortibyte Suite`. The Mac builds require macOS 11 or later.

The app subfolders are beside the launcher. Use Fortibyte Studio to install missing apps. To add a separately downloaded app, extract its folder beside the launcher.

The macOS apps lack Apple Developer signatures and Apple notarization. `Fortibyte Studio.app` has only an ad hoc signature. Apple advises against overriding security settings for apps it has not checked. No hands-on testing was done on a Mac.

To proceed anyway, first try to open the app. If macOS shows the unknown developer warning, choose "System Settings" from the Apple menu. Select "Privacy & Security" in the sidebar, scrolling down if needed. Under "Security", click "Open", then "Open Anyway". The "Open Anyway" button is available for about an hour after the attempt to open the app. Enter the login password and click "OK". macOS saves an exception so the app can be opened by double-clicking it next time.

The SHA-256 checksums are in `SHA256SUMS.txt`.

Italian page: [www.fortibyte.it/suite](https://www.fortibyte.it/suite).

## Updates

From `v2026.12.07`, the apps and Fortibyte Studio show a notice for their own new versions. Users of `v2026.12.06` or an earlier release must download `v2026.12.07` or a later release manually once. Each app checks at startup at most once every 24 hours, and its update command checks immediately. In an app, "Download" opens the release page. The apps do not download, install or run updates. Use the update button in Fortibyte Studio to install app updates. For a separately downloaded app, download the new app archive from the release page. To update Fortibyte Studio, close it, download its standalone archive and extract it into the suite folder to replace the old copy.

Turn off "Check for updates" in Fortibyte Studio settings to disable checks across the suite. To turn off the checks of all apps without Fortibyte Studio, set `FORTIBYTE_NO_UPDATE_CHECK` or write `{"enabled": false}` to `Fortibyte/update-check.json` under `%APPDATA%` on Windows, `~/.config` on Linux or `~/Library/Application Support` on macOS. To disable startup checks for one app, use preferences in Pdfbyte or Fotobyte. In the other nine apps, clear the checkbox beside the update command. Every check goes to `raw.githubusercontent.com`. GitHub sees only the computer's IP address and the requesting program's name and version. The catalog is unsigned. Fortibyte Studio checks archive size and SHA-256 before installation and rejects downgrades.

## Source layout

- One folder per app, named after the original app: `craft-launcher`, `pdfcraft`, `wordcraft`, `gridcraft`, `deckcraft`, `soundcraft`, `cadcraft`, `anicraft`, `texturecraft`, `materialcraft`, `craft-anything`. Each has its own README with what the fork changes and how to build it.
- `craft-libs@<revision>/` and `craft-ai-integrations@<revision>/`: rebranded copies of storytold's shared libraries at the revisions the apps use, referenced by relative paths.
- `fotobyte-workspace/`: Fotobyte with its own copies of the shared libraries.
- `fortibyte-update/`: the crate the apps use to read the Fortibyte catalog. Fotobyte uses the copy in `fotobyte-workspace/fortibyte-update/`.
- `catalog/`: `fortibyte-catalog.json`, with the latest release and archive details for Fortibyte Studio and each app.
- `tools/`: `build_app.py`, which builds and packages an app, and `catalog.py`, which generates the catalog from published releases.

Fortibyte builds and tests the suite on Windows with Rust 1.100.0. GitHub Actions uses the same Rust version to build on `ubuntu-22.04` for Linux, on `macos-15` for macOS and on `windows-2022` for Windows. The workflow `.github/workflows/build.yml` runs tests on each fork and on the corresponding storytold app at the revision used to create the fork.

## Licenses and trademarks

The code keeps the license of the original apps: MIT or Apache-2.0, at your option. Each folder has its `LICENSE-MIT`, `LICENSE-APACHE`, `NOTICE` and `ATTRIBUTION.md`. The Fortibyte name, logo and icons are trademarks and are not covered by those licenses: the terms are in `assets/brand/LICENSE-brand.txt` of each app. A fork of this suite must remove them.

The apps are early versions of early-stage originals and may contain the same defects. The suite is offered free of charge as a showcase, without guaranteed support.

## Issues

Problems with the Fortibyte builds: [issues](https://github.com/HariSeldon343/fortibyte-suite/issues). Security problems: [private report](https://github.com/HariSeldon343/fortibyte-suite/security/advisories/new).
