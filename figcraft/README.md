# Prototipobyte

Prototipobyte 0.20.1 is the interface design and prototyping app of the [Fortibyte suite](../README.md). It is a rebranded fork of [FigCraft](https://github.com/storytold/figcraft) 0.20.0 by the ArtCraft Team.

The code is free software under the MIT license or the Apache License 2.0, at your option. See [LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE) and [NOTICE](NOTICE). The Fortibyte name, logo and icons are trademarks and are not covered by those licenses: see [assets/brand/LICENSE-brand.txt](assets/brand/LICENSE-brand.txt). Third-party files are listed in [ATTRIBUTION.md](ATTRIBUTION.md).

## What the fork changes

- Name, icons and brand: Prototipobyte and Fortibyte instead of FigCraft and ArtCraft. The About dialog and `NOTICE` credit the original app.
- Prototipobyte checks for new versions at startup, at most once every 24 hours, and shows a notice when one is available. "Download" asks Fortibyte Studio to download the new version. Fortibyte Studio waits until Prototipobyte is closed, installs the update and opens the app again. If the app is not in a folder next to Fortibyte Studio, "Download" opens the GitHub release page.
- Use "Check for updates…" in the "?" menu at the lower right of the canvas to check immediately. The command reports the result even if the app is up to date or the check fails. Clear "Check for updates when Prototipobyte starts" right below the command in the same menu. This setting takes effect the next time the app starts.
- The "Check for updates" setting of Fortibyte Studio, `FORTIBYTE_NO_UPDATE_CHECK` and `{"enabled": false}` in `Fortibyte/update-check.json` in the user configuration folder turn off all checks of Prototipobyte.
- Links to storytold's website and community are removed.
- Internal crate, module and identifier names stay as upstream.
- The tests were aligned to the new names with the same renaming as the code.
- The "?" menu drops "Help page". The About dialog drops "Report a problem" and links to the website and community.
- The settings folder is `Prototipobyte`. Set `PROTOTIPOBYTE_CONFIG_DIR` to use another folder.
- The interface is in English and twenty-two other languages, including Italian. The translations use the fork's names.

Features and file formats are the work of the FigCraft contributors. The original README, unchanged, is in [README.upstream.md](README.upstream.md). The other documents in this folder come from the original project: in places they still describe its release process, links and services, which the fork does not use.

## Build

Fortibyte builds and tests the suite on Windows with Rust 1.100.0. From this folder:

```
cargo build --release -p figcraft
```

The program is `target/release/figcraft.exe`. The dependencies of Prototipobyte on craft-libs point to rebranded copies in the sibling folder `../craft-libs@d45308b7/`. To build Prototipobyte, Cargo fetches `storytold/egui` and `storytold/winit` from GitHub.

Tests: `cargo test --workspace`. Tests of features the fork turns off fail by design.

## Issues

Problems with the Fortibyte build: [https://github.com/HariSeldon343/fortibyte-suite/issues](https://github.com/HariSeldon343/fortibyte-suite/issues). A problem that also happens in FigCraft belongs upstream, in [storytold/figcraft](https://github.com/storytold/figcraft).
