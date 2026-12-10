# Lucebyte

Lucebyte 0.22.1 is the photo cataloging and non-destructive development app of the [Fortibyte suite](../README.md). It is a rebranded fork of [LightCraft](https://github.com/storytold/lightcraft) 0.22.0 by the ArtCraft Team.

The code is free software under the MIT license or the Apache License 2.0, at your option. See [LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE) and [NOTICE](NOTICE). The Fortibyte name, logo and icons are trademarks and are not covered by those licenses: see [assets/brand/LICENSE-brand.txt](assets/brand/LICENSE-brand.txt). Third-party files are listed in [assets/ATTRIBUTION.md](assets/ATTRIBUTION.md).

## What the fork changes

- Name, icons and brand: Lucebyte and Fortibyte instead of LightCraft and ArtCraft. The About dialog and `NOTICE` credit the original app.
- Lucebyte checks for new versions at startup, at most once every 24 hours, and shows a notice when one is available. "Download" asks Fortibyte Studio to download the new version. Fortibyte Studio waits until Lucebyte is closed, installs the update and opens the app again. If the app is not in a folder next to Fortibyte Studio, "Download" opens the GitHub release page.
- Use "Help" > "Check for Updates…" to check immediately. The command reports the result even if the app is up to date or the check fails. Clear "Check for updates when Lucebyte starts" right below the command in the "Help" menu. This setting takes effect the next time the app starts.
- The "Check for updates" setting of Fortibyte Studio, `FORTIBYTE_NO_UPDATE_CHECK` and `{"enabled": false}` in `Fortibyte/update-check.json` in the user configuration folder turn off all checks of Lucebyte.
- Links to storytold's website and community are removed.
- Internal crate, module and identifier names stay as upstream.
- The tests were aligned to the new names with the same renaming as the code.
- The top bar drops the community icon. The "Help" menu drops links to the community, feedback, the app site, the source repository, the ArtCraft site and GitHub help.
- The setup guide for the SAM 3 model used by AI masks points to [docs/ai-masks.md](docs/ai-masks.md) in the fork repository.
- "Help" > "What's New" uses the fork's names. "Edit in Fotobyte" opens the photo in Fotobyte.
- DNG files retain the "LightCraft DNG 2" tag for compatibility.
- The interface is in English and seventeen other languages, including Italian. The translations use the fork's names.

Features and file formats are the work of the LightCraft contributors. The original README, unchanged, is in [README.upstream.md](README.upstream.md). The other documents in this folder come from the original project: in places they still describe its release process, links and services, which the fork does not use.

## Build

Fortibyte builds and tests the suite on Windows with Rust 1.100.0. From this folder:

```
cargo build --release -p lightcraft
```

The program is `target/release/lightcraft.exe`. The dependencies of Lucebyte on craft-libs point to rebranded copies in the sibling folder `../craft-libs@b2d2a1e9/`. To build Lucebyte, Cargo fetches `storytold/egui` and `storytold/winit` from GitHub.

Tests: `cargo test --workspace`. Tests of features the fork turns off fail by design.

## Issues

Problems with the Fortibyte build: [https://github.com/HariSeldon343/fortibyte-suite/issues](https://github.com/HariSeldon343/fortibyte-suite/issues). A problem that also happens in LightCraft belongs upstream, in [storytold/lightcraft](https://github.com/storytold/lightcraft).
