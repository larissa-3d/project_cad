#!/usr/bin/env bash
# Names the version of a release build, as lines for $GITHUB_ENV:
#   VERSION          what the application reports: the tag without its v, or,
#                    on a branch, the package's own version
#   ARCHIVE_VERSION  what the files are named after: the same on a tag; on a
#                    branch, followed by the commit, so that a branch build is
#                    never taken for a release
set -euo pipefail

cd "$(dirname "$0")/.."

if [ "${GITHUB_REF_TYPE:-}" = tag ]; then
    version="${GITHUB_REF_NAME#v}"
    archive_version="$version"
else
    # jq on Windows ends its line with a carriage return, which $(...) keeps.
    version="$(cargo metadata --no-deps --format-version 1 |
        jq -r '.packages[] | select(.name == "larissa_app") | .version' | tr -d '\r')"
    archive_version="$version-${GITHUB_SHA:0:7}"
fi

echo "VERSION=$version"
echo "ARCHIVE_VERSION=$archive_version"
