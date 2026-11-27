#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

echo "==> cargo bench --features icon-pack --bench icon_pack"
cargo bench --features icon-pack --bench icon_pack -- --sample-size 20

echo
echo "Criterion report:"
echo "  ${CARGO_TARGET_DIR:-$ROOT_DIR/target}/criterion/report/index.html"
