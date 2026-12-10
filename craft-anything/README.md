# Radiobyte

Radiobyte 0.6.2 is the software inspection and rebuilding app of the [Fortibyte suite](../README.md). It is a rebranded fork of [Craft Anything](https://github.com/storytold/craft-anything) 0.6.1 by the ArtCraft Team.

The code is free software under the MIT license or the Apache License 2.0, at your option. See [LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE) and [NOTICE](NOTICE). The Fortibyte name, logo and icons are trademarks and are not covered by those licenses: see [assets/brand/LICENSE-brand.txt](assets/brand/LICENSE-brand.txt). Third-party files are listed in [ATTRIBUTION.md](ATTRIBUTION.md).

## What the fork changes

- Name, icons and brand: Radiobyte and Fortibyte instead of Craft Anything and ArtCraft. The About dialog and `NOTICE` credit the original app.
- Radiobyte checks for new versions at startup, at most once every 24 hours, and shows a notice when one is available. "Download" asks Fortibyte Studio to download the new version. Fortibyte Studio waits until Radiobyte is closed, installs the update and opens the app again. If the app is not in a folder next to Fortibyte Studio, "Download" opens the GitHub release page.
- Use "Help" > "Check for Updates…" to check immediately. The command reports the result even if the app is up to date or the check fails. Clear "Check for updates when Radiobyte starts" right below the command in the "Help" menu. This setting takes effect the next time the app starts.
- The "Check for updates" setting of Fortibyte Studio, `FORTIBYTE_NO_UPDATE_CHECK` and `{"enabled": false}` in `Fortibyte/update-check.json` in the user configuration folder turn off all checks of Radiobyte.
- Links to storytold's website and community are removed.
- Internal crate, module and identifier names stay as upstream.
- The tests were aligned to the new names with the same renaming as the code.
- In "Help", "About Radiobyte" opens the dialog with the app's origin, `NOTICE` and the licenses.
- When Radiobyte uses OpenRouter, it identifies itself with the Fortibyte suite repository.
- As in Craft Anything, the interface is available in Italian and other languages.

Features and file formats are the work of the Craft Anything contributors. The original README, unchanged, is in [README.upstream.md](README.upstream.md). The other documents in this folder come from the original project: in places they still describe its release process, links and services, which the fork does not use.

## Before you use it

Radiobyte ships without a coding agent or API keys. Install Claude Code separately to build projects. Supply any API keys required by the provider. Support for builds with API keys or other agents is partial. At startup, Radiobyte looks for AI services only at `127.0.0.1`.

Use Radiobyte only on software you own or have permission to examine. The app does not bypass DRM, logins or anti-cheat. The agent is instructed to leave logos, photos and text out unless the user confirms ownership or permission.

When the coding agent installs project dependencies, the commands run on your computer, and packages can execute code during installation. Radiobyte asks before running a new type of command in the project. Choosing "always allow" for npm lets later npm commands run without asking. Choose it only for projects whose dependencies you trust. To install npm packages without running their install scripts, use `npm install --ignore-scripts`.

## Build

Fortibyte builds and tests the suite on Windows with Rust 1.100.0. From this folder:

```
cargo build --release -p craft-anything
```

The program is `target/release/craft-anything.exe`. The dependencies of Radiobyte on craft-libs point to rebranded copies in the sibling folder `../craft-libs@6ac2a6a3/`.

Tests: `cargo test --workspace`. Tests of features the fork turns off fail by design.

## Issues

Problems with the Fortibyte build: [https://github.com/HariSeldon343/fortibyte-suite/issues](https://github.com/HariSeldon343/fortibyte-suite/issues). A problem that also happens in Craft Anything belongs upstream, in [storytold/craft-anything](https://github.com/storytold/craft-anything).
