# Paginabyte

Paginabyte 0.22.1 is the desktop publishing app of the [Fortibyte suite](../README.md). It is a rebranded fork of [DesignCraft](https://github.com/storytold/designcraft) 0.22.0 by the ArtCraft Team.

The code is free software under the MIT license or the Apache License 2.0, at your option. See [LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE) and [NOTICE](NOTICE). The Fortibyte name, logo and icons are trademarks and are not covered by those licenses: see [assets/brand/LICENSE-brand.txt](assets/brand/LICENSE-brand.txt). Third-party files are listed in [ASSETS.md](ASSETS.md).

## What the fork changes

- Name, icons and brand: Paginabyte and Fortibyte instead of DesignCraft and ArtCraft. The About dialog and `NOTICE` credit the original app.
- Paginabyte checks for new versions at startup, at most once every 24 hours, and shows a notice when one is available. "Download" asks Fortibyte Studio to download the new version. Fortibyte Studio waits until Paginabyte is closed, installs the update and opens the app again. If the app is not in a folder next to Fortibyte Studio, "Download" opens the GitHub release page.
- Use "Help" > "Check for Updates…" to check immediately. The command reports the result even if the app is up to date or the check fails. Clear "Check for updates when Paginabyte starts" right below the command in the "Help" menu. This setting takes effect the next time the app starts.
- The "Check for updates" setting of Fortibyte Studio, `FORTIBYTE_NO_UPDATE_CHECK` and `{"enabled": false}` in `Fortibyte/update-check.json` in the user configuration folder turn off all checks of Paginabyte.
- Links to storytold's website and community are removed.
- Internal crate, module and identifier names stay as upstream.
- The tests were aligned to the new names with the same renaming as the code.
- The top bar drops the community button, and the start screen drops the community card. The "Help" menu drops links to the community, app page, source repository, issue reporting and ArtCraft site.
- The command-line `links` command returns no links, and the MCP server omits the community listing.
- The graphics card error points to this folder's [README.upstream.md](README.upstream.md) in the fork repository.
- The interface is in English and thirteen other languages, including Italian. The translations use the fork's names.

Features and file formats are the work of the DesignCraft contributors. The original README, unchanged, is in [README.upstream.md](README.upstream.md). The other documents in this folder come from the original project: in places they still describe its release process, links and services, which the fork does not use.

## Build

Fortibyte builds and tests the suite on Windows with Rust 1.100.0. From this folder:

```
cargo build --release -p designcraft
```

The program is `target/release/designcraft.exe`. The dependencies of Paginabyte on craft-libs point to rebranded copies in the sibling folder `../craft-libs@33be3562/`. To build Paginabyte, Cargo fetches `storytold/egui` and `storytold/winit` from GitHub.

Tests: `cargo test --workspace`. Tests of features the fork turns off fail by design.

## Issues

Problems with the Fortibyte build: [https://github.com/HariSeldon343/fortibyte-suite/issues](https://github.com/HariSeldon343/fortibyte-suite/issues). A problem that also happens in DesignCraft belongs upstream, in [storytold/designcraft](https://github.com/storytold/designcraft).
