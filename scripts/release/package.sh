#!/usr/bin/env bash
# Check that a built binary prints the manifest's version, and pack it for a release.
#
# Writes claude-statusline-v<version>-<target>.tar.gz, with the binary and
# THIRD_PARTY_NOTICES.md at the root of the archive, and its .sha256 beside it, into
# <out dir>, and prints the archive's name.
#
# Usage: scripts/release/package.sh <version> <target> <binary> <out dir>
set -euo pipefail

version=$1
target=$2
binary=$3
out=$4
root=$(cd "$(dirname "$0")/../.." && pwd)

printed=$("$binary" --version)
expected="claude-statusline $version"
if [ "$printed" != "$expected" ]; then
  echo "--version prints '$printed', the manifest says '$expected'" >&2
  exit 1
fi

name="claude-statusline-v$version-$target.tar.gz"
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
cp "$binary" "$stage/claude-statusline"
cp "$root/THIRD_PARTY_NOTICES.md" "$stage/THIRD_PARTY_NOTICES.md"
mkdir -p "$out"
tar -czf "$out/$name" -C "$stage" claude-statusline THIRD_PARTY_NOTICES.md
(cd "$out" && sha256sum "$name" > "$name.sha256")
echo "$name"
