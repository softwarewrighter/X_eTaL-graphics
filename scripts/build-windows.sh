#!/bin/sh
# Cross-build and package the Windows x86-64 CLI from Arch Linux.
set -eu
cd "$(dirname "$0")/.."
target=x86_64-pc-windows-gnu

if ! command -v x86_64-w64-mingw32-gcc >/dev/null; then
    echo "missing x86_64-w64-mingw32-gcc (Arch package: mingw-w64-gcc)" >&2
    exit 2
fi

command -v zip >/dev/null || { echo "missing zip (Arch package: zip)" >&2; exit 2; }

# Use a known Cargo output directory for packaging even when the caller
# configures a shared target directory.
cargo build --locked --release --target "$target" --target-dir target \
    -p graphics-native --bin xetal-gfx

mkdir -p work
archive=xetal-gfx-$target.zip
staging=$(mktemp -d work/windows-package.XXXXXXXX)
trap 'rm -f "$staging/$archive"; rmdir "$staging"' EXIT
zip -j "$staging/$archive" "target/$target/release/xetal-gfx.exe"
mv -f "$staging/$archive" "work/$archive"
printf 'Windows ZIP: %s\n' "work/$archive"
