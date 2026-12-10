# Materiabyte

Materiabyte 0.4.2 is the node-based 3D material app of the [Fortibyte suite](../README.md). It is a rebranded fork of [MaterialCraft](https://github.com/storytold/materialcraft) 0.4.1 by the ArtCraft Team.

The code is free software under the MIT license or the Apache License 2.0, at your option. See [LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE) and [NOTICE](NOTICE). The Fortibyte name, logo and icons are trademarks and are not covered by those licenses: see [assets/brand/LICENSE-brand.txt](assets/brand/LICENSE-brand.txt). Third-party files are listed in [ATTRIBUTION.md](ATTRIBUTION.md).

## What the fork changes

- Name, icons and brand: Materiabyte and Fortibyte instead of MaterialCraft and ArtCraft. The About dialog and `NOTICE` credit the original app.
- Materiabyte checks for new versions at startup, at most once every 24 hours, and shows a notice when one is available. "Download" asks Fortibyte Studio to download the new version. Fortibyte Studio waits until Materiabyte is closed, installs the update and opens the app again. If the app is not in a folder next to Fortibyte Studio, "Download" opens the GitHub release page.
- Use "Help" > "Check for updates..." to check immediately. The command reports the result even if the app is up to date or the check fails. Clear "Check for updates when Materiabyte starts" right below the command in the "Help" menu. This setting takes effect the next time the app starts.
- The "Check for updates" setting of Fortibyte Studio, `FORTIBYTE_NO_UPDATE_CHECK` and `{"enabled": false}` in `Fortibyte/update-check.json` in the user configuration folder turn off all checks of Materiabyte.
- Links to storytold's website and community are removed.
- Internal crate, module and identifier names stay as upstream.
- The tests were aligned to the new names with the same renaming as the code.
- The "Help" menu and About dialog omit links to documentation, Discord, the ArtCraft website and "Report a bug". The fork also removes the three links on the start screen.
- As in MaterialCraft, the interface is in English, with Arabic as its only translation.

Features and file formats are the work of the MaterialCraft contributors. The original README, unchanged, is in [README.upstream.md](README.upstream.md). The other documents in this folder come from the original project: in places they still describe its release process, links and services, which the fork does not use.

## Build

Fortibyte builds and tests the suite on Windows with Rust 1.100.0. From this folder:

```
cargo build --release -p materialcraft
```

The program is `target/release/materialcraft.exe`. The dependencies of Materiabyte on craft-libs point to rebranded copies in the sibling folder `../craft-libs@6e03f65b/`. To build Materiabyte, Cargo fetches `storytold/egui` and `storytold/winit` from GitHub.

Tests: `cargo test --workspace`. Tests of features the fork turns off fail by design.

## Issues

Problems with the Fortibyte build: [https://github.com/HariSeldon343/fortibyte-suite/issues](https://github.com/HariSeldon343/fortibyte-suite/issues). A problem that also happens in MaterialCraft belongs upstream, in [storytold/materialcraft](https://github.com/storytold/materialcraft).
