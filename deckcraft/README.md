# Slidebyte

Slidebyte is the presentation app of the [Fortibyte suite](../README.md). It is a rebranded fork of [DeckCraft](https://github.com/storytold/deckcraft) by the ArtCraft Team, at version 0.7.0.

The code is free software under the MIT license or the Apache License 2.0, at your option ([LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE), [NOTICE](NOTICE)). The Fortibyte name, logo and icons are trademarks and are not covered by those licenses: see [assets/brand/LICENSE-brand.txt](assets/brand/LICENSE-brand.txt). Third-party files are listed in [ATTRIBUTION.md](ATTRIBUTION.md).

## What the fork changes

- Name, icons and brand: Slidebyte and Fortibyte instead of DeckCraft and ArtCraft. The About dialog and `NOTICE` credit the original app.
- Automatic updates are off: the app does not check or download new versions.
- Links to storytold's website and community are removed.
- Internal crate, module and identifier names stay as upstream.
- The tests were aligned to the new names with the same renaming as the code.

Features and file formats are the work of the DeckCraft contributors. The original README, unchanged, is in [README.upstream.md](README.upstream.md). The other documents in this folder come from the original project: in places they still describe its release process, links and services, which the fork does not use.

## Build

Fortibyte builds and tests the suite on Windows with Rust 1.100.0. From this folder:

```
cargo build --release -p deckcraft
```

The program is `target/release/deckcraft.exe`. Slidebyte does not depend on craft-libs or craft-ai-integrations.

Tests: `cargo test --workspace`. Tests of features the fork turns off fail by design.

## Issues

Problems with the Fortibyte build: [https://github.com/HariSeldon343/fortibyte-suite/issues](https://github.com/HariSeldon343/fortibyte-suite/issues). A problem that also happens in DeckCraft belongs upstream, in [storytold/deckcraft](https://github.com/storytold/deckcraft).
