#!/usr/bin/env bash
# Read back that a published release carries the archive and its checksum.
#
# Usage: scripts/release/verify.sh <tag> <archive name>
set -euo pipefail

tag=$1
archive=$2

assets=$(gh release view "$tag" --json assets -q '.assets[].name')
echo "$assets"
for name in "$archive" "$archive.sha256"; do
  if ! grep -qxF "$name" <<< "$assets"; then
    echo "the release $tag does not carry $name" >&2
    exit 1
  fi
done
