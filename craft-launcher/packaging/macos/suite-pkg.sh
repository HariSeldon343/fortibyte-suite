#!/bin/bash
# The macOS installer of Fortibyte Studio:
#   suite-pkg.sh <folder with "Fortibyte Studio.app" and fortibyte-studio-licenses> <version> <folder>
# writes fortibyte-studio-<version>-macos-arm64-setup.pkg.
#
# A package for this account only, so no administrator password: Fortibyte Studio writes the apps next
# to itself, and "~/Applications/Fortibyte Suite" is a folder the person owns. What a package installs
# carries no quarantine mark; an app dragged out of a zip or a disk image does, and macOS then runs it
# from a read-only copy elsewhere ("app translocation"), where it can't install any app.
#
# The package isn't signed with an Apple Developer ID: the first time, macOS asks to allow it in
# System Settings > Privacy & Security.
set -euo pipefail
src=$(cd "$1" && pwd); version=$2; out=$(cd "$3" && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
home="$work/root/Applications/Fortibyte Suite"
mkdir -p "$home"
ditto "$src/Fortibyte Studio.app" "$home/Fortibyte Studio.app"
ditto "$src/fortibyte-studio-licenses" "$home/fortibyte-studio-licenses"
codesign --verify --deep --strict "$home/Fortibyte Studio.app"

# Not relocatable: otherwise an update would follow a copy of the app found elsewhere on the disk.
pkgbuild --analyze --root "$work/root" "$work/components.plist"
/usr/libexec/PlistBuddy -c "Set :0:BundleIsRelocatable false" "$work/components.plist"
pkgbuild --root "$work/root" --component-plist "$work/components.plist" --identifier it.fortibyte.fortibyte-studio.pkg \
    --version "$version" --install-location / "$work/studio.pkg"
cat > "$work/distribution.xml" <<XML
<?xml version="1.0" encoding="utf-8"?>
<installer-gui-script minSpecVersion="2">
    <title>Fortibyte Studio $version</title>
    <options customize="never" require-scripts="false" hostArchitectures="arm64"/>
    <domains enable_anywhere="false" enable_currentUserHome="true" enable_localSystem="false"/>
    <volume-check><allowed-os-versions><os-version min="11.0"/></allowed-os-versions></volume-check>
    <choices-outline><line choice="studio"/></choices-outline>
    <choice id="studio" title="Fortibyte Studio"><pkg-ref id="it.fortibyte.fortibyte-studio.pkg"/></choice>
    <pkg-ref id="it.fortibyte.fortibyte-studio.pkg" version="$version">studio.pkg</pkg-ref>
</installer-gui-script>
XML
productbuild --distribution "$work/distribution.xml" --package-path "$work" "$out/fortibyte-studio-$version-macos-arm64-setup.pkg"
