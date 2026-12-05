# Fortibyte Studio

Fortibyte Studio is the launcher of the [Fortibyte suite](../README.md): it lists the suite's seven apps and opens them. It is a rebranded fork of [ArtCraft Launcher](https://github.com/storytold/craft-launcher) by the ArtCraft Team, at version 0.20.4.

The code is free software under the MIT license or the Apache License 2.0, at your option ([LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE), [NOTICE](NOTICE)). The Fortibyte name, logo and icons are trademarks and are not covered by those licenses: see [assets/brand/LICENSE-brand.txt](assets/brand/LICENSE-brand.txt). Third-party files are listed in [ATTRIBUTION.md](ATTRIBUTION.md).

## What the fork changes

- Name, icons and brand: Fortibyte Studio and Fortibyte instead of ArtCraft Launcher and ArtCraft. Every app icon is a Fortibyte icon from `assets/app-icons-fortibyte/`.
- The online catalog of storytold is replaced by a local catalog of the seven Fortibyte apps (`crates/core/assets/local-catalog.rs` and `local-details.rs`).
- The launcher does not install, uninstall or update apps, has no development builds and does not start with the system. It finds each app in a folder named after the app id (for example `photocraft/`) that holds a `.fortibyte-app` marker, in the launcher's own folder or in one of the five folders above it; the environment variable `FORTIBYTE_APPS_DIR` names another folder to look in.
- Italian is the launcher's sixteenth language, in `crates/ui-egui/src/i18n/it.tsv`.
- Internal crate, module and identifier names stay as upstream.

The original README, unchanged, is in [README.upstream.md](README.upstream.md). The other documents in this folder come from the original project: in places they still describe its release process, catalog and services, which the fork does not use.

![Fortibyte Studio in Italian](docs/screenshots/fortibyte-studio-it.png)

## Build

Fortibyte builds and tests the suite on Windows with Rust 1.100.0. From this folder:

```
cargo build --release -p artcraft-launcher
```

The program is `target/release/artcraft-launcher.exe`; the suite ships it as `fortibyte-studio.exe`.

Tests: `cargo test --workspace`. Tests of features the fork turns off (online catalog, installation, updates, development builds) fail by design.

## Issues

Problems with the Fortibyte build: [https://github.com/HariSeldon343/fortibyte-suite/issues](https://github.com/HariSeldon343/fortibyte-suite/issues). A problem that also happens in ArtCraft Launcher belongs upstream, in [storytold/craft-launcher](https://github.com/storytold/craft-launcher).
