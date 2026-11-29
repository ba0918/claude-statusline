#!/usr/bin/env bash
# Decide whether the checked-out commit is a release.
#
# Prints `version=<version>` and `release=true|false`, one per line, and appends the
# same lines to $GITHUB_OUTPUT when it is set. A commit is a release when the version
# under [workspace.package] in Cargo.toml has a dated changelog heading and a comparison
# link, and the tag v<version> does not exist on origin yet.
#
# Usage: scripts/release/decide.sh [<repository root>]
set -euo pipefail

root=${1:-.}
manifest="$root/Cargo.toml"
changelog="$root/CHANGELOG.md"

emit() {
  echo "$1"
  if [ -n "${GITHUB_OUTPUT:-}" ]; then
    echo "$1" >> "$GITHUB_OUTPUT"
  fi
}

version=$(awk -F'"' '
  /^\[workspace\.package\]/ { p = 1; next }
  /^\[/                     { p = 0 }
  p && /^version[ \t]*=/    { print $2; exit }
' "$manifest")
if [ -z "$version" ]; then
  echo "no version under [workspace.package] in $manifest" >&2
  exit 1
fi
emit "version=$version"

not_a_release() {
  echo "$1" >&2
  emit "release=false"
  exit 0
}

grep -Eq "^## \[$(printf '%s' "$version" | sed 's/\./\\./g')\] - [0-9]{4}-[0-9]{2}-[0-9]{2}$" "$changelog" \
  || not_a_release "the changelog has no dated heading for $version"
grep -qF "[$version]: " "$changelog" \
  || not_a_release "the changelog has no comparison link for $version"

set +e
git -C "$root" ls-remote --exit-code --tags origin "refs/tags/v$version" > /dev/null
asked=$?
set -e
case $asked in
  0) not_a_release "v$version is already published" ;;
  2) ;;
  *) echo "origin could not be asked about v$version (git ls-remote exited $asked)" >&2
     exit 1 ;;
esac
emit "release=true"
