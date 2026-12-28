#!/usr/bin/env bash
# Makes dist/trilith-<version>-linux-<arch>.tar.gz, which runs on any
# distribution with a glibc at least as new as the one it is built on.
set -euo pipefail
cd "$(dirname "$0")/.."

cargo build --release --locked --package trilith-desktop
program=${CARGO_TARGET_DIR:-target}/release/trilith
version=$("$program" --version | cut -d' ' -f2)
name=trilith-$version-linux-$(uname -m)
stage=dist/$name
rm -rf "$stage"

install -Dm755 "$program" "$stage/bin/trilith"
install -Dm644 packaging/dev.megalith.Trilith.desktop -t "$stage/share/applications"
install -Dm644 docs/trilith-puzzle.svg \
    "$stage/share/icons/hicolor/scalable/apps/dev.megalith.Trilith.svg"
# Trilith finds widgets in share/trilith next to its bin folder.
XDG_DATA_HOME=$PWD/$stage/share "$program" install widgets/* widgets/*/designs/*

licenses=$stage/share/licenses/trilith
install -Dm644 LICENSE -t "$licenses"
install -Dm644 crates/icons/assets/LICENSE "$licenses/Phosphor.txt"
install -Dm644 crates/icons/assets/LICENSE-octicons "$licenses/Octicons.txt"
install -Dm644 styles/*/fonts/OFL-*.txt -t "$licenses"
python3 packaging/licenses.py > "$licenses/crates.txt"

install -Dm755 packaging/install.sh -t "$stage"
tar -C dist --sort=name --owner=0 --group=0 --numeric-owner -czf "dist/$name.tar.gz" "$name"
echo "dist/$name.tar.gz"
