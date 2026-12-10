# Videobyte

Videobyte 0.21.1 is the video editing app of the [Fortibyte suite](../README.md). It is a rebranded fork of [FilmCraft](https://github.com/storytold/filmcraft) 0.21.0 by the ArtCraft Team.

The code is free software under the MIT license or the Apache License 2.0, at your option. See [LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE) and [NOTICE](NOTICE). The Fortibyte name, logo and icons are trademarks and are not covered by those licenses: see [assets/brand/LICENSE-brand.txt](assets/brand/LICENSE-brand.txt). Third-party files are listed in [ATTRIBUTION.md](ATTRIBUTION.md).

## What the fork changes

- Name, icons and brand: Videobyte and Fortibyte instead of FilmCraft and ArtCraft. The About dialog and `NOTICE` credit the original app.
- Videobyte checks for new versions at startup, at most once every 24 hours, and shows a notice when one is available. "Download" asks Fortibyte Studio to download the new version. Fortibyte Studio waits until Videobyte is closed, installs the update and opens the app again. If the app is not in a folder next to Fortibyte Studio, "Download" opens the GitHub release page.
- Use "Help" > "Check for Updates…" to check immediately. The command reports the result even if the app is up to date or the check fails. Clear "Check for updates when Videobyte starts" right below the command in the "Help" menu. This setting takes effect the next time the app starts.
- The "Check for updates" setting of Fortibyte Studio, `FORTIBYTE_NO_UPDATE_CHECK` and `{"enabled": false}` in `Fortibyte/update-check.json` in the user configuration folder turn off all checks of Videobyte.
- Links to storytold's website and community are removed.
- Internal crate, module and identifier names stay as upstream.
- The tests were aligned to the new names with the same renaming as the code.
- The "Help" menu drops links to the community, the ArtCraft site, the app page, the source repository and issue reporting. It also drops the upstream `F1` guide. The header drops the community button. The start screen drops ArtCraft branding and community links.
- The "Help" button in settings opens [docs/project-files.md](docs/project-files.md) in the fork repository. The About dialog says "Part of the Fortibyte family".
- The app downloads the Whisper transcription model, the Kokoro voice model and the CMU pronunciation dictionary only on request, from their original third-party sources with pinned SHA-256 hashes.
- OMF and AAF files retain the FilmCraft property names for compatibility.
- The interface is in English and fourteen other languages, including Italian. The translations use the fork's names.

Features and file formats are the work of the FilmCraft contributors. The original README, unchanged, is in [README.upstream.md](README.upstream.md). The other documents in this folder come from the original project: in places they still describe its release process, links and services, which the fork does not use.

## Build

Fortibyte builds and tests the suite on Windows with Rust 1.100.0. From this folder:

```
cargo build --release -p filmcraft
```

The program is `target/release/filmcraft.exe`. The dependencies of Videobyte on craft-libs point to rebranded copies in the sibling folders `../craft-libs@33fb95c7/`, `../craft-libs@a4db7995/`. To build Videobyte, Cargo fetches `storytold/egui` and `storytold/winit` from GitHub.

Tests: `cargo test --workspace`. Tests of features the fork turns off fail by design.

## Issues

Problems with the Fortibyte build: [https://github.com/HariSeldon343/fortibyte-suite/issues](https://github.com/HariSeldon343/fortibyte-suite/issues). A problem that also happens in FilmCraft belongs upstream, in [storytold/filmcraft](https://github.com/storytold/filmcraft).
