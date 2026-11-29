#!/usr/bin/env bash
# Print the changelog section of a version, without its heading, for the release notes.
#
# Usage: scripts/release/notes.sh <version> [<CHANGELOG.md>]
set -euo pipefail

version=$1
changelog=${2:-CHANGELOG.md}

notes=$(awk -v v="$version" '
  index($0, "## [" v "] - ") == 1 { f = 1; next }
  f && index($0, "## ") == 1      { exit }
  f && /^\[[^]]+\]: /             { exit }
  f                               { print }
' "$changelog" | sed '/./,$!d')
if [ -z "${notes//[[:space:]]/}" ]; then
  echo "the changelog section for $version is empty" >&2
  exit 1
fi
printf '%s\n' "$notes"
