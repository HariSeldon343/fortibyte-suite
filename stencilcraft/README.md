# Taglibyte

Taglibyte 0.1.1 is the laser cutting preparation app of the [Fortibyte suite](../README.md). It is a rebranded fork of [StencilCraft](https://github.com/storytold/stencilcraft) by the ArtCraft Team, from the main branch at revision `60c916c1` on 6 December 2026. StencilCraft has no published release.

The code is free software under the MIT license or the Apache License 2.0, at your option. See [LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE) and [NOTICE](NOTICE). The Fortibyte name, logo and icons are trademarks and are not covered by those licenses: see [assets/brand/LICENSE-brand.txt](assets/brand/LICENSE-brand.txt). Third-party files are listed in [ASSETS.md](ASSETS.md).

## What the fork changes

- Name, icons and brand: Taglibyte and Fortibyte instead of StencilCraft and ArtCraft. The About dialog and `NOTICE` credit the original app.
- Taglibyte checks for new versions at startup, at most once every 24 hours, and shows a notice when one is available. "Download" asks Fortibyte Studio to download the new version. Fortibyte Studio waits until Taglibyte is closed, installs the update and opens the app again. If the app is not in a folder next to Fortibyte Studio, "Download" opens the GitHub release page.
- Use "Help" > "Check for Updates…" to check immediately. The command reports the result even if the app is up to date or the check fails. Clear "Check for updates when Taglibyte starts" right below the command in the "Help" menu. This setting takes effect the next time the app starts.
- The "Check for updates" setting of Fortibyte Studio, `FORTIBYTE_NO_UPDATE_CHECK` and `{"enabled": false}` in `Fortibyte/update-check.json` in the user configuration folder turn off all checks of Taglibyte.
- Internal crate, module and identifier names stay as upstream.
- The tests were aligned to the new names with the same renaming as the code.
- "Help" > "About Taglibyte" opens a dialog with the app name, version and upstream credit, plus `NOTICE` and both licenses. The original "Help" > "About" command showed one line in the status bar.
- The build fetches VectorCraft revision `6b3a6b87` from storytold on GitHub. Some messages from that code still name VectorCraft, for example when a file fails to open.
- On Windows, Taglibyte uses the same folders as StencilCraft: `%APPDATA%\stencilcraft` for window state and `%LOCALAPPDATA%\stencilcraft\recovery` for recovery files.
- The suite build uses an English interface. To include translations, build with `CRAFT_I18N_DIR`. The translations use the fork's names.

Features and file formats are the work of the StencilCraft contributors. The original README, unchanged, is in [README.upstream.md](README.upstream.md). The other documents in this folder come from the original project: in places they still describe its release process, links and services, which the fork does not use.

## Build

Fortibyte builds and tests the suite on Windows with Rust 1.100.0. From this folder:

```
cargo build --release -p stencilcraft
```

The program is `target/release/stencilcraft.exe`. The dependencies of Taglibyte on craft-libs point to rebranded copies in the sibling folder `../craft-libs@351401b8/`. To build Taglibyte, Cargo fetches `storytold/egui`, `storytold/vectorcraft` and `storytold/winit` from GitHub.

Tests: `cargo test --workspace`. Tests of features the fork turns off fail by design.

## Issues

Problems with the Fortibyte build: [https://github.com/HariSeldon343/fortibyte-suite/issues](https://github.com/HariSeldon343/fortibyte-suite/issues). A problem that also happens in StencilCraft belongs upstream, in [storytold/stencilcraft](https://github.com/storytold/stencilcraft).
