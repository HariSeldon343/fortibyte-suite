# Attribution

Every non-code asset in this repository, with its author, source and license. ArtCraft
Launcher's own code and original assets are MIT OR Apache-2.0 (see [`LICENSE-MIT`](LICENSE-MIT),
[`LICENSE-APACHE`](LICENSE-APACHE) and [`NOTICE`](NOTICE)). When you add an asset, add a row here
in the same change; third-party assets must be permissively licensed and keep their license file
next to them.

## Bundled in the app

| Path | Title | Author | Source | License |
|---|---|---|---|---|
| `packaging/macos/dmg/` (all files) | macOS DMG window background and layout | ArtCraft Launcher contributors, with the ArtCraft mark | Original work, see [`packaging/macos/dmg/README.md`](packaging/macos/dmg/README.md); the mark is `assets/brand/neutral/mark-black.svg`, linked from `background.svg` and rendered unmodified into `background.tiff` | MIT OR Apache-2.0, like the code; the ArtCraft mark in it stays an ArtCraft trademark ([`docs/brand/LICENSE-brand.txt`](docs/brand/LICENSE-brand.txt)). The TIFF carries LittleCMS's built-in sRGB profile ("No copyright, use freely") |
| `assets/social/linkedin.svg` | LinkedIn logo, linking to ArtCraft's company page | Fonticons, Inc. ([Font Awesome Free](https://fontawesome.com) 6.7.2) | Font Awesome Free `svgs/brands/linkedin.svg`; white fill and a square view box, see [`assets/social/README.md`](assets/social/README.md) | CC BY 4.0. The logo is a trademark of LinkedIn Corporation. |
| `assets/social/x.svg`, `youtube.svg`, `tiktok.svg`, `instagram.svg`, `discord.svg` | X, YouTube, TikTok, Instagram and Discord logos, linking to ArtCraft's accounts | [Simple Icons](https://simpleicons.org/) contributors | Simple Icons, `fill` set to white for tinting; see [`assets/social/README.md`](assets/social/README.md) | CC0 1.0. The logos are trademarks of X Corp., Google LLC, TikTok / ByteDance, Meta Platforms, Inc. and Discord Inc. |
| `assets/social/github.svg`, `assets/social/globe.svg` | GitHub logo (linking to ArtCraft's GitHub) and a globe (linking to ArtCraft's website) | [Simple Icons](https://simpleicons.org/) contributors; [Lucide](https://lucide.dev) contributors | Simple Icons `github.svg` and Lucide `globe.svg` (lucide-static 0.468.0), white for tinting; see [`assets/social/README.md`](assets/social/README.md) | CC0 1.0 (GitHub logo; a trademark of GitHub, Inc.); ISC (globe) |
| `assets/ui-icons/settings.svg`, `assets/ui-icons/bell.svg` | Settings gear and announcements bell in the window header | [Lucide](https://lucide.dev) contributors (portions from Feather, Cole Bemis) | Lucide `settings.svg` and `bell.svg` (lucide-static 0.468.0), white for tinting; see [`assets/ui-icons/README.md`](assets/ui-icons/README.md) | ISC (portions MIT) |
| `docs/screenshots/artcraft-launcher-grid.png`, `artcraft-launcher-table.png` | Screenshots of ArtCraft Launcher (macOS: grid view in dark theme, table view in light theme), used in the README | ArtCraft Launcher contributors | Captured from the app | MIT OR Apache-2.0 for the screenshot itself; the ArtCraft logo in it stays an ArtCraft trademark ([`docs/brand/LICENSE-brand.txt`](docs/brand/LICENSE-brand.txt)) and the app icons in it keep their own licenses (above) |
| (not bundled) the pictures on each app's details page | Screenshots of the Craft Apps, fetched when a page is opened and kept in the launcher's cache folder | The apps' contributors | [storytold/craft-launcher-assets](https://github.com/storytold/craft-launcher-assets), pinned to a tag (`SCREENSHOTS_REV` in `crates/core/src/details.rs`); each picture's source and license are listed in that repository's `ATTRIBUTION.md` | Each app's own license for the interface (MIT OR Apache-2.0); the work shown in them is public domain or made in the app, as that file says |
| `assets/fonts/Inter-Variable.ttf` | Inter 4.001, variable (body text) | The Inter Project Authors (Rasmus Andersson) | Google Fonts, <https://github.com/google/fonts/tree/main/ofl/inter> (`Inter[opsz,wght].ttf`, renamed) | SIL OFL 1.1, [`assets/fonts/OFL-Inter.txt`](assets/fonts/OFL-Inter.txt) |
| `assets/fonts/Archivo-Variable.ttf` | Archivo 2.001, variable (headings and app names) | The Archivo Project Authors (Omnibus-Type) | Google Fonts, <https://github.com/google/fonts/tree/main/ofl/archivo> (`Archivo[wdth,wght].ttf`, renamed) | SIL OFL 1.1, [`assets/fonts/OFL-Archivo.txt`](assets/fonts/OFL-Archivo.txt) |
| `assets/fonts/GeistMono-Variable.ttf` | Geist Mono 1.701, variable (labels and buttons) | The Geist Project Authors (Vercel) | Google Fonts, <https://github.com/google/fonts/tree/main/ofl/geistmono> (`GeistMono[wght].ttf`, renamed) | SIL OFL 1.1, [`assets/fonts/OFL-GeistMono.txt`](assets/fonts/OFL-GeistMono.txt) |
| (dependency) `epaint_default_fonts/fonts/NotoEmoji-Regular.ttf` | Noto Emoji Regular, monochrome emoji fallback for arbitrary release-note, feed and alert text | The Noto Project Authors (Google) | Bundled transitively by `egui 0.37`'s `monochrome_emoji_fonts` feature from `epaint_default_fonts`; <https://github.com/storytold/egui/tree/6d518fc799681571963842f95b55a6b68431b15a/crates/epaint_default_fonts/fonts> | SIL OFL 1.1, `epaint_default_fonts/fonts/OFL.txt`; see also the dependency `README` and egui `README.md` |
| (dependency) `epaint_default_fonts/fonts/emoji-icon-font.ttf` | emoji-icon-font, monochrome symbol/emoji fallback | John Slegers | Bundled transitively by `egui 0.37`'s `monochrome_emoji_fonts` feature from `epaint_default_fonts`; <https://github.com/jslegers/emoji-icon-font> | MIT, Copyright (c) 2014 John Slegers, `epaint_default_fonts/fonts/emoji-icon-font-mit-license.txt` |
| (dependency) `epaint_default_fonts/fonts/egui-icons.ttf` | egui-icons, five-glyph subset of emoji-icon-font | John Slegers | [egui 6d518fc7](https://github.com/storytold/egui/tree/6d518fc799681571963842f95b55a6b68431b15a/crates/epaint_default_fonts/fonts); included by default_fonts independently of monochrome_emoji_fonts | MIT, Copyright (c) 2014 John Slegers; full upstream text in `NOTICE` |
| (dependency) `epaint_default_fonts/fonts/Ubuntu-Light.ttf` | Ubuntu Light, default font fallback | Canonical Ltd. | [Pinned egui source](https://github.com/storytold/egui/tree/6d518fc799681571963842f95b55a6b68431b15a/crates/epaint_default_fonts/fonts) | Ubuntu Font Licence 1.0; full upstream text and copyright in `NOTICE` |
| (dependency) `epaint_default_fonts/fonts/Hack-Regular.ttf` | Hack Regular, default monospace fallback | Source Foundry Authors; Bitstream Inc.; DejaVu contributors | [Pinned egui source](https://github.com/storytold/egui/tree/6d518fc799681571963842f95b55a6b68431b15a/crates/epaint_default_fonts/fonts) | MIT and Bitstream Vera License; DejaVu work public domain; full upstream notices in `NOTICE` |

### Craft App Suite icons

The launcher shows each app with a Fortibyte icon from `assets/app-icons-fortibyte/`, listed in the
Fortibyte fork section below. The original app icons of the ArtCraft Team are not included in the fork.
`assets/nightly-icons/` holds plain grey placeholders, also listed below.

## Documentation and README

| Path | Title | Author | Source | License |
|---|---|---|---|---|
| README app icons (linked, not copied) | Each Craft app's 64 px icon | ArtCraft Team and each app's contributors | `raw.githubusercontent.com/storytold/<app>/main/assets/app-icon/hicolor/64x64/apps/ai.storyteller.<app>.png` | MIT OR Apache-2.0 (each app's license) |

## Hosted catalog verification

| Path                                                 | Title                                     | Author        | Source                                               | License           |
| ---------------------------------------------------- | ----------------------------------------- | ------------- | ---------------------------------------------------- | ----------------- |
| `crates/core/assets/launcher-catalog-public-key.pem` | Launcher catalog Ed25519 verification key | ArtCraft Team | Maintainer-supplied website catalog signing keypair  | MIT OR Apache-2.0 |
| `crates/core/catalog.toml`                           | Bundled launcher catalog                  | ArtCraft Team | `storytold/artcraft-services` PR #205                | MIT OR Apache-2.0 |
| `crates/core/tests/fixtures/hosted-catalog.toml.sig` | Detached catalog signature test fixture   | ArtCraft Team | Signature of the bundled catalog with its pinned key | MIT OR Apache-2.0 |

## Linux release signing key

| Path | Title | Author | Source | License |
|---|---|---|---|---|
| `crates/native/assets/linux-release-signing-key.asc` | ArtCraft Linux Release Signing Key (public part only; primary 2B76741B414AAD6CD33E631213A005C0B9D7C3ED) | ArtCraft Team | Handed over by Infra, who hold the key, on 2026-11-23; independently the `GPGKey` of getartcraft.com's artcraft-oci.flatpakrepo (the copy published with PhotoCraft releases is vouched for only by its own signature) | MIT OR Apache-2.0 |
| `crates/native/tests/fixtures/linux-release-signed/SHA256SUMS.txt`, `SHA256SUMS.txt.asc` | Real signed release file and its detached signature, test fixture | ArtCraft Team and PhotoCraft contributors | Exact `SHA256SUMS.txt` and `SHA256SUMS.txt.asc` of the PhotoCraft v0.23.1 release, signed by the key above in the stable release workflow | MIT OR Apache-2.0 (PhotoCraft's license) |

## External native signing test fixture (not bundled)

| Manifest | Title | Author | Source and version | License and acquisition |
|---|---|---|---|---|
| `crates/native/tests/fixtures/windows-signed-reference.json` | Signed `pwsh.exe` read-only native-verification reference | Microsoft Corporation | Official PowerShell v7.7.0 `PowerShell-7.7.0-win-x64.zip`, exact URL/archive and root-entry hashes in the manifest | MIT, upstream versioned `LICENSE.txt`; provision externally from the original release, hash before extraction, keep upstream notices alongside it. No binary is vendored, executed, bundled or installed by the test. |

## Reviewed Nightly supply table (not bundled)

| Path | Title | Author | Source | License |
|---|---|---|---|---|
| `crates/native/tests/fixtures/nightly-apps.json` | Nightly app registry table (`craft-nightly-registry/v1`): each app's targets, asset patterns, isolation identities and entrypoints | ArtCraft Team | [`storytold/craft-common-actions`](https://github.com/storytold/craft-common-actions) `nightly-apps.json` at commit `2b4eb3d9` (registry win/mac targets), copied verbatim (`crates/native/src/nightly_profile.rs` holds the hand-reviewed copy that actually admits downloads) | MIT OR Apache-2.0 |

## Native filesystem dependency

| Dependency | Author | Source and version | License |
|---|---|---|---|
| `rustix` | The rustix project developers | <https://github.com/bytecodealliance/rustix>, 1.1.5 (already locked; now directly used for Nightly held-directory operations) | MIT, selected from upstream's offered license alternatives; permission notice in `NOTICE` |

## Fortibyte fork

The entries below list the files added, replaced or modified in Fortibyte Studio as part of the Fortibyte
fork. Each entry describes the version of the file supplied with Fortibyte Studio. Where a path also appears
in the entries above, those entries still apply to any upstream material that remains in the file.

| File | Author | Source | Licence |
|---|---|---|---|
| `assets/app-icon/LEGGIMI.txt` | Fortibyte fork | licence and description text | see the file |
| `assets/app-icon/LICENSE.txt` | Fortibyte fork | licence and description text | see the file |
| `assets/app-icon/README.md` | Fortibyte fork | licence and description text | see the file |
| `assets/app-icon/artcraft-launcher-1024.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/artcraft-launcher.icns` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/artcraft-launcher.ico` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/artcraft-launcher.svg` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/128x128/apps/ai.storyteller.artcraft-launcher.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/128x128/apps/it.fortibyte.fortibyte-studio.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/16x16/apps/ai.storyteller.artcraft-launcher.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/16x16/apps/it.fortibyte.fortibyte-studio.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/24x24/apps/ai.storyteller.artcraft-launcher.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/24x24/apps/it.fortibyte.fortibyte-studio.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/256x256/apps/ai.storyteller.artcraft-launcher.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/256x256/apps/it.fortibyte.fortibyte-studio.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/32x32/apps/ai.storyteller.artcraft-launcher.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/32x32/apps/it.fortibyte.fortibyte-studio.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/48x48/apps/ai.storyteller.artcraft-launcher.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/48x48/apps/it.fortibyte.fortibyte-studio.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/512x512/apps/ai.storyteller.artcraft-launcher.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/512x512/apps/it.fortibyte.fortibyte-studio.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/64x64/apps/ai.storyteller.artcraft-launcher.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/64x64/apps/it.fortibyte.fortibyte-studio.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/scalable/apps/ai.storyteller.artcraft-launcher.svg` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icon/hicolor/scalable/apps/it.fortibyte.fortibyte-studio.svg` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icons-fortibyte/anicraft.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icons-fortibyte/artcraft.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icons-fortibyte/cadcraft.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icons-fortibyte/craft-anything.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icons-fortibyte/deckcraft.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icons-fortibyte/designcraft.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icons-fortibyte/effectcraft.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icons-fortibyte/figcraft.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icons-fortibyte/filmcraft.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icons-fortibyte/gridcraft.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icons-fortibyte/lightcraft.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icons-fortibyte/materialcraft.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icons-fortibyte/pdfcraft.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icons-fortibyte/photocraft.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icons-fortibyte/soundcraft.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icons-fortibyte/stencilcraft.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icons-fortibyte/texturecraft.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icons-fortibyte/vectorcraft.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/app-icons-fortibyte/wordcraft.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/brand/LICENSE-brand.txt` | Fortibyte fork | licence and description text | see the file |
| `assets/brand/fortibyte-logo.svg` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/brand/fortibyte-wordmark-white.svg` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/brand/fortibyte-wordmark.svg` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/brand/neutral/logo-white.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/brand/neutral/logo-white.svg` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/brand/neutral/logo.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/brand/neutral/logo.svg` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/brand/neutral/mark-64.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/brand/neutral/mark-black-44.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/brand/neutral/mark-black.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/brand/neutral/mark-black.svg` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/brand/neutral/mark.png` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `assets/brand/neutral/mark.svg` | Fortibyte | Fortibyte artwork made for this fork | Any Fortibyte Marks in this file are subject to the terms in assets/brand/LICENSE-brand.txt. |
| `docs/screenshots/fortibyte-studio-it.png` | Fortibyte fork | screenshot of Fortibyte Studio in Italian, used in the README | MIT OR Apache-2.0 |
| `assets/nightly-icons/anicraft.png` | Fortibyte fork | generated plain grey placeholder, not a mark | MIT OR Apache-2.0 |
| `assets/nightly-icons/artcraft-launcher.png` | Fortibyte fork | generated plain grey placeholder, not a mark | MIT OR Apache-2.0 |
| `assets/nightly-icons/cadcraft.png` | Fortibyte fork | generated plain grey placeholder, not a mark | MIT OR Apache-2.0 |
| `assets/nightly-icons/craft-anything.png` | Fortibyte fork | generated plain grey placeholder, not a mark | MIT OR Apache-2.0 |
| `assets/nightly-icons/deckcraft.png` | Fortibyte fork | generated plain grey placeholder, not a mark | MIT OR Apache-2.0 |
| `assets/nightly-icons/designcraft.png` | Fortibyte fork | generated plain grey placeholder, not a mark | MIT OR Apache-2.0 |
| `assets/nightly-icons/effectcraft.png` | Fortibyte fork | generated plain grey placeholder, not a mark | MIT OR Apache-2.0 |
| `assets/nightly-icons/figcraft.png` | Fortibyte fork | generated plain grey placeholder, not a mark | MIT OR Apache-2.0 |
| `assets/nightly-icons/filmcraft.png` | Fortibyte fork | generated plain grey placeholder, not a mark | MIT OR Apache-2.0 |
| `assets/nightly-icons/gridcraft.png` | Fortibyte fork | generated plain grey placeholder, not a mark | MIT OR Apache-2.0 |
| `assets/nightly-icons/lightcraft.png` | Fortibyte fork | generated plain grey placeholder, not a mark | MIT OR Apache-2.0 |
| `assets/nightly-icons/materialcraft.png` | Fortibyte fork | generated plain grey placeholder, not a mark | MIT OR Apache-2.0 |
| `assets/nightly-icons/pdfcraft.png` | Fortibyte fork | generated plain grey placeholder, not a mark | MIT OR Apache-2.0 |
| `assets/nightly-icons/photocraft.png` | Fortibyte fork | generated plain grey placeholder, not a mark | MIT OR Apache-2.0 |
| `assets/nightly-icons/soundcraft.png` | Fortibyte fork | generated plain grey placeholder, not a mark | MIT OR Apache-2.0 |
| `assets/nightly-icons/texturecraft.png` | Fortibyte fork | generated plain grey placeholder, not a mark | MIT OR Apache-2.0 |
| `assets/nightly-icons/vectorcraft.png` | Fortibyte fork | generated plain grey placeholder, not a mark | MIT OR Apache-2.0 |
| `assets/nightly-icons/wordcraft.png` | Fortibyte fork | generated plain grey placeholder, not a mark | MIT OR Apache-2.0 |
| `packaging/macos/dmg/background.svg` | Fortibyte fork | generated plain grey placeholder, not a mark | MIT OR Apache-2.0 |
| `packaging/macos/dmg/background.tiff` | Fortibyte fork | generated plain grey placeholder, not a mark | MIT OR Apache-2.0 |
