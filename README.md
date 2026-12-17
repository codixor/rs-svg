# rs-svg

Parse SVG paths, build typed documents, transform geometry, and export SVG markup in Rust. Built-in icons and SVG asset packs support indexed lookup and block decompression.

## Installation and input limits

Install with `cargo add rs-svg` on Rust 1.100 or later. The default build includes the SVG APIs and skips icon-pack generation. The optional `render` and `usvg-adapter` features ignore external image paths. The raster output limit is 16,777,216 pixels. Icon and SVG pack blocks support up to 16 MiB of uncompressed data each. SVG can carry active content. Supply trusted element names, attributes and URLs when exporting markup for a browser.

## Geometry and rendering

`parse_svg` reads a well-formed SVG document and extracts paths and supported basic shapes in paint order. Group transforms are carried onto each extracted path. Use `SvgParseCfg::with_flattened_transforms(true)` to apply them to coordinates. Path geometry accepts SVG arc and smooth-curve commands. Lowering a path set with rewriting disabled preserves the authored path data.

Absolute lengths use 96 CSS pixels per inch. Coordinate percentages need a viewport or view box. Root percentage sizes need an external viewport size supplied by the caller. Font-relative lengths require font metrics and return an error in the geometry extractor.

The `render` feature uses system fonts by default. For reproducible labels, load the chosen fonts into a `SvgFontDatabase` and pass it to `render_svg_artifact_with_fonts`.

## Optional features

| Feature | Capability |
| --- | --- |
| `parallel` | Encode independent asset and icon blocks with Rayon. Combine with `render` for batch rasterization |
| `icon-pack` | Build, load and render custom icon packs |
| `icons-outlined`, `icons-filled`, `icons-twotone`, `icons-loader` | Embed only the selected families. Each enables `icon-pack` |
| `icons` | Embed all four built-in families |
| `geo-hooks` | Boolean operations and stroke expansion using `geo` |
| `usvg-adapter` | Normalize SVG with `usvg` before parsing |
| `render` | Rasterize a document and export pixels or PNG with `resvg` |

To keep the complete icon catalog when upgrading from 0.1, run `cargo add rs-svg@0.2 --features icons`. For a smaller bundle, select individual families, for example `cargo add rs-svg@0.2 --features icons-outlined,icons-loader`. Select `icon-pack` alone when supplying your own manifest. The registry archive includes the source manifest for feature-enabled builds.

The `parallel` feature is off by default and selects no icon family. Both the
build script and runtime packers commit compressed blocks in manifest sort
order, with at most eight blocks in flight. With `parallel,render`, call
`render_svg_artifacts(&artifacts, cfg)` to get one image or error per input in
order. Fewer than four images run serially. Split large jobs into batches
because the output vector retains all RGBA buffers. Use `RAYON_NUM_THREADS`
to cap workers.

### JSON compatibility

JSON manifests may span multiple blocks. They accept up to 64 MiB per document
and 16 MiB per encoded token, including escape sequences. Each decoded pack
block, including metadata, must still fit within 16 MiB. Asset readers use
that block budget so existing large SVG strings remain readable.

Icon names must be unique within each variant. Use separate layers for paths
and nodes. Attribute names must remain unique after SVG alias normalization
and must not duplicate generated attributes such as a path's `d`.

Both packers and the build script use `rs-json` for JSON input and output.
The default library graph no longer needs `serde_json`. With `icon-pack`,
the existing public `serde_json::Map<String, serde_json::Value>` fields stay
source-compatible. Attribute strings stay literal, while other attribute values
are encoded with `rs-json`. Criterion can still pull in `serde_json` for benches.

## Examples

Small runnable examples are available for the icon pack/runtime path:

- [`examples/resolve_builtin_icon.rs`](./examples/resolve_builtin_icon.rs)
  - resolves a built-in icon glyph and prints SVG markup with `--features icons-outlined`
- [`examples/resolve_manifest_icon.rs`](./examples/resolve_manifest_icon.rs)
  - builds a tiny icon pack from manifest JSON bytes, resolves a glyph, and prints SVG markup with `--features icon-pack`

The same binary-pack shape is also available for page-sized SVG assets through
`svg_pack`. It is intentionally generic: a consumer such as `rs-quran` can
attach page/surah/ayah metadata, SHA proof, and namespace-leak validation before
packing assets into an LZ4-blocked `.bin` with runtime lookup by stable key.

## Benchmarks

Run `cargo bench --features parallel,render,icon-pack --bench parallel` for one-worker versus pool icon packing and serial versus batch rasterization.

`rs-svg` keeps a small Criterion bench lane for the icon-pack path:

```bash
cargo bench -p rs-svg --features icon-pack --bench icon_pack -- --sample-size 20
```

Or:

```bash
bash scripts/bench.sh
```

Criterion writes reports under `target/criterion/` by default.

### Flattening painted paths

When a path has a stroke, parsing, lowering and document output retain its transform even if flattening is enabled. The renderer can then apply scaling, dashes and non-scaling strokes correctly. This decision uses the extracted presentation attributes and inline style. External stylesheets are not resolved.
