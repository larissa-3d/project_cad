#!/usr/bin/env bash
# Packages the macOS application: a "Larissa 3D.app" bundle and the licences
# it ships with, in one zip. Given several binaries, one per architecture, lipo
# joins them into a single universal one; given one, it is used as it is.
#
# Usage: scripts/package-macos.sh <version> <archive.zip> <binary>...
#   <version>  what the bundle reports, the one the about box shows
set -euo pipefail

version=$1
archive=$2
shift 2

root="$(cd "$(dirname "$0")/.." && pwd)"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

folder="$work/$(basename "$archive" .zip)"
bundle="$folder/Larissa 3D.app"
mkdir -p "$bundle/Contents/MacOS"

if [ "$#" -eq 1 ]; then
    cp "$1" "$bundle/Contents/MacOS/larissa-3d"
else
    lipo -create -output "$bundle/Contents/MacOS/larissa-3d" "$@"
fi

cat > "$bundle/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleName</key>
    <string>Larissa 3D</string>
    <key>CFBundleIdentifier</key>
    <string>io.github.larissa-3d.larissa-3d</string>
    <key>CFBundleShortVersionString</key>
    <string>$version</string>
    <key>CFBundleExecutable</key>
    <string>larissa-3d</string>
    <key>CFBundlePackageType</key>
    <string>APPL</string>
    <key>NSHighResolutionCapable</key>
    <true/>
</dict>
</plist>
PLIST

# The linker signs the binary alone, and a bundle around it then fails
# `codesign --verify`: "code has no resources but signature indicates they must
# be present". Downloaded, such a bundle is called damaged rather than offered
# to open anyway. An ad-hoc signature, with no identity and no certificate,
# seals the whole bundle; a real one is #1189.
codesign --force --sign - "$bundle"

cp "$root/LICENSE-MIT" "$root/LICENSE-APACHE" \
    "$root/crates/app/assets/third_party_licences.txt" \
    "$root/crates/app/assets/fonts/inter_licence.txt" \
    "$root/crates/app/assets/fonts/jetbrains_mono_licence.txt" \
    "$folder/"

mkdir -p "$(dirname "$archive")"
ditto -c -k --keepParent "$folder" "$archive"
echo "$archive"
