# Agent guide: Fortibyte Studio

Fortibyte Studio is the Fortibyte fork of ArtCraft Launcher. Read this file first, then the upstream guide in [AGENTS.upstream.md](AGENTS.upstream.md). The upstream guide was written for the original app by the ArtCraft Team: its rules on code, tests and safety still apply. Its names, links, release steps and brand paths refer to the original project.

## Fork rules

- Text the user sees says Fortibyte Studio and Fortibyte, never ArtCraft Launcher, ArtCraft or storytold, except where it credits the original app: the About dialog, `NOTICE` and `ATTRIBUTION.md`.
- Internal crate, module and identifier names stay as upstream.
- Brand files are in `assets/brand/`, with their terms in `assets/brand/LICENSE-brand.txt`, and app icons are in `assets/app-icon/`. The fork has no `docs/brand/` folder.
- Automatic updates stay off. Do not add network calls to storytold's services.
- Every file the fork adds or replaces has a row in the "Fortibyte fork" section of `ATTRIBUTION.md`.
- The catalog is local: the seven Fortibyte apps in `crates/core/assets/local-catalog.rs`. New interface text goes through `tl!` and into every catalog in `crates/ui-egui/src/i18n/`, Italian included.
- Build with `cargo build --release -p artcraft-launcher` and test with `cargo test --workspace`.
