#!/bin/sh
# Removes Fortibyte Studio from this account.
#   uninstall.sh [--apps | --keep-apps]     the apps too, or not; without either it asks
set -eu
case "${LC_ALL:-${LC_MESSAGES:-${LANG:-}}}" in
it*) pick() { printf '%s\n' "$1"; } ;;
*) pick() { printf '%s\n' "$2"; } ;;
esac
dir=$(cd "$(dirname "$0")" && pwd -P)
data=$(dirname "$dir")
[ "$(basename "$dir")" = fortibyte-suite ] && [ -f "$dir/fortibyte-studio" ] || {
    pick "Questa non è la cartella di Fortibyte Studio: $dir" "This isn't Fortibyte Studio's folder: $dir" >&2
    exit 1
}

# Asks a question on the terminal or in a window. 0 yes, 1 no, 2 nobody to ask.
ask() {
    if [ -t 0 ]; then
        printf '%s %s ' "$1" "$(pick '[s/N]' '[y/N]')"
        read -r answer || return 1
        case $answer in [sSyY]*) return 0 ;; *) return 1 ;; esac
    elif [ -n "${DISPLAY:-}${WAYLAND_DISPLAY:-}" ] && command -v zenity > /dev/null; then
        zenity --question --title="Fortibyte Studio" --text="$1" 2> /dev/null || return 1
    elif [ -n "${DISPLAY:-}${WAYLAND_DISPLAY:-}" ] && command -v kdialog > /dev/null; then
        kdialog --title "Fortibyte Studio" --yesno "$1" 2> /dev/null || return 1
    else
        return 2
    fi
}

# An app's folder holds Fortibyte Studio's marker; anything else beside the launcher is left alone.
has_apps() { for m in "$dir"/*/.fortibyte-app; do [ ! -f "$m" ] || return 0; done; return 1; }

apps=${1:-}
if [ -z "$apps" ]; then
    ask "$(pick 'Disinstallare Fortibyte Studio?' 'Uninstall Fortibyte Studio?')" || [ $? = 2 ] || exit 0
    apps=--keep-apps
    if has_apps && ask "$(pick 'Rimuovere anche le app installate da Fortibyte Studio? Documenti e impostazioni restano.' 'Also remove the apps installed by Fortibyte Studio? Documents and settings stay.')"; then
        apps=--apps
    fi
fi

# An update replaces the program of an open Fortibyte Studio: its link then ends in " (deleted)".
for exe in /proc/[0-9]*/exe; do
    case "$(readlink "$exe" 2> /dev/null)" in
    "$dir/fortibyte-studio" | "$dir/fortibyte-studio (deleted)")
        pid=${exe#/proc/}
        kill "${pid%/exe}" 2> /dev/null || true
        ;;
    esac
done

if [ "$apps" = --apps ]; then
    for marker in "$dir"/*/.fortibyte-app; do
        [ -f "$marker" ] || continue
        folder=$(dirname "$marker")
        [ ! -L "$folder" ] || continue
        # The entry that makes the app a default (crates/native/src/default_app.rs), only if ours.
        for entry in "$data"/applications/it.fortibyte.*.desktop; do
            if grep -qx 'X-Fortibyte-Launcher=true' "$entry" 2> /dev/null && { grep -qF "Exec=\"$folder/" "$entry" || grep -qF "Exec=$folder/" "$entry"; }; then
                rm -f "$entry"
            fi
        done
        rm -rf "$folder"
    done
fi
rm -f "$data/applications/it.fortibyte.fortibyte-studio.desktop" "$data"/icons/hicolor/*/apps/it.fortibyte.fortibyte-studio.png \
    "$data"/icons/hicolor/*/apps/it.fortibyte.fortibyte-studio.svg
rm -rf "$dir/fortibyte-studio-licenses"
rm -f "$dir/fortibyte-studio" "$dir/uninstall.sh"
! command -v update-desktop-database > /dev/null || update-desktop-database "$data/applications" > /dev/null 2>&1 || true
rmdir "$dir" 2> /dev/null || true
pick "Fortibyte Studio disinstallato." "Fortibyte Studio uninstalled."
