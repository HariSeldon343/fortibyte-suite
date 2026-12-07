# Radiobyte

Radiobyte is the program inspector of the [Fortibyte suite](../README.md). It is a rebranded fork of [Craft Anything](https://github.com/storytold/craft-anything) by the ArtCraft Team, at version 0.6.1.

The code is free software under the MIT license or the Apache License 2.0, at your option ([LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE), [NOTICE](NOTICE)). The Fortibyte name, logo and icons are trademarks and are not covered by those licenses: see [assets/brand/LICENSE-brand.txt](assets/brand/LICENSE-brand.txt). Third-party files are listed in [ATTRIBUTION.md](ATTRIBUTION.md).

## What the fork changes

- Name, icons and brand: Radiobyte and Fortibyte instead of Craft Anything and ArtCraft. The About dialog and `NOTICE` credit the original app.
- Automatic updates are off: the app does not check or download new versions.
- Links to storytold's website and community are removed.
- Internal crate, module and identifier names stay as upstream.
- The tests were aligned to the new names with the same renaming as the code.
- Help opens the About dialog, with the origin of the app, `NOTICE` and the licenses.
- The app identifies itself to OpenRouter with the Fortibyte suite's repository instead of storytold's.

Features and file formats are the work of the Craft Anything contributors. The original README, unchanged, is in [README.upstream.md](README.upstream.md). The other documents in this folder come from the original project: in places they still describe its release process, links and services, which the fork does not use.

## Build

Fortibyte builds and tests the suite on Windows with Rust 1.100.0. From this folder:

```
cargo build --release -p craft-anything
```

The program is `target/release/craft-anything.exe`. The dependencies of Radiobyte on craft-libs point to rebranded copies in the sibling folder `../craft-libs@6ac2a6a3/`.

Tests: `cargo test --workspace`. Tests of features the fork turns off fail by design.

## Issues

Problems with the Fortibyte build: [https://github.com/HariSeldon343/fortibyte-suite/issues](https://github.com/HariSeldon343/fortibyte-suite/issues). A problem that also happens in Craft Anything belongs upstream, in [storytold/craft-anything](https://github.com/storytold/craft-anything).
