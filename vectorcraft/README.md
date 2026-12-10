# Vettorbyte

Vettorbyte 0.25.3 is the vector graphics app of the [Fortibyte suite](../README.md). It is a rebranded fork of [VectorCraft](https://github.com/storytold/vectorcraft) 0.25.2 by the ArtCraft Team.

The code is free software under the MIT license or the Apache License 2.0, at your option. See [LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE) and [NOTICE](NOTICE). The Fortibyte name, logo and icons are trademarks and are not covered by those licenses: see [assets/brand/LICENSE-brand.txt](assets/brand/LICENSE-brand.txt). Third-party files are listed in [ATTRIBUTION.md](ATTRIBUTION.md).

## What the fork changes

- Name, icons and brand: Vettorbyte and Fortibyte instead of VectorCraft and ArtCraft. The About dialog and `NOTICE` credit the original app.
- Vettorbyte checks for new versions at startup, at most once every 24 hours, and shows a notice when one is available. "Download" asks Fortibyte Studio to download the new version. Fortibyte Studio waits until Vettorbyte is closed, installs the update and opens the app again. If the app is not in a folder next to Fortibyte Studio, "Download" opens the GitHub release page.
- Use "Help" > "Check for Updates…" to check immediately. The command reports the result even if the app is up to date or the check fails. Clear "Check for updates when Vettorbyte starts" right below the command in the "Help" menu. This setting takes effect the next time the app starts.
- The "Check for updates" setting of Fortibyte Studio, `FORTIBYTE_NO_UPDATE_CHECK` and `{"enabled": false}` in `Fortibyte/update-check.json` in the user configuration folder turn off all checks of Vettorbyte.
- Links to storytold's website and community are removed.
- Internal crate, module and identifier names stay as upstream.
- The tests were aligned to the new names with the same renaming as the code.
- The "Help" menu drops links to the community, website, app page and source repository. The toolbar drops the community button. The start screen drops its "Community" section and links.
- On Windows, the app uses the credential store key `it.fortibyte.vettorbyte.plugin-grants` to keep its plug-in permissions separate from VectorCraft's.
- Built-in CMYK profiles use the fork's names. Vettorbyte also recognizes the profile names in VectorCraft documents.
- The TIFF `Software` tag and the PDF and EPS `Creator` and `Producer` entries say "Vettorbyte". For compatibility, native EPS data markers, AI symbol keys, the native format generator and TIFF and PNG plate and crop markers retain their upstream values.
- In `Cargo.toml`, the local craft-libs copies use `incremental = false` to prevent a stack overflow in the `import_fuzz` tests.
- The interface is in English and twenty-five other languages, including Italian. The translations use the fork's names.

Features and file formats are the work of the VectorCraft contributors. The original README, unchanged, is in [README.upstream.md](README.upstream.md). The other documents in this folder come from the original project: in places they still describe its release process, links and services, which the fork does not use.

## Build

Fortibyte builds and tests the suite on Windows with Rust 1.100.0. From this folder:

```
cargo build --release -p vectorcraft
```

The program is `target/release/vectorcraft.exe`. The dependencies of Vettorbyte on craft-libs point to rebranded copies in the sibling folder `../craft-libs@052344f6/`. To build Vettorbyte, Cargo fetches `storytold/egui` and `storytold/winit` from GitHub.

Tests: `cargo test --workspace`. Tests of features the fork turns off fail by design.

## Issues

Problems with the Fortibyte build: [https://github.com/HariSeldon343/fortibyte-suite/issues](https://github.com/HariSeldon343/fortibyte-suite/issues). A problem that also happens in VectorCraft belongs upstream, in [storytold/vectorcraft](https://github.com/storytold/vectorcraft).
