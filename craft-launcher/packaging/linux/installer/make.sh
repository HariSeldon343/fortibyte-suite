#!/bin/sh
# Builds the Linux installer of Fortibyte Studio from its release archive:
#   make.sh <fortibyte-studio-<version>-linux-x64.tar.gz> <version> <folder>
set -eu
here=$(cd "$(dirname "$0")" && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir "$work/p"
tar -xzf "$1" -C "$work/p" --no-same-owner
chmod 755 "$work/p/fortibyte-studio"
install -m 755 "$here/uninstall.sh" "$work/p/uninstall.sh"
for f in "$here"/../../../assets/app-icon/hicolor/*/apps/it.fortibyte.fortibyte-studio.*; do
    size=$(basename "$(dirname "$(dirname "$f")")")
    install -D -m 644 "$f" "$work/p/icons/hicolor/$size/apps/$(basename "$f")"
done
out=$3/fortibyte-studio-$2-linux-x64-setup.run
sed "s/@VERSION@/$2/g" "$here/install.sh" > "$out"
tar -C "$work/p" --owner=0 --group=0 --sort=name -czf - . >> "$out"
chmod 755 "$out"
echo "$out"
