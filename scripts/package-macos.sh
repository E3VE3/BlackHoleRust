#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
cargo build --release --offline
bundle="target/release/BlackHole.app"
mkdir -p "$bundle/Contents/MacOS"
cp target/release/black_hole "$bundle/Contents/MacOS/black_hole.new"
mv -f "$bundle/Contents/MacOS/black_hole.new" "$bundle/Contents/MacOS/black_hole"
cp packaging/Info.plist "$bundle/Contents/Info.plist"
printf 'Built %s\n' "$bundle"
