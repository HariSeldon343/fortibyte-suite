# Animabyte

Animabyte 0.3.1 is the 2D animation app of the [Fortibyte suite](../README.md). It is a rebranded fork of [AniCraft](https://github.com/storytold/anicraft) 0.3.0 by the ArtCraft Team.

The code is free software under the MIT license or the Apache License 2.0, at your option. See [LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE) and [NOTICE](NOTICE). The Fortibyte name, logo and icons are trademarks and are not covered by those licenses: see [assets/brand/LICENSE-brand.txt](assets/brand/LICENSE-brand.txt). Third-party files are listed in [ATTRIBUTION.md](ATTRIBUTION.md).

## What the fork changes

- Name, icons and brand: Animabyte and Fortibyte instead of AniCraft and ArtCraft. The About dialog and `NOTICE` credit the original app.
- Animabyte checks for new versions at startup, at most once every 24 hours, and shows a notice when one is available. "Download" asks Fortibyte Studio to download the new version. Fortibyte Studio waits until Animabyte is closed, installs the update and opens the app again. If the app is not in a folder next to Fortibyte Studio, "Download" opens the GitHub release page.
- Use "Help" > "Check for Updates…" to check immediately. The command reports the result even if the app is up to date or the check fails. Clear "Check for updates when Animabyte starts" right below the command in the "Help" menu. This setting takes effect the next time the app starts.
- The "Check for updates" setting of Fortibyte Studio, `FORTIBYTE_NO_UPDATE_CHECK` and `{"enabled": false}` in `Fortibyte/update-check.json` in the user configuration folder turn off all checks of Animabyte.
- Links to storytold's website and community are removed.
- Internal crate, module and identifier names stay as upstream.
- The tests were aligned to the new names with the same renaming as the code.
- The built-in guide in `docs/guide/` uses the fork's names. Links to storytold's GitHub pages appear as plain text.
- The suite build uses an English interface. To include translations, build with `CRAFT_I18N_DIR`. The translations use the fork's names listed in `fortibyte-names.tsv`.

Features and file formats are the work of the AniCraft contributors. The original README, unchanged, is in [README.upstream.md](README.upstream.md). The other documents in this folder come from the original project: in places they still describe its release process, links and services, which the fork does not use.

## Build

Fortibyte builds and tests the suite on Windows with Rust 1.100.0. From this folder:

```
cargo build --release -p anicraft
```

The program is `target/release/anicraft.exe`. The dependencies of Animabyte on craft-libs point to rebranded copies in the sibling folders `../craft-libs@08da5e14/`, `../craft-libs@0c144b7d/`, `../craft-libs@55b1d7f3/`, `../craft-libs@6ac2a6a3/`, `../craft-libs@83cb1133/`, `../craft-libs@b67b9f90/`, `../craft-libs@d20a8248/`, `../craft-libs@de97c35f/`, `../craft-libs@e2bf53f2/`, `../craft-libs@f0f4758c/`, `../craft-libs@fd91be74/`.

Tests: `cargo test --workspace`. Tests of features the fork turns off fail by design.

## Issues

Problems with the Fortibyte build: [https://github.com/HariSeldon343/fortibyte-suite/issues](https://github.com/HariSeldon343/fortibyte-suite/issues). A problem that also happens in AniCraft belongs upstream, in [storytold/anicraft](https://github.com/storytold/anicraft).
