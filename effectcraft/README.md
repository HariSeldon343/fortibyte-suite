# Effettobyte

Effettobyte 0.26.1 is the motion graphics and visual effects app of the [Fortibyte suite](../README.md). It is a rebranded fork of [EffectCraft](https://github.com/storytold/effectcraft) 0.26.0 by the ArtCraft Team.

The code is free software under the MIT license or the Apache License 2.0, at your option. See [LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE) and [NOTICE](NOTICE). The Fortibyte name, logo and icons are trademarks and are not covered by those licenses: see [assets/brand/LICENSE-brand.txt](assets/brand/LICENSE-brand.txt). Third-party files are listed in [ATTRIBUTION.md](ATTRIBUTION.md).

## What the fork changes

- Name, icons and brand: Effettobyte and Fortibyte instead of EffectCraft and ArtCraft. The About dialog and `NOTICE` credit the original app.
- Effettobyte checks for new versions at startup, at most once every 24 hours, and shows a notice when one is available. "Download" asks Fortibyte Studio to download the new version. Fortibyte Studio waits until Effettobyte is closed, installs the update and opens the app again. If the app is not in a folder next to Fortibyte Studio, "Download" opens the GitHub release page.
- Use "Help" > "Check for Updates..." to check immediately. The command reports the result even if the app is up to date or the check fails. Clear "Check for updates when Effettobyte starts" right below the command in the "Help" menu. This setting takes effect the next time the app starts.
- The "Check for updates" setting of Fortibyte Studio, `FORTIBYTE_NO_UPDATE_CHECK` and `{"enabled": false}` in `Fortibyte/update-check.json` in the user configuration folder turn off all checks of Effettobyte.
- Links to storytold's website and community are removed.
- Internal crate, module and identifier names stay as upstream.
- The tests were aligned to the new names with the same renaming as the code.
- The header and About dialog show the Fortibyte app icon. The header drops community, repository and website links. The home screen drops community links and "More ArtCraft apps".
- The "Help" menu drops the upstream `F1` guide and GitHub help, online tutorials and links to the community, feedback, the ArtCraft site, the app page and the source repository.
- The community plug-in catalog is off. The "Plug-in Library" page in settings has no "Fetch Catalog" button and says "The community plug-in catalog is off in this edition: the Plug-in Library downloads nothing." Plug-in developers can point `library.refresh` to a test catalog with the `catalog` parameter.
- The project format retains the `EffectCraftProject` root element for compatibility. Some messages for unsupported video formats still name FilmCraft. They come from FilmCraft code that the build fetches from storytold on GitHub.
- The interface is in English and eleven other languages, not including Italian. The translations use the fork's names.

Features and file formats are the work of the EffectCraft contributors. The original README, unchanged, is in [README.upstream.md](README.upstream.md). The other documents in this folder come from the original project: in places they still describe its release process, links and services, which the fork does not use.

## Build

Fortibyte builds and tests the suite on Windows with Rust 1.100.0. From this folder:

```
cargo build --release -p effectcraft
```

The program is `target/release/effectcraft.exe`. The dependencies of Effettobyte on craft-libs point to rebranded copies in the sibling folders `../craft-libs@33be3562/`, `../craft-libs@8fa4db64/`. To build Effettobyte, Cargo fetches `storytold/egui`, `storytold/filmcraft` and `storytold/winit` from GitHub.

Tests: `cargo test --workspace`. Tests of features the fork turns off fail by design.

## Issues

Problems with the Fortibyte build: [https://github.com/HariSeldon343/fortibyte-suite/issues](https://github.com/HariSeldon343/fortibyte-suite/issues). A problem that also happens in EffectCraft belongs upstream, in [storytold/effectcraft](https://github.com/storytold/effectcraft).
