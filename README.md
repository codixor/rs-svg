# rs-svg

Parse SVG paths, build typed documents, transform geometry, and export SVG markup in Rust. Built-in icons and SVG asset packs support indexed lookup and block decompression.

## Installation and input limits

Install with `cargo add rs-svg` on Rust 1.100 or later. The optional `render` and `usvg-adapter` features ignore external image paths. The raster output limit is 16,777,216 pixels. Icon and SVG pack blocks support up to 16 MiB of uncompressed data each. SVG can carry active content. Supply trusted element names, attributes and URLs when exporting markup for a browser.

## Optional features

| Feature | Capability |
| --- | --- |
| `geo-hooks` | Boolean operations and stroke expansion using `geo` |
| `usvg-adapter` | Normalize SVG with `usvg` before parsing |
| `render` | Rasterize a document and export pixels or PNG with `resvg` |

## Examples

Small runnable examples are available for the icon pack/runtime path:

- [`examples/resolve_builtin_icon.rs`](./examples/resolve_builtin_icon.rs)
  - resolves a built-in icon glyph and prints SVG markup
- [`examples/resolve_manifest_icon.rs`](./examples/resolve_manifest_icon.rs)
  - builds a tiny icon pack from manifest JSON bytes, resolves a glyph, and prints SVG markup

The same binary-pack shape is also available for page-sized SVG assets through
`svg_pack`. It is intentionally generic: a consumer such as `rs-quran` can
attach page/surah/ayah metadata, SHA proof, and namespace-leak validation before
packing assets into an LZ4-blocked `.bin` with runtime lookup by stable key.

## Benchmarks

`rs-svg` keeps a small Criterion bench lane for the icon-pack path:

```bash
cargo bench -p rs-svg --bench icon_pack -- --sample-size 20
```

Or:

```bash
bash scripts/bench.sh
```

Criterion writes reports under `target/criterion/` by default.
