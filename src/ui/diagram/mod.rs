//! Diagram rendering surface.
//!
//! The current implementation keeps the existing preset-based API, but is now
//! split into smaller modules so Mermaid-style parsing, layout, routing, and
//! styling can grow without turning back into one large file.

mod layout;
mod mermaid_parser;
mod model;
mod presets;
mod render;
mod router;
mod shape;
mod style;

pub use mermaid_parser::{SvgMermaidParserCfg, parse_mermaid_flowchart};
pub use model::{
    SvgDiagramCluster, SvgDiagramClusterClass, SvgDiagramClusterStyle, SvgDiagramEdge,
    SvgDiagramEdgeClass, SvgDiagramEdgeKind, SvgDiagramEdgeLabel, SvgDiagramEdgeStyle,
    SvgDiagramLayout, SvgDiagramLayoutDirection, SvgDiagramNode, SvgDiagramNodeClass,
    SvgDiagramNodeKind, SvgDiagramNodeStyle, SvgDiagramPreset, SvgDiagramStyleSheet,
    SvgDiagramTemplate,
};
