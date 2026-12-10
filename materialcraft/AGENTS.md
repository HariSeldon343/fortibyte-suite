# Agent guide: Materiabyte

Materiabyte is the Fortibyte fork of MaterialCraft. Read this file first, then the upstream guide in [AGENTS.upstream.md](AGENTS.upstream.md). The upstream guide was written for the original app by the ArtCraft Team: its rules on code, tests and safety still apply. Its names, links, release steps and brand paths refer to the original project.

## Fork rules

- Text the user sees says Materiabyte and Fortibyte, never MaterialCraft, ArtCraft or storytold, except where it credits the original app: the About dialog, `NOTICE` and `ATTRIBUTION.md`.
- Internal crate, module and identifier names stay as upstream.
- Brand files are in `assets/brand/`, with their terms in `assets/brand/LICENSE-brand.txt`, and app icons are in `assets/app-icon/`. The fork has no `docs/brand/` folder.
- Update checks use the `fortibyte-update` crate, in `fortibyte-update/` at the repository root and in `fotobyte-workspace/fortibyte-update/` for Fotobyte. Fetch the production catalog only from `https://raw.githubusercontent.com/HariSeldon343/fortibyte-suite/main/catalog/fortibyte-catalog.json` over HTTPS without redirects. Check at startup at most once every 24 hours per app, honor the app's startup setting and keep the notice texts in English. Skip both the startup check and the check on request when `Fortibyte/update-check.json` in the user configuration folder contains `{"enabled": false}` or `FORTIBYTE_NO_UPDATE_CHECK` is set. "Download" starts the Fortibyte Studio beside the app's folder with `--update <app id>`, only when that folder holds the `.fortibyte-app` marker with the app's name. Otherwise it opens only pages under `https://github.com/HariSeldon343/fortibyte-suite/releases/` in the browser. The app itself does not download or install updates. For tests and development, `FORTIBYTE_CATALOG_URL` accepts only an `http://127.0.0.1:<port>/...` address or a local file. Do not add network calls to storytold's services.
- Every file the fork adds or replaces has a row in the "Fortibyte fork" section of `ATTRIBUTION.md`.
- Build with `cargo build --release -p materialcraft` and test with `cargo test --workspace`.
