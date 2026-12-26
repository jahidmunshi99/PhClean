#!/usr/bin/env bash
# Prints the part of CHANGELOG.md about one version. Fails if there is none.
set -euo pipefail
cd "$(dirname "$0")/.."
notes=$(awk -v v="$1" '/^## /{ on = index($0, "[" v "]") == 4 || $2 == v; next } on' CHANGELOG.md)
[ -n "${notes//[[:space:]]/}" ] || { echo "CHANGELOG.md has no part for $1" >&2; exit 1; }
echo "$notes"
