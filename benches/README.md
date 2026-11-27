# rs-svg benches

`rs-svg` keeps its benchmark lane intentionally small.

Current Criterion bench:

- `icon_pack`

Run it from the workspace root:

```bash
cargo bench -p rs-svg --features icon-pack --bench icon_pack -- --sample-size 20
```

Or use the helper script:

```bash
bash scripts/bench.sh
```

Notes:

- Criterion reports are written under the workspace `target/criterion/` directory.
- We do not check local benchmark result snapshots into the crate tree.
- Any benchmark notes should live in commit messages, PR notes, or the main crate docs, not in generated result folders.
