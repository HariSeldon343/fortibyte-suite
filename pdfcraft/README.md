# Pdfbyte

Pdfbyte is the PDF reader and editor of the [Fortibyte suite](../README.md). It is a rebranded fork of [PdfCraft](https://github.com/storytold/pdfcraft) by the ArtCraft Team, at version 0.22.0.

The code is free software under the MIT license or the Apache License 2.0, at your option ([LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE), [NOTICE](NOTICE)). The Fortibyte name, logo and icons are trademarks and are not covered by those licenses: see [assets/brand/LICENSE-brand.txt](assets/brand/LICENSE-brand.txt). Third-party files are listed in [ATTRIBUTION.md](ATTRIBUTION.md).

## What the fork changes

- Name, icons and brand: Pdfbyte and Fortibyte instead of PdfCraft and ArtCraft. The About dialog and `NOTICE` credit the original app.
- Automatic updates are off: the app does not check or download new versions.
- Links to storytold's website and community are removed.
- Internal crate, module and identifier names stay as upstream.
- The tests were aligned to the new names with the same renaming as the code.
- The Discord link is removed.
- The ArtCraft logos in `assets/brand/neutral/` are replaced by plain grey placeholders, which are not marks.
- In `ATTRIBUTION.toml`, icons and logos carry the licence `LicenseRef-Fortibyte-Trademark`.

Features and file formats are the work of the PdfCraft contributors. The original README, unchanged, is in [README.upstream.md](README.upstream.md). The other documents in this folder come from the original project: in places they still describe its release process, links and services, which the fork does not use.

## Build

Fortibyte builds and tests the suite on Windows with Rust 1.100.0. From this folder:

```
cargo build --release -p pdfcraft
```

The program is `target/release/pdfcraft.exe`. The dependencies of Pdfbyte on craft-libs point to rebranded copies in the sibling folders `../craft-libs@010702ee/`, `../craft-libs@1546550b/`, `../craft-libs@23acc704/`, `../craft-libs@8503f24c/`, `../craft-libs@9eb02be8/`, `../craft-libs@a7c6c9d6/`, `../craft-libs@b8eaa8e2/`, `../craft-libs@bc4aae37/`, `../craft-libs@e2dc681a/`, `../craft-libs@e7873217/`, `../craft-libs@fbb2d4b2/`, `../craft-libs@fbb3f47f/`, `../craft-libs@fd5e2fef/`. To build Pdfbyte, Cargo fetches `storytold/egui`, `storytold/winit` and `storytold/winprint.rs` from GitHub.

Tests: `cargo test --workspace`. Tests of features the fork turns off fail by design.

## Issues

Problems with the Fortibyte build: [https://github.com/HariSeldon343/fortibyte-suite/issues](https://github.com/HariSeldon343/fortibyte-suite/issues). A problem that also happens in PdfCraft belongs upstream, in [storytold/pdfcraft](https://github.com/storytold/pdfcraft).
