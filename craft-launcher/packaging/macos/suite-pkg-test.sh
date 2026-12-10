#!/bin/bash
# Installs the package for this account and checks it: suite-pkg-test.sh <package> <version>
# Run by the CI on a throwaway Mac; it leaves Fortibyte Studio installed.
set -euo pipefail
suite="$HOME/Applications/Fortibyte Suite"
app="$suite/Fortibyte Studio.app"
[ ! -e "$suite" ] || { echo "$suite is already there" >&2; exit 1; }
installer -pkg "$1" -target CurrentUserHomeDirectory
[ "$(/usr/libexec/PlistBuddy -c 'Print :CFBundleShortVersionString' "$app/Contents/Info.plist")" = "$2" ]
[ -O "$app" ] && [ -w "$suite" ]
codesign --verify --deep --strict "$app"
if xattr -r "$app" | grep -q com.apple.quarantine; then echo "quarantine mark" >&2; exit 1; fi
open "$app"
for _ in $(seq 1 30); do
    pid=$(pgrep -f "$app/Contents/MacOS/Fortibyte Studio" || true)
    [ -z "$pid" ] || break
    sleep 1
done
[ -n "${pid:-}" ]
sleep 10
kill -0 "$pid"
kill "$pid"
echo "package installed and opened: OK"
