#!/usr/bin/env bash
# Packages the Windows application: the executable and the licences it ships
# with, in one zip. Written for the Git Bash of a Windows runner, which has no
# zip command: 7-Zip makes the archive.
#
# Usage: scripts/package-windows.sh <larissa-3d.exe> <archive.zip>
set -euo pipefail

exe=$1
archive=$2

root="$(cd "$(dirname "$0")/.." && pwd)"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

name="$(basename "$archive" .zip)"
mkdir -p "$work/$name" "$(dirname "$archive")"
archive="$(cd "$(dirname "$archive")" && pwd)/$(basename "$archive")"

cp "$exe" "$work/$name/larissa-3d.exe"
cp "$root/LICENSE-MIT" "$root/LICENSE-APACHE" \
    "$root/crates/app/assets/third_party_licences.txt" \
    "$root/crates/app/assets/fonts/inter_licence.txt" \
    "$root/crates/app/assets/fonts/jetbrains_mono_licence.txt" \
    "$work/$name/"

(cd "$work" && 7z a -tzip "$archive" "$name")
echo "$archive"
