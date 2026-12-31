#!/usr/bin/env bash
# Prints the version of PhClean. Cargo.toml is the only place that has it.
set -euo pipefail
sed -n 's/^version = "\(.*\)"/\1/p' "$(dirname "$0")/../Cargo.toml" | head -1
