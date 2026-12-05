#!/usr/bin/env bash
# Fortibyte fork: the app and tray icons in assets/app-icon/ are the Fortibyte icons, drawn from the
# Fortibyte shield outside this repository and committed as they are. They are trademarks, not
# MIT/Apache: assets/brand/LICENSE-brand.txt.
#
# Upstream, this script rendered the icons from the ArtCraft mark in docs/brand/, which the fork does
# not include. It stops here instead of recreating upstream's icons. `cargo xtask ico` and
# `cargo xtask icns` still pack square PNGs into .ico and .icns files.
#
#   packaging/icons.sh
set -euo pipefail
echo "packaging/icons.sh: the Fortibyte icons in assets/app-icon/ are committed as they are; nothing to regenerate." >&2
exit 1
