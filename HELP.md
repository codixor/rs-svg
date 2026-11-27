# rs-svg

`rs-svg` is a pure Rust SVG authoring, transformation, parsing, morphing, and export crate.

It started as a shared SVG helper layer for icon and graphics work, and now spans three main use cases:

- **SVG ingestion**: parse lightweight SVG markup into crate-local contracts.
- **SVG operations**: normalize, rewrite, transform, simplify, morph, and export paths.
- **SVG authoring**: build typed documents, defs, symbols, text, themed UI surfaces, and reusable component presets.

The crate is intentionally **pure helper logic**. It does not own a runtime, renderer, Dioxus hooks, app bootstrap, storage, or platform policy.

## Highlights

- Pure Rust, `#![forbid(unsafe_code)]`
- Rust edition **2024**
- Minimum Rust version **1.93**
- Typed geometry, path, document, theme, animation, and UI helper layers
- Lightweight SVG parsing for common authoring workflows
- Path rewriting, transforms, simplification, and morph interpolation
- Full SVG lowering/export to markup, base64, data URI, and svgz
- Optional `geo`-powered boolean and stroke expansion hooks
- Optional `usvg` adapter for more robust SVG preprocessing

## What this crate owns

`rs-svg` owns:

- SVG markup contracts and basic source metadata
- Lightweight parsing and normalization
- Path contracts and path command parsing
- Geometry and normalization helpers
- Path transforms, simplification, and serialization
- Morphing and interpolation helpers
- SVG document building and lowering
- Theme tokens and surface variants
- Typed SVG UI helpers and reusable presets
- Export helpers such as minify, base64, and svgz

`rs-svg` does **not** own:

- Dioxus hooks or render runtime policy
- Storage backends or asset resolution
- DOM/event/runtime integration
- HTML layout or browser-native widgets
- App/bootstrap/provider/plugin seams

## Feature flags

Use `icon-pack` for custom icon manifests or `icons` for the complete built-in catalog. Individual families can be requested with `icons-outlined`, `icons-filled`, `icons-twotone` and `icons-loader`.

```toml
[dependencies]
rs-svg = "0.2"

# optional
rs-svg = { version = "0.2", features = ["geo-hooks", "usvg-adapter"] }
```

### `geo-hooks`

Enables optional geometry interop built on `geo`.

Use it for:

- boolean path operations
- stroke expansion hooks
- polygon/ring conversion workflows

### `usvg-adapter`

Enables optional parsing through `usvg` while keeping `rs-svg` contracts crate-local.

Use it when you want:

- broader real-world SVG preprocessing
- normalized path extraction through `usvg`
- an adapter without exposing `usvg` types in your public API

## Architecture at a glance

```text
artifact  -> parse -> normalize -> path/geom/ops -> lower/export
                           \-> morph

document/theme/ui/presets -> lower/export
```

A common split is:

- **Parse lane**: `artifact`, `parse`, `normalize`
- **Geometry lane**: `geom`, `path`, `ops`, `transform`, `morph`
- **Document lane**: `document`, `theme`, `animation`, `ui`, `presets`
- **Output lane**: `lower`, `export`

## Module guide

### `artifact`

Source-level SVG contracts.

Key types:

- `SvgSourceName`
- `SvgMarkup`
- `SvgArtifact`

Use this module when your input starts as existing SVG text and you want to preserve source metadata.

### `parse`

Lightweight SVG parsing into crate-local contracts.

Key types and functions:

- `SvgParseCfg`
- `ParsedSvgArtifact`
- `parse_svg(...)`

Current parse coverage includes:

- `<svg>` root detection
- `viewBox`, `width`, `height`
- `<path d="...">`
- basic shapes lowered to paths:
  - `rect`
  - `circle`
  - `ellipse`
  - `line`
  - `polyline`
  - `polygon`
- optional path-data validation
- optional transform flattening during parse
- node metadata capture for class/style/transform/extra attrs on supported shapes

### `normalize`

Normalization helpers for parsed SVG.

Key types and functions:

- `NormalizedSvgArtifact`
- `SvgNormalizeCfg`
- `normalize_svg(...)`

Use this when you want to resolve a target view box or target size before later transforms or lowering.

### `geom`

Typed geometry contracts and normalization math.

Key types and functions:

- `SvgPoint`
- `SvgSize`
- `SvgViewBox`
- `SvgBounds`
- `SvgScaleMode`
- `SvgNormalizeTransform`
- `compute_normalize_transform(...)`
- `saturate_unit(...)`

### `path`

The core path model.

Key types and functions:

- `SvgPathId`
- `SvgPathData`
- `SvgAttr`
- `SvgNodeMeta`
- `SvgPathArtifact`
- `SvgPathSet`
- `SvgPathCommand`
- `parse_path_commands(...)`
- `flatten_path(...)`
- `flatten_subpaths(...)`
- `flatten_subpaths_with_closed(...)`
- `path_bounds(...)`

This is the heart of the crate for typed geometry. Higher layers should prefer operating on `SvgPathArtifact` / `SvgPathSet` rather than hand-building raw SVG strings.

### `ops`

Path operations, affine transforms, serialization, and simplification.

Key types and functions:

- `SvgAffine`
- `SvgPathWriteCfg`
- `rewrite_path_data(...)`
- `rewrite_path_set(...)`
- `transform_path_data(...)`
- `transform_path_set(...)`
- `translate_path_set(...)`
- `scale_path_set(...)`
- `rotate_path_set(...)`
- `fit_path_set_to_view_box(...)`
- `path_set_bounds(...)`
- `transform_commands(...)`
- `serialize_path_commands(...)`
- `simplify_path_data(...)`
- `simplify_path_set(...)`
- `simplify_points(...)`
- `format_num(...)`
- `attach_fill_rule_evenodd(...)`
- `new_path_with_meta(...)`

This is the main “SVG operations” module.

### `transform`

Typed transform parsing and serialization.

Key types and functions:

- `SvgTransformOp`
- `SvgTransformList`
- `parse_transform_list(...)`

Supported transform ops include matrix, translate, scale, rotate, skewX, and skewY.

### `morph`

Morphing and interpolation between path sets.

Key types and functions:

- `SvgMorphName`
- `SvgMorphEmitMode`
- `SvgMorphCfg`
- `SvgMorphArtifact`
- `SvgMorphFrame`
- `morph_frame(...)`
- `resample_polyline(...)`
- `emit_polyline_path_data(...)`
- `emit_cubic_path_data(...)`

Use this when you want typed path interpolation, intermediate frames, or curve emission from control points.

### `lower`

Path-set lowering into SVG markup.

Key types and functions:

- `LoweredSvgArtifact`
- `SvgLowerCfg`
- `lower_path_set(...)`
- `lower_morph_frame(...)`

Capabilities include:

- optional `xmlns`
- optional size + `viewBox`
- synthesized `viewBox` from bounds
- path-data rewrite during lowering
- optional transform flattening during lowering
- optional minified output
- escaped path attributes

### `export`

Output helpers for final SVG delivery.

Key types and functions:

- `SvgCompressionCfg`
- `minify_svg(...)`
- `svg_base64(...)`
- `svg_data_uri_base64(...)`
- `svgz_bytes(...)`
- `svgz_base64(...)`
- `svgz_data_uri_base64(...)`

Use this when you need transport-friendly output for icons, embeds, or generated assets.

### `document`

Typed SVG document model.

Key types and functions:

- `SvgDefs`
- `SvgGradientStop`
- `SvgLinearGradientDef`
- `SvgRadialGradientDef`
- `SvgFilterDef`
- `SvgSymbolDef`
- `SvgNodeStyle`
- `SvgUseNode`
- `SvgTextAnchor`
- `SvgTextSpan`
- `SvgTextNode`
- `SvgGroupNode`
- `SvgDocumentNode`
- `SvgDocument`
- `SvgDocumentWriteCfg`
- `LoweredSvgDocumentArtifact`
- `lower_document(...)`
- `path_set_to_group(...)`
- `symbol_from_nodes(...)`

This is the higher-level authoring layer for full SVG scenes.

### `theme`

Typed surface and theme tokens for UI-style SVG generation.

Key types:

- `SvgComponentState`
- `SvgSurfaceStyle`
- `SvgThemeTokens`
- `SvgTheme`

Themes drive preset styling and state-aware fills, strokes, text colors, and surface variants.

### `animation`

Optional declarative SVG animation helpers.

Key types:

- `SvgAnimationKind`
- `SvgAnimationRepeat`
- `SvgAnimation`

Animations can be attached through `SvgNodeStyle` and used by component presets or custom scenes.

### `ui`

Typed UI/layout helpers plus reusable SVG component presets.

Layout and text:

- `SvgRect`
- `SvgInsets`
- `SvgLayoutDirection`
- `SvgAlign`
- `SvgJustify`
- `SvgStackLayout`
- `SvgTextMetrics`
- `SvgComponentChild`
- `SvgComponentScene`
- `estimate_text_width(...)`
- `wrap_text_lines(...)`
- `text_block(...)`
- `compose_stack(...)`
- `reusable_symbols(...)`

Reusable presets:

- `SvgButtonPreset`
- `SvgCardPreset`
- `SvgBadgePreset`
- `SvgChipPreset`
- `SvgTogglePreset`
- `SvgTabsPreset`
- `SvgProgressBarPreset`
- `SvgHeroIllustrationPreset`
- `SvgDashboardWidgetPreset`
- `SvgInputShellPreset`
- `SvgNavbarPreset`
- `SvgAvatarPreset`
- `SvgLineChartPreset`
- `SvgBarChartPreset`
- `SvgDonutSegment`
- `SvgDonutChartPreset`
- `SvgDiagramNode`
- `SvgDiagramPreset`
- `SvgMapPreset`
- `SvgDecorativeBackgroundPreset`

These presets are intended as practical, typed examples of using the crate’s geometry, document, theme, animation, and lowering layers together.

### `presets`

Higher-level visual surface presets.

Key types:

- `SvgNeumorphismKind`
- `SvgNeumorphicShadowPreset`
- `SvgGlassMorphPreset`
- `SvgLiquidMorphPreset`
- `SvgSkeuomorphPreset`
- `SvgFlatishPreset`

These presets focus on visual styles and surfaces rather than full component scenes.

### `geo_hooks` (feature-gated)

Optional geometry interop powered by `geo`.

Key types and functions:

- `SvgBooleanOp`
- `SvgBooleanCfg`
- `SvgStrokeCap`
- `SvgStrokeJoin`
- `SvgStrokeExpandCfg`
- `boolean_path_sets(...)`
- `stroke_expand_path_set(...)`

### `usvg_adapter` (feature-gated)

Optional parser/preprocessor adapter using `usvg`.

Key types and functions:

- `SvgUsvgWriteCfg`
- `parse_svg_with_usvg(...)`

## Typical workflows

### 1. Parse and normalize existing SVG

```rust
use rs_svg::{
    SvgArtifact, SvgMarkup, SvgNormalizeCfg, SvgParseCfg, SvgSourceName,
    normalize_svg, parse_svg,
};

let source = SvgArtifact::new(
    SvgSourceName::new("logo")?,
    SvgMarkup::new(r#"<svg viewBox="0 0 24 24"><path d="M4 4 L20 20"/></svg>"#)?,
    None,
    None,
);

let parsed = parse_svg(source, SvgParseCfg::default())?;
let normalized = normalize_svg(parsed, SvgNormalizeCfg::default());
# Ok::<(), rs_svg::SvgError>(())
```

### 2. Build a typed path set and lower it

```rust
use rs_svg::{
    SvgPathArtifact, SvgPathCommand, SvgPathData, SvgPathSet, SvgViewBox,
    SvgLowerCfg, lower_path_set,
};

let data = SvgPathData::new("M4 4 L20 4 L20 20 L4 20 Z")?;
let path = SvgPathArtifact::new(None, data, true)
    .with_attr("fill", "#6c5ce7")
    .with_attr("stroke", "#2d3436");

let paths = SvgPathSet::new(vec![path])?;
let lowered = lower_path_set(
    &paths,
    SvgLowerCfg::default().with_view_box(SvgViewBox::new(0.0, 0.0, 24.0, 24.0)?),
)?;

let markup = lowered.markup;
# let _ = markup;
# Ok::<(), rs_svg::SvgError>(())
```

### 3. Transform and rewrite path data

```rust
use rs_svg::{
    SvgAffine, SvgPathArtifact, SvgPathData, SvgPathSet, SvgPathWriteCfg,
    rewrite_path_set, transform_path_set,
};

let path = SvgPathArtifact::new(None, SvgPathData::new("M0 0 L10 0 L10 10 Z")?, true)
    .with_attr("fill", "#00b894");
let paths = SvgPathSet::new(vec![path])?;

let transformed = transform_path_set(
    &paths,
    SvgAffine::translate(24.0, 12.0).then(SvgAffine::scale(2.0, 2.0)),
    SvgPathWriteCfg::new(),
)?;

let rewritten = rewrite_path_set(&transformed, SvgPathWriteCfg::new().with_precision(2).with_minify(true))?;
# let _ = rewritten;
# Ok::<(), rs_svg::SvgError>(())
```

### 4. Morph between path sets

```rust
use rs_svg::{
    SvgMorphArtifact, SvgMorphCfg, SvgMorphName, SvgPathArtifact, SvgPathData,
    SvgPathSet, morph_frame,
};

let from = SvgPathSet::new(vec![
    SvgPathArtifact::new(None, SvgPathData::new("M2 2 L22 2 L22 22 L2 22 Z")?, true),
])?;
let to = SvgPathSet::new(vec![
    SvgPathArtifact::new(None, SvgPathData::new("M12 2 L22 22 L2 22 Z")?, true),
])?;

let morph = SvgMorphArtifact::new(
    Some(SvgMorphName::new("shape")?),
    from,
    to,
    false,
)?;

let frame = morph_frame(&morph, 0.5, SvgMorphCfg::default())?;
# let _ = frame;
# Ok::<(), rs_svg::SvgError>(())
```

### 5. Build a full document with defs and text

```rust
use rs_svg::{
    SvgDefs, SvgDocument, SvgDocumentNode, SvgDocumentWriteCfg, SvgGradientStop,
    SvgLinearGradientDef, SvgPathArtifact, SvgPathData, SvgTextNode, SvgViewBox,
    lower_document,
};

let mut defs = SvgDefs::default();
defs.linear_gradients.push(
    SvgLinearGradientDef::new("card-fill")
        .with_coords("0%", "0%", "100%", "100%")
        .with_stop(SvgGradientStop::new("0%", "#f5f7ff"))
        .with_stop(SvgGradientStop::new("100%", "#dfe6ff")),
);

let card = SvgPathArtifact::new(
    None,
    SvgPathData::new("M16 12 H304 A16 16 0 0 1 320 28 V172 A16 16 0 0 1 304 188 H16 A16 16 0 0 1 0 172 V28 A16 16 0 0 1 16 12 Z")?,
    true,
).with_attr("fill", "url(#card-fill)");

let title = SvgTextNode::new(24.0, 48.0, "svg".to_string());

let doc = SvgDocument::new()
    .with_view_box(SvgViewBox::new(0.0, 0.0, 320.0, 200.0)?)
    .with_defs(defs)
    .with_node(SvgDocumentNode::Path(card))
    .with_node(SvgDocumentNode::Text(title));

let lowered = lower_document(&doc, SvgDocumentWriteCfg::default())?;
# let _ = lowered.markup;
# Ok::<(), rs_svg::SvgError>(())
```

### 6. Generate a themed UI component

```rust
use rs_svg::{SvgButtonPreset, SvgDocumentWriteCfg, lower_document};

let button = SvgButtonPreset::default().to_document()?;
let svg = lower_document(&button, SvgDocumentWriteCfg::default())?.markup;
# let _ = svg;
# Ok::<(), rs_svg::SvgError>(())
```

### 7. Export for embedding

```rust
use rs_svg::{svg_data_uri_base64, svgz_data_uri_base64};

let markup = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"></svg>"#;
let data_uri = svg_data_uri_base64(markup);
let gzip_data_uri = svgz_data_uri_base64(markup)?;
# let _ = (data_uri, gzip_data_uri);
# Ok::<(), std::io::Error>(())
```

## Themes, states, and surfaces

The theme layer is designed for stateful, skinnable SVG UI generation.

`SvgTheme` provides reusable theme construction, while `SvgThemeTokens` carries the concrete values used by components and presets.

Current state model:

- `Default`
- `Hover`
- `Pressed`
- `Selected`
- `Disabled`

Current surface-style model:

- neumorphic
- glass
- liquid
- skeuomorphic
- flat-ish

These tokens are consumed by both `ui` presets and `presets` surface builders.

## Text and layout helpers

`rs-svg` includes a lightweight layout lane for SVG-authored interfaces.

Use:

- `estimate_text_width(...)` for rough text measurement
- `wrap_text_lines(...)` for width-constrained line splitting
- `text_block(...)` for multi-line text node creation
- `SvgStackLayout` + `compose_stack(...)` for simple row/column composition

This is intentionally not a full browser layout engine. It is a practical helper layer for SVG UI scenes.

## Animation support

SVG animation is optional and declarative.

Use `SvgAnimation` with `SvgNodeStyle::with_animation(...)` to attach animation to nodes or groups. Current presets use this for subtle motion on controls, backgrounds, and hero scenes.

## Reusable symbols and defs

You can define reusable assets through:

- `SvgSymbolDef`
- `SvgUseNode`
- `SvgDefs`
- `symbol_from_nodes(...)`
- `reusable_symbols(...)`

This is useful for icon systems, repeated chart markers, brand marks, and scene-level reuse.

## Optional advanced geometry

With `geo-hooks` enabled, `rs-svg` can route selected operations through `geo` while still returning crate-local `SvgPathSet` contracts.

This is the right lane for:

- boolean operations
- stroke expansion
- region/path conversion workflows
- hole-aware polygon handling

## Optional `usvg` preprocessing

With `usvg-adapter` enabled, `rs-svg` can preprocess external SVG through `usvg` and then map the result back into crate-local types.

This is useful when lightweight parsing is not enough for your input corpus.

## Current strengths

`rs-svg` is strongest at:

- typed path workflows
- SVG scene/document authoring
- visual component generation
- icon and illustration pipelines
- path transforms and rewriting
- export and embedding
- reusable themed SVG presets

## Current limitations

This crate is not yet a full SVG DOM implementation.

Important boundaries:

- parsing is still intentionally lightweight by default
- round-trip parsing of every SVG feature is not guaranteed
- defs/filter internals are not fully typed yet in every area
- text measurement is heuristic, not font-engine exact
- layout helpers are practical, not browser-equivalent
- HTML semantics, form behavior, and accessibility semantics remain outside scope

If you need broader SVG ingestion, enable `usvg-adapter` and keep `rs-svg` as the typed operation and authoring layer.

## Suggested usage patterns

### For icons

Use:

- `parse` / `normalize` for source SVG
- `path` / `ops` for cleanup and transforms
- `lower` / `export` for final output

### For custom illustrations

Use:

- `path`, `morph`, `document`, `animation`
- `lower_document(...)` for the final scene

### For SVG UI components

Use:

- `theme`, `ui`, `document`, `presets`
- `SvgComponentScene` for composition
- component presets as starting points, then lower to final markup

### For geometry-heavy operations

Use:

- `ops`
- `transform`
- optionally `geo_hooks`

## Testing

The repository includes tests covering:

- parse behavior
- morph behavior
- path geometry
- ops/export behavior
- newer document/preset features
- UI component generation

See:

- `tests/contract.rs`
- `tests/morph.rs`
- `tests/parse.rs`
- `tests/path_geometry.rs`
- `tests/ops_export.rs`
- `tests/new_features.rs`
- `tests/pass3_features.rs`
- `tests/ui_components.rs`

## Positioning

A concise way to think about `rs-svg` is:

> a pure Rust SVG authoring, transformation, parsing, morphing, and export system with typed paths, typed documents, themeable UI surfaces, and optional advanced geometry/preprocessing adapters.

If you need a render/runtime layer, keep that above `rs-svg` in a separate crate.
