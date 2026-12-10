# Fortibyte suite

The free, open-source Fortibyte suite includes the Fortibyte Studio launcher and eighteen desktop apps for 64-bit Windows, Linux x86_64 and macOS on Apple silicon. Each one is a rebranded fork of an open-source app by [storytold](https://github.com/storytold), the ArtCraft Team, released under the MIT license or the Apache License 2.0. Fortibyte is not affiliated with storytold or the ArtCraft Team.

| App | What it does | Version | Based on | Folder |
|---|---|---|---|---|
| Fortibyte Studio | lists and opens the apps and can install, update and uninstall them | 0.23.0 | [ArtCraft Launcher](https://github.com/storytold/craft-launcher) | [craft-launcher](craft-launcher) |
| Fotobyte | layered photo editor | 0.23.3 | [PhotoCraft](https://github.com/storytold/photocraft) | [fotobyte-workspace/fotobyte](fotobyte-workspace/fotobyte) |
| Pdfbyte | PDF reader and editor | 0.22.3 | [PdfCraft](https://github.com/storytold/pdfcraft) | [pdfcraft](pdfcraft) |
| Testobyte | word processor | 0.7.2 | [WordCraft](https://github.com/storytold/wordcraft) | [wordcraft](wordcraft) |
| Cellabyte | spreadsheet | 0.7.2 | [GridCraft](https://github.com/storytold/gridcraft) | [gridcraft](gridcraft) |
| Slidebyte | presentations | 0.7.2 | [DeckCraft](https://github.com/storytold/deckcraft) | [deckcraft](deckcraft) |
| Suonobyte | audio recording and editing | 0.7.2 | [SoundCraft](https://github.com/storytold/soundcraft) | [soundcraft](soundcraft) |
| Disegnobyte | CAD technical drawing | 0.7.2 | [CADCraft](https://github.com/storytold/cadcraft) | [cadcraft](cadcraft) |
| Animabyte | 2D vector animation | 0.3.1 | [AniCraft](https://github.com/storytold/anicraft) | [anicraft](anicraft) |
| Texturebyte | 3D texture painting | 0.6.2 | [TextureCraft](https://github.com/storytold/texturecraft) | [texturecraft](texturecraft) |
| Materiabyte | node-based 3D materials | 0.4.2 | [MaterialCraft](https://github.com/storytold/materialcraft) | [materialcraft](materialcraft) |
| Radiobyte | software inspection and rebuilding | 0.6.2 | [Craft Anything](https://github.com/storytold/craft-anything) | [craft-anything](craft-anything) |
| Paginabyte | page layout and publishing | 0.22.1 | [DesignCraft](https://github.com/storytold/designcraft) | [designcraft](designcraft) |
| Lucebyte | photo cataloging and non-destructive development | 0.22.1 | [LightCraft](https://github.com/storytold/lightcraft) | [lightcraft](lightcraft) |
| Prototipobyte | interface design and prototyping | 0.20.1 | [FigCraft](https://github.com/storytold/figcraft) | [figcraft](figcraft) |
| Effettobyte | motion graphics and visual effects | 0.26.1 | [EffectCraft](https://github.com/storytold/effectcraft) | [effectcraft](effectcraft) |
| Videobyte | video editing | 0.21.1 | [FilmCraft](https://github.com/storytold/filmcraft) | [filmcraft](filmcraft) |
| Vettorbyte | vector graphics | 0.25.3 | [VectorCraft](https://github.com/storytold/vectorcraft) | [vectorcraft](vectorcraft) |
| Taglibyte | drawing preparation for laser cutting | 0.1.1 | [StencilCraft](https://github.com/storytold/stencilcraft) | [stencilcraft](stencilcraft) |

## Download

For each platform, the [releases page](https://github.com/HariSeldon343/fortibyte-suite/releases/latest) has an installer of Fortibyte Studio, one archive for the whole suite, one for Fortibyte Studio alone and one for each of the eighteen apps.

### Installer

The installer contains Fortibyte Studio and installs it for the current user, without administrator rights. The apps are then chosen and downloaded in Fortibyte Studio. Fortibyte Studio and the apps then update from their own notices, as described in [Updates](#updates).

- Windows 64-bit. Run `fortibyte-studio-0.23.0-windows-x64-setup.exe`. The installer lacks a digital signature: Windows may show a security warning and an antivirus may block it.
- Linux x86_64. Run `sh fortibyte-studio-0.23.0-linux-x64-setup.run`, without `sudo`. Linux requires glibc 2.35 or later.
- macOS on Apple silicon. Open `fortibyte-studio-0.23.0-macos-arm64-setup.pkg`. It installs to `~/Applications/Fortibyte Suite` and requires macOS 11 or later. macOS may block it the first time: see the security steps below.

The first time an app that handles files is opened from Fortibyte Studio, on Windows and Linux, Fortibyte Studio asks whether to make it the default app for those files. Radiobyte, Effettobyte and Taglibyte do not ask. On Windows, if you accept, Fortibyte Studio opens Settings, where you set the default.

### Archives

- Windows 64-bit. Extract `fortibyte-suite-2026.12.10.2-windows-x64.zip` to a folder and open `fortibyte-studio.exe`. Windows may show a security warning the first time the programs run because they lack digital signatures.
- Linux x86_64. Extract `fortibyte-suite-2026.12.10.2-linux-x64.tar.gz` and run `fortibyte-studio` in `Fortibyte Suite`. Linux requires glibc 2.35 or later.
- macOS on Apple silicon. Extract `fortibyte-suite-2026.12.10.2-macos-arm64.zip` and open `Fortibyte Studio.app` in `Fortibyte Suite`. The Mac builds require macOS 11 or later. The installer is recommended on a Mac: macOS may run an app extracted from an archive from another location, where it cannot find or install the other apps.

The app subfolders are beside the launcher. Use Fortibyte Studio to install missing apps. To add a separately downloaded app, extract its folder beside the launcher.

The macOS installer and apps lack Apple Developer signatures and Apple notarization. `Fortibyte Studio.app` has only an ad hoc signature. Apple advises against overriding security settings for apps it has not checked. No hands-on testing was done on a Mac.

To proceed anyway, first try to open the installer or the app. If macOS shows the unknown developer warning, choose "System Settings" from the Apple menu. Select "Privacy & Security" in the sidebar, scrolling down if needed. Under "Security", click "Open", then "Open Anyway". The "Open Anyway" button is available for about an hour after the attempt to open the app. Enter the login password and click "OK". macOS saves an exception so the app can be opened by double-clicking it next time.

The SHA-256 checksums are in `SHA256SUMS.txt`.

Italian page: [www.fortibyte.it/suite](https://www.fortibyte.it/suite).

## Updates

From `v2026.12.07`, the apps and Fortibyte Studio show a notice for their own new versions. Releases up to `v2026.12.06` show no notices. Each app checks at startup at most once every 24 hours, and its update command checks immediately. From `v2026.12.10.2`, updates install from the notice. In Fortibyte Studio, "Update and restart" downloads the new version, checks its size and SHA-256 against the catalog, replaces the running copy and opens it again. If that copy cannot be replaced, the notice has a "Download" button that opens the release page. In an app, "Download" asks Fortibyte Studio to download the update. Fortibyte Studio waits until the app is closed, installs the update and opens the app again. If an app is not in a folder next to Fortibyte Studio, "Download" opens the release page. Users of an earlier release must quit Fortibyte Studio from its tray icon and update it once, with the installer if it came from the installer or with the standalone archive otherwise, then update the apps with the buttons in Fortibyte Studio.

Turn off "Check for updates" in Fortibyte Studio settings to disable checks across the suite. To turn off the checks of all apps without Fortibyte Studio, set `FORTIBYTE_NO_UPDATE_CHECK` or write `{"enabled": false}` to `Fortibyte/update-check.json` under `%APPDATA%` on Windows, `~/.config` on Linux or `~/Library/Application Support` on macOS. To disable startup checks for one app, use preferences in Pdfbyte or Fotobyte. In the other sixteen apps, clear the checkbox beside the update command. Every check goes to `raw.githubusercontent.com`. GitHub sees only the computer's IP address and the requesting program's name and version. The catalog is unsigned. Fortibyte Studio checks archive size and SHA-256 before installation and rejects downgrades.

## Source layout

- One folder per app, named after the original app: `craft-launcher`, `pdfcraft`, `wordcraft`, `gridcraft`, `deckcraft`, `soundcraft`, `cadcraft`, `anicraft`, `texturecraft`, `materialcraft`, `craft-anything`, `designcraft`, `lightcraft`, `figcraft`, `effectcraft`, `filmcraft`, `vectorcraft`, `stencilcraft`. Each has its own README with what the fork changes and how to build it.
- `craft-libs@<revision>/` and `craft-ai-integrations@<revision>/`: rebranded copies of storytold's shared libraries at the revisions the apps use, referenced by relative paths.
- `fotobyte-workspace/`: Fotobyte with its own copies of the shared libraries.
- `fortibyte-update/`: the crate the apps use to read the Fortibyte catalog. Fotobyte uses the copy in `fotobyte-workspace/fortibyte-update/`.
- `catalog/`: `fortibyte-catalog.json`, with the latest release and archive details for Fortibyte Studio and each app.
- `tools/`: `build_app.py`, which builds and packages an app, and `catalog.py`, which generates the catalog from published releases.

Fortibyte builds and tests the suite on Windows with Rust 1.100.0. GitHub Actions uses the same Rust version to build on `ubuntu-22.04` for Linux, on `macos-15` for macOS and on `windows-2022` for Windows. The workflow `.github/workflows/build.yml` runs tests on each fork and on the corresponding storytold app at the revision used to create the fork.

## Licenses and trademarks

The code keeps the license of the original apps: MIT or Apache-2.0, at your option. Each app folder has its `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`, and the app's README links to the list of third-party files. The Fortibyte name, logo and icons are trademarks and are not covered by those licenses: the terms are in `assets/brand/LICENSE-brand.txt` of each app. A fork of this suite must remove them.

The Fortibyte apps may contain the same defects as the original apps. In the READMEs of some original apps, storytold states that development is still at an early stage. The suite is offered free of charge as a showcase, without guaranteed support.

## Issues

Problems with the Fortibyte builds: [issues](https://github.com/HariSeldon343/fortibyte-suite/issues). Security problems: [private report](https://github.com/HariSeldon343/fortibyte-suite/security/advisories/new).
