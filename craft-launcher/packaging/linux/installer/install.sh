#!/bin/sh
# Fortibyte Studio @VERSION@ for Linux x86_64: installs the launcher for this account, without root.
# The person then picks the apps inside Fortibyte Studio, which downloads them into the same folder.
#
#   sh fortibyte-studio-@VERSION@-linux-x64-setup.run [--no-start]
#
# Fortibyte Studio writes the apps next to itself and never asks for root, so it can't live in a
# system folder. An update is the same: run the newer installer.
set -eu

case "${LC_ALL:-${LC_MESSAGES:-${LANG:-}}}" in
it*) say() { printf '%s\n' "$1"; } ;;
*) say() { printf '%s\n' "$2"; } ;;
esac
fail() { say "$1" "$2" >&2; exit 1; }

[ "$(id -u)" != 0 ] || fail "Avvialo con il tuo utente, senza sudo: Fortibyte Studio si installa nella tua cartella personale." \
    "Run it as yourself, without sudo: Fortibyte Studio installs in your home folder."
[ "$(uname -s) $(uname -m)" = "Linux x86_64" ] || fail "Fortibyte Studio richiede Linux a 64 bit (x86_64)." "Fortibyte Studio needs 64-bit Linux (x86_64)."

data=${XDG_DATA_HOME:-}
case $data in /*) ;; *) data=$HOME/.local/share ;; esac
dir=$data/fortibyte-suite
# A menu entry can't hold these in the path of its program.
case $dir in *[=\"\`\$\\%]* | *"
"*) fail "Il percorso $dir contiene caratteri che il menu non accetta." "The path $dir has characters a menu entry can't hold." ;; esac

start=yes
[ "${1:-}" != --no-start ] || start=no

mkdir -p "$dir" "$data/applications" "$data/icons"
new=$dir/.new
rm -rf "$new"
mkdir "$new"
trap 'rm -rf "$new"' EXIT
line=$(awk '/^__PAYLOAD__$/ { print NR + 1; exit }' "$0")
tail -n "+$line" "$0" | tar -xzf - -C "$new" || fail "Il file è danneggiato: scaricalo di nuovo." "The file is damaged: download it again."
[ -x "$new/fortibyte-studio" ] || fail "Il file è danneggiato: scaricalo di nuovo." "The file is damaged: download it again."

# A rename: it works with Fortibyte Studio open too, which keeps running the old program.
rm -rf "$dir/fortibyte-studio-licenses"
mv "$new/fortibyte-studio-licenses" "$dir/"
mv -f "$new/fortibyte-studio" "$new/uninstall.sh" "$dir/"
cp -R "$new/icons/hicolor" "$data/icons/"

cat > "$data/applications/it.fortibyte.fortibyte-studio.desktop" <<ENTRY
[Desktop Entry]
Type=Application
Name=Fortibyte Studio
Comment=Install, update and open the Fortibyte apps
Comment[it]=Installa, aggiorna e apri le app Fortibyte
Exec="$dir/fortibyte-studio"
Icon=it.fortibyte.fortibyte-studio
Terminal=false
StartupNotify=true
StartupWMClass=it.fortibyte.fortibyte-studio
Categories=Utility;PackageManager;
Actions=uninstall;

[Desktop Action uninstall]
Name=Uninstall Fortibyte Studio
Name[it]=Disinstalla Fortibyte Studio
Exec="$dir/uninstall.sh"
ENTRY
! command -v update-desktop-database > /dev/null || update-desktop-database "$data/applications" > /dev/null 2>&1 || true

say "Fortibyte Studio @VERSION@ installato in $dir. Lo trovi nel menu delle applicazioni." \
    "Fortibyte Studio @VERSION@ installed in $dir. It is in your applications menu."
if [ "$start" = yes ] && [ -n "${DISPLAY:-}${WAYLAND_DISPLAY:-}" ]; then
    rm -rf "$new"
    trap - EXIT
    ( cd "$dir" && exec nohup ./fortibyte-studio > /dev/null 2>&1 < /dev/null ) &
fi
exit 0
__PAYLOAD__
