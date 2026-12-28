#!/usr/bin/env bash
# Installs Trilith for the current user. Run it again to update.
#
#   ./install.sh              install, and start Trilith at login
#   ./install.sh --uninstall  remove it; settings and your own widgets stay
set -euo pipefail

id=dev.megalith.Trilith
data=${XDG_DATA_HOME:-$HOME/.local/share}
bin=$HOME/.local/bin
# Apart from the widgets people install themselves, which are in $data/trilith.
home=$HOME/.local/lib/trilith
entry=$data/applications/$id.desktop
icon=$data/icons/hicolor/scalable/apps/$id.svg
autostart=${XDG_CONFIG_HOME:-$HOME/.config}/autostart/$id.desktop

case ${1:-} in
    "") ;;
    --uninstall)
        rm -rf "$home"
        rm -f "$bin/trilith" "$entry" "$icon" "$autostart"
        echo "Removed Trilith."
        exit
        ;;
    *)
        echo "usage: $0 [--uninstall]" >&2
        exit 2
        ;;
esac

cd "$(dirname "$0")"
if ! missing=$(ldd bin/trilith 2>&1) || [[ $missing == *"not found"* ]]; then
    echo "Trilith can't run here:" >&2
    grep "not found" <<<"$missing" >&2 || echo "$missing" >&2
    exit 1
fi
if [[ -e $bin/trilith && ! -L $bin/trilith ]]; then
    echo "$bin/trilith wasn't installed by this script. Remove it first." >&2
    exit 1
fi

# A running program keeps its old file, so this is safe while it runs.
rm -rf "$home"
mkdir -p "$home/share" "$bin"
cp -R bin "$home/"
cp -R share/trilith share/licenses "$home/share/"
ln -sfn "$home/bin/trilith" "$bin/trilith"

install -Dm644 "share/icons/hicolor/scalable/apps/$id.svg" "$icon"
mkdir -p "$(dirname "$entry")"
# Not every session has ~/.local/bin in its PATH.
sed "s|^Exec=trilith|Exec=\"$bin/trilith\"|" "share/applications/$id.desktop" > "$entry"
install -Dm644 "$entry" "$autostart"
echo "Installed. Trilith starts at login; run $bin/trilith to start it now."
