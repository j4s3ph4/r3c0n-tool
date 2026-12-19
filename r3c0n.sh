#!/usr/bin/env bash
set -Eeuo pipefail
ROOT="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
command -v cargo >/dev/null 2>&1 || { echo "Cargo is required. Install Rust first." >&2; exit 1; }
cd "$ROOT"
exec cargo run --quiet --release -- "$@"
