# Fotobyte

Fotobyte is the layered photo editor of the [Fortibyte suite](../../README.md). It is a rebranded fork of [PhotoCraft](https://github.com/storytold/photocraft) by the ArtCraft Team, at version 0.23.1.

The code is free software under the MIT license or the Apache License 2.0, at your option ([LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE), [NOTICE](NOTICE)). The Fortibyte name, logo and icons are trademarks and are not covered by those licenses: see [assets/brand/LICENSE-brand.txt](assets/brand/LICENSE-brand.txt). Third-party files are listed in [ATTRIBUTION.md](ATTRIBUTION.md).

## What the fork changes

- Name, icons and brand: Fotobyte and Fortibyte instead of PhotoCraft and ArtCraft. The About dialog and `NOTICE` credit the original app.
- Automatic updates are off: the app does not check or download new versions.
- Links to storytold's website and community are removed.
- Internal crate, module and identifier names stay as upstream.
- The tests were aligned to the new names with the same renaming as the code.
- The app icon is the Fortibyte shield; there is no separate icon for development builds.
- The Learn link to storytold's website is removed.
- Shell completions are generated for `fotobyte-cli`.

Features and file formats are the work of the PhotoCraft contributors. The original README, unchanged, is in [README.upstream.md](README.upstream.md). The other documents in this folder come from the original project: in places they still describe its release process, links and services, which the fork does not use.

## Build

Fortibyte builds and tests the suite on Windows with Rust 1.100.0. From this folder:

```
cargo build --release -p photocraft
```

The program is `target/release/photocraft.exe`. The dependencies of Fotobyte on craft-libs and craft-ai-integrations point to rebranded copies in the sibling folders `../craft-ai-integrations/`, `../craft-libs/`. To build Fotobyte, Cargo fetches `storytold/craft-libs`, `storytold/egui` and `storytold/winit` from GitHub.

Tests: `cargo test --workspace`. Tests of features the fork turns off fail by design.

## Issues

Problems with the Fortibyte build: [https://github.com/HariSeldon343/fortibyte-suite/issues](https://github.com/HariSeldon343/fortibyte-suite/issues). A problem that also happens in PhotoCraft belongs upstream, in [storytold/photocraft](https://github.com/storytold/photocraft).
