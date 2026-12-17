#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used)]
#![allow(
    clippy::cast_lossless,
    clippy::cast_possible_truncation,
    clippy::cast_possible_wrap,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::collapsible_if,
    clippy::comparison_chain,
    clippy::float_cmp,
    clippy::format_push_string,
    clippy::if_not_else,
    clippy::if_same_then_else,
    clippy::large_enum_variant,
    clippy::manual_clamp,
    clippy::match_same_arms,
    clippy::missing_errors_doc,
    clippy::must_use_candidate,
    clippy::needless_pass_by_value,
    clippy::similar_names,
    clippy::single_match_else,
    clippy::struct_excessive_bools,
    clippy::too_many_lines,
    clippy::unnecessary_wraps,
    clippy::useless_vec,
    clippy::wildcard_imports
)]

const MAX_PACK_BLOCK_BYTES: usize = 16 * 1024 * 1024;

pub mod animation;
pub mod artifact;
pub mod document;
pub mod export;
pub mod geom;
#[cfg(feature = "icon-pack")]
pub mod icon_pack;
pub mod lower;
pub mod morph;
pub mod normalize;
pub mod ops;
pub mod parse;
pub mod path;
pub mod presets;
#[cfg(feature = "render")]
pub mod render;
pub mod svg_pack;
pub mod theme;
pub mod transform;
pub mod ui;

#[cfg(feature = "geo-hooks")]
#[path = "geo/mod.rs"]
pub mod geo_hooks;
#[cfg(feature = "usvg-adapter")]
#[path = "usvg/mod.rs"]
pub mod usvg_adapter;

mod error;
mod pack_format;
mod xml;

pub use animation::{SvgAnimation, SvgAnimationKind, SvgAnimationRepeat};
pub use artifact::{SvgArtifact, SvgMarkup, SvgSourceName};
pub use document::{
    SvgDefs, SvgDocument, SvgDocumentNode, SvgFilterDef, SvgFilterPrimitive, SvgGradientStop,
    SvgGroupNode, SvgLinearGradientDef, SvgLinkNode, SvgNodeStyle, SvgRadialGradientDef,
    SvgSymbolDef, SvgTextAnchor, SvgTextNode, SvgTextSpan, SvgUseNode, path_set_to_group,
    symbol_from_nodes,
};
pub use error::SvgError;

pub use export::{
    LoweredSvgDocumentArtifact, SvgCompressionCfg, SvgDocumentWriteCfg, lower_document, minify_svg,
    svg_base64, svg_data_uri_base64, svgz_base64, svgz_bytes, svgz_data_uri_base64,
};
pub use geom::{
    SvgBounds, SvgNormalizeTransform, SvgPoint, SvgScaleMode, SvgSize, SvgViewBox,
    compute_normalize_transform, saturate_unit,
};
#[cfg(any(
    feature = "icons-outlined",
    feature = "icons-filled",
    feature = "icons-twotone",
    feature = "icons-loader"
))]
pub use icon_pack::resolve_builtin_icon_glyph;
#[cfg(feature = "icon-pack")]
pub use icon_pack::{
    IconAttrPair, IconGlyphMarkupCfg, IconGlyphVariant, IconLayerData, IconManifest,
    IconManifestIcon, IconManifestLayer, IconManifestNode, IconManifestPath, IconManifestStats,
    IconNodeArtifact, IconPackArtifact, IconPackBlockEntry, IconPackBuildCfg, IconPackError,
    IconPackHeader, IconPackLookupEntry, IconPackRuntime, IconPackRuntimeCfg, IconPathArtifact,
    PackedIconGlyph, PackedIconLayer, build_icon_pack_from_manifest,
    build_icon_pack_from_manifest_bytes, render_packed_icon_markup, try_render_packed_icon_markup,
};
pub use lower::{
    LoweredSvgArtifact, SvgLowerCfg, lower_morph_frame, lower_morph_frame_document, lower_path_set,
    lower_path_set_document,
};
pub use morph::{
    SvgMorphArtifact, SvgMorphCfg, SvgMorphEmitMode, SvgMorphFrame, SvgMorphName,
    emit_cubic_path_data, emit_polyline_path_data, morph_frame, resample_polyline,
};
pub use normalize::{NormalizedSvgArtifact, SvgNormalizeCfg, normalize_svg};
pub use ops::{
    SvgAffine, SvgPathWriteCfg, attach_fill_rule_evenodd, fit_path_set_to_view_box, format_num,
    new_path_with_meta, path_set_bounds, rewrite_path_data, rewrite_path_set, rotate_path_set,
    scale_path_set, serialize_path_commands, simplify_path_data, simplify_path_set,
    simplify_points, transform_commands, transform_path_data, transform_path_set,
    translate_path_set,
};
pub use parse::{ParsedSvgArtifact, SvgParseCfg, parse_svg};
pub use path::{
    SvgAttr, SvgNodeMeta, SvgPathArtifact, SvgPathCommand, SvgPathData, SvgPathId, SvgPathSet,
    flatten_path, flatten_subpaths, flatten_subpaths_with_closed, parse_path_commands, path_bounds,
};
pub use presets::{
    SvgFlatishPreset, SvgGlassMorphPreset, SvgLiquidMorphPreset, SvgNeumorphicShadowPreset,
    SvgNeumorphismKind, SvgSkeuomorphPreset,
};
#[cfg(all(feature = "render", feature = "parallel"))]
pub use render::render_svg_artifacts;
#[cfg(feature = "render")]
pub use render::{
    SvgFontDatabase, SvgRenderCfg, SvgRenderColor, SvgRenderedImage, render_svg_artifact,
    render_svg_artifact_to_png, render_svg_artifact_with_fonts, render_svg_document,
    render_svg_document_to_png,
};
pub use svg_pack::{
    PackedSvgAsset, SvgPackArtifact, SvgPackAyahRef, SvgPackBlockEntry, SvgPackBuildCfg,
    SvgPackError, SvgPackHeader, SvgPackLookupEntry, SvgPackManifest, SvgPackManifestAsset,
    SvgPackManifestStats, SvgPackRuntime, SvgPackRuntimeCfg, build_svg_pack_from_manifest,
    build_svg_pack_from_manifest_bytes, svg_sha256_hex,
};
pub use theme::{
    SvgButtonThemeSpec, SvgComponentSize, SvgComponentState, SvgComponentTone, SvgComponentVariant,
    SvgSurfaceDefaults, SvgSurfaceStyle, SvgTheme, SvgThemeTokens,
};
pub use transform::{SvgTransformList, SvgTransformOp, parse_transform_list};
pub use ui::{
    SvgAlign, SvgAvatarPreset, SvgBadgePreset, SvgBarChartLayout, SvgBarChartPreset, SvgButtonLink,
    SvgButtonPreset, SvgCardPreset, SvgChartLegendLayout, SvgChipPreset, SvgComponentChild,
    SvgComponentScene, SvgDashboardWidgetPreset, SvgDecorativeBackgroundKind,
    SvgDecorativeBackgroundPreset, SvgDiagramCluster, SvgDiagramClusterClass,
    SvgDiagramClusterStyle, SvgDiagramEdge, SvgDiagramEdgeClass, SvgDiagramEdgeKind,
    SvgDiagramEdgeLabel, SvgDiagramEdgeStyle, SvgDiagramLayout, SvgDiagramLayoutDirection,
    SvgDiagramNode, SvgDiagramNodeClass, SvgDiagramNodeKind, SvgDiagramNodeStyle, SvgDiagramPreset,
    SvgDiagramStyleSheet, SvgDiagramTemplate, SvgDonutChartPreset, SvgDonutSegment,
    SvgHeatmapChartPreset, SvgHeroButtonAction, SvgHeroGalleryPreset, SvgHeroIllustrationPreset,
    SvgHeroLinkAction, SvgHeroStyle, SvgInputShellPreset, SvgInsets, SvgJustify,
    SvgLayoutDirection, SvgLineChartPreset, SvgMapPreset, SvgMermaidParserCfg, SvgNavbarPreset,
    SvgPolarChartPreset, SvgPolarChartSegment, SvgProgressBarPreset, SvgRadarChartPreset, SvgRect,
    SvgScatterChartPreset, SvgScatterPoint, SvgStackLayout, SvgTabsPreset, SvgTextMetrics,
    SvgTogglePreset, button_outer_shadow_filter, button_overlay_gradient, button_overlay_path,
    button_surface_gradient, button_surface_path, compose_stack, estimate_text_width,
    outer_shadow_filter, parse_mermaid_flowchart, reusable_symbols, rounded_rect_path,
    surface_gradient, text_block, wrap_text_lines,
};

#[cfg(feature = "geo-hooks")]
pub use geo_hooks::{
    SvgBooleanCfg, SvgBooleanOp, SvgStrokeCap, SvgStrokeExpandCfg, SvgStrokeJoin,
    boolean_path_sets, stroke_expand_path_set,
};
#[cfg(feature = "usvg-adapter")]
pub use usvg_adapter::{SvgUsvgWriteCfg, parse_svg_with_usvg};
