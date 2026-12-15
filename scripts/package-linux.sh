#!/usr/bin/env bash
# Packages the Linux application twice over: a tar.gz holding the binary, its
# desktop entry, its icon and the licences it ships with, and an AppImage that
# runs on its own. Written for an Ubuntu runner with rsvg-convert, from
# librsvg2-bin.
#
# Usage: scripts/package-linux.sh <path> <binary>
#   writes <path>.tar.gz and <path>.AppImage
set -euo pipefail

stem=$1
binary=$2

root="$(cd "$(dirname "$0")/.." && pwd)"
linux="$root/packaging/linux"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

name="$(basename "$stem")"
mkdir -p "$(dirname "$stem")"
out="$(cd "$(dirname "$stem")" && pwd)"

# The icon is a stand-in until the application has a logo: see
# packaging/linux/larissa-3d.svg. A PNG rather than the SVG itself, which some
# desktops and AppImage integrations do not read.
rsvg-convert --width 512 --height 512 --output "$work/larissa-3d.png" "$linux/larissa-3d.svg"

folder="$work/$name"
mkdir -p "$folder"
cp "$binary" "$folder/larissa-3d"
chmod +x "$folder/larissa-3d"
cp "$linux/larissa-3d.desktop" "$work/larissa-3d.png" \
    "$root/LICENSE-MIT" "$root/LICENSE-APACHE" \
    "$root/crates/app/assets/third_party_licences.txt" \
    "$root/crates/app/assets/fonts/inter_licence.txt" \
    "$root/crates/app/assets/fonts/jetbrains_mono_licence.txt" \
    "$folder/"
tar -C "$work" -czf "$out/$name.tar.gz" "$name"
echo "$out/$name.tar.gz"

appdir="$work/AppDir"
mkdir -p "$appdir/usr/bin"
cp "$binary" "$appdir/usr/bin/larissa-3d"
chmod +x "$appdir/usr/bin/larissa-3d"
cp "$linux/larissa-3d.desktop" "$work/larissa-3d.png" "$appdir/"
ln -s usr/bin/larissa-3d "$appdir/AppRun"

# appimagetool, and the runtime it would otherwise fetch at its latest, are
# downloaded from their GitHub releases. #388 refused jobs that call out to a
# service; this is no service but two files at a pinned release, refused
# unless they match the hashes below, the same bytes on every run.
tool="$work/appimagetool"
runtime="$work/runtime-x86_64"
curl -fsSL --retry 3 -o "$tool" \
    https://github.com/AppImage/appimagetool/releases/download/1.9.1/appimagetool-x86_64.AppImage
curl -fsSL --retry 3 -o "$runtime" \
    https://github.com/AppImage/type2-runtime/releases/download/20251108/runtime-x86_64
sha256sum --check --strict <<SUMS
ed4ce84f0d9caff66f50bcca6ff6f35aae54ce8135408b3fa33abfc3cb384eb0  $tool
2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d  $runtime
SUMS
chmod +x "$tool"

# Extracted rather than mounted: a runner may offer no FUSE.
ARCH=x86_64 "$tool" --appimage-extract-and-run --runtime-file "$runtime" \
    "$appdir" "$out/$name.AppImage"
echo "$out/$name.AppImage"
