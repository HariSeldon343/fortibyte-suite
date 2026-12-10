# Fortibyte Studio

Fortibyte Studio 0.22.0 is the launcher for the [Fortibyte suite](../README.md). It lists and opens the eighteen released apps and can install, update and uninstall them on request. It is a rebranded fork of [ArtCraft Launcher](https://github.com/storytold/craft-launcher) 0.20.4 by the ArtCraft Team.

The code is free software under the MIT license or the Apache License 2.0, at your option. See [LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE) and [NOTICE](NOTICE). The Fortibyte name, logo and icons are trademarks and are not covered by those licenses: see [assets/brand/LICENSE-brand.txt](assets/brand/LICENSE-brand.txt). Third-party files are listed in [ATTRIBUTION.md](ATTRIBUTION.md).

## What the fork changes

- Name, icons and brand: Fortibyte Studio and Fortibyte instead of ArtCraft Launcher and ArtCraft. Every app icon is a Fortibyte icon from `assets/app-icons-fortibyte/`.
- The local catalog in `crates/core/assets/local-catalog.rs` lists the eighteen Fortibyte apps, all released. Release versions and archive details come from the Fortibyte catalog on GitHub. Fortibyte Studio reads it at startup, then at most once every six hours, and immediately with the "Check for updates" button.
- Fortibyte Studio installs apps in the folder that contains the launcher. That folder must be writable. Installation requires no administrator privileges. When the catalog lists a newer Fortibyte Studio, a notice offers a button that opens the release page. The launcher does not update itself. To update it, run the newer installer from the release page. For a copy extracted from an archive, close it, download the standalone Fortibyte Studio archive and extract it into the suite folder to replace the old copy. It has no development builds and does not start with the system. It looks for each app in a folder named after its app id, such as `photocraft/`, with a `.fortibyte-app` marker. It searches its own folder and the five folders above it. The environment variable `FORTIBYTE_APPS_DIR` names another folder to search.
- Installers for the current user: an Inno Setup program for Windows in `packaging/windows/fortibyte-studio.iss`, a self-extracting `.run` file for Linux in `packaging/linux/installer/` and a `.pkg` file for macOS built by `packaging/macos/suite-pkg.sh`. They contain only Fortibyte Studio, which then downloads the apps.
- The first time an app that handles files is opened, on Windows and Linux, Fortibyte Studio asks whether to make it the default app for those files. The file types are in `crates/core/src/file_types.rs`. On Windows the choice is confirmed in Settings. On Linux it is set with `xdg-mime`.
- Italian is the launcher's sixteenth language, in `crates/ui-egui/src/i18n/it.tsv`.
- Internal crate, module and identifier names stay as upstream.

The original README, unchanged, is in [README.upstream.md](README.upstream.md). The other documents in this folder come from the original project: in places they still describe its release process, catalog and services, which the fork does not use.

![Fortibyte Studio in Italian](docs/screenshots/fortibyte-studio-it.png)

## Build

Fortibyte builds and tests the suite on Windows with Rust 1.100.0. From this folder:

```
cargo build --release -p artcraft-launcher
```

The program is `target/release/artcraft-launcher.exe`. The suite ships it as `fortibyte-studio.exe`.

Tests: `cargo test --workspace`. Storytold's online catalog, MSI and DMG installers, notarization, self-update and development builds stay disabled. Tests of features the fork turns off fail by design.

## Issues

Problems with the Fortibyte build: [https://github.com/HariSeldon343/fortibyte-suite/issues](https://github.com/HariSeldon343/fortibyte-suite/issues). A problem that also happens in ArtCraft Launcher belongs upstream, in [storytold/craft-launcher](https://github.com/storytold/craft-launcher).
