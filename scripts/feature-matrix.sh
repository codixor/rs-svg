#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

configs=(
  "--no-default-features"
  "--features geo-hooks"
  "--features render"
  "--features usvg-adapter"
  "--all-features"
)

for config in "${configs[@]}"; do
  echo "==> cargo check $config"
  cargo check $config
done
