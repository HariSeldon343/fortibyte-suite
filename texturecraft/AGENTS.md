# Agent guide: Texturebyte

Texturebyte is the Fortibyte fork of TextureCraft. Read this file first, then the upstream guide in [AGENTS.upstream.md](AGENTS.upstream.md). The upstream guide was written for the original app by the ArtCraft Team: its rules on code, tests and safety still apply. Its names, links, release steps and brand paths refer to the original project.

## Fork rules

- Text the user sees says Texturebyte and Fortibyte, never TextureCraft, ArtCraft or storytold, except where it credits the original app: the About dialog, `NOTICE` and `ATTRIBUTION.md`.
- Internal crate, module and identifier names stay as upstream.
- Brand files are in `assets/brand/`, with their terms in `assets/brand/LICENSE-brand.txt`, and app icons are in `assets/app-icon/`. The fork has no `docs/brand/` folder.
- Automatic updates stay off. Do not add network calls to storytold's services.
- Every file the fork adds or replaces has a row in the "Fortibyte fork" section of `ATTRIBUTION.md`.
- Build with `cargo build --release -p texturecraft` and test with `cargo test --workspace`.
