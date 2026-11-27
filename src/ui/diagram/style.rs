use crate::SvgTheme;

use super::model::{SvgDiagramCluster, SvgDiagramEdge, SvgDiagramNode, SvgDiagramStyleSheet};

pub(super) struct ResolvedNodeStyle {
    pub fill: String,
    pub fill_opacity: Option<f32>,
    pub stroke: String,
    pub stroke_width: f32,
    pub stroke_dasharray: Option<String>,
    pub text_fill: String,
    pub text_weight: u16,
}

pub(super) struct ResolvedEdgeStyle {
    pub stroke: String,
    pub stroke_width: f32,
    pub stroke_dasharray: Option<String>,
    pub label_fill: String,
    pub label_weight: u16,
}

pub(super) struct ResolvedClusterStyle {
    pub fill: String,
    pub fill_opacity: f32,
    pub stroke: String,
    pub stroke_width: f32,
    pub stroke_dasharray: Option<String>,
    pub label_fill: String,
    pub label_weight: u16,
}

pub(super) fn resolve_node_style(
    style_sheet: &SvgDiagramStyleSheet,
    node: &SvgDiagramNode,
    theme: &SvgTheme,
) -> ResolvedNodeStyle {
    let class_style = node
        .class_name
        .as_deref()
        .and_then(|name| {
            style_sheet
                .node_classes
                .iter()
                .find(|class| class.name == name)
        })
        .map(|class| &class.style);
    ResolvedNodeStyle {
        fill: class_style
            .and_then(|style| style.fill.clone())
            .unwrap_or_else(|| theme.tokens.surface.clone()),
        fill_opacity: class_style.and_then(|style| style.fill_opacity),
        stroke: class_style
            .and_then(|style| style.stroke.clone())
            .unwrap_or_else(|| theme.tokens.border.clone()),
        stroke_width: class_style
            .and_then(|style| style.stroke_width)
            .unwrap_or(theme.border_width),
        stroke_dasharray: class_style.and_then(|style| style.stroke_dasharray.clone()),
        text_fill: class_style
            .and_then(|style| style.text_fill.clone())
            .unwrap_or_else(|| theme.tokens.text.clone()),
        text_weight: class_style
            .and_then(|style| style.text_weight)
            .unwrap_or(700),
    }
}

pub(super) fn resolve_edge_style(
    style_sheet: &SvgDiagramStyleSheet,
    edge: &SvgDiagramEdge,
    theme: &SvgTheme,
) -> ResolvedEdgeStyle {
    let class_style = edge
        .class_name
        .as_deref()
        .and_then(|name| {
            style_sheet
                .edge_classes
                .iter()
                .find(|class| class.name == name)
        })
        .map(|class| &class.style);
    ResolvedEdgeStyle {
        stroke: class_style
            .and_then(|style| style.stroke.clone())
            .unwrap_or_else(|| theme.tokens.text_muted.clone()),
        stroke_width: class_style
            .and_then(|style| style.stroke_width)
            .unwrap_or(2.2),
        stroke_dasharray: class_style.and_then(|style| style.stroke_dasharray.clone()),
        label_fill: class_style
            .and_then(|style| style.label_fill.clone())
            .unwrap_or_else(|| theme.tokens.text_muted.clone()),
        label_weight: class_style
            .and_then(|style| style.label_weight)
            .unwrap_or(700),
    }
}

pub(super) fn resolve_cluster_style(
    style_sheet: &SvgDiagramStyleSheet,
    cluster: &SvgDiagramCluster,
    theme: &SvgTheme,
) -> ResolvedClusterStyle {
    let class_style = cluster
        .class_name
        .as_deref()
        .and_then(|name| {
            style_sheet
                .cluster_classes
                .iter()
                .find(|class| class.name == name)
        })
        .map(|class| &class.style);
    ResolvedClusterStyle {
        fill: class_style
            .and_then(|style| style.fill.clone())
            .unwrap_or_else(|| theme.tokens.surface_alt.clone()),
        fill_opacity: class_style
            .and_then(|style| style.fill_opacity)
            .unwrap_or(0.58),
        stroke: class_style
            .and_then(|style| style.stroke.clone())
            .unwrap_or_else(|| theme.tokens.border_soft.clone()),
        stroke_width: class_style
            .and_then(|style| style.stroke_width)
            .unwrap_or(theme.border_width),
        stroke_dasharray: class_style
            .and_then(|style| style.stroke_dasharray.clone())
            .or_else(|| Some("7 5".into())),
        label_fill: class_style
            .and_then(|style| style.label_fill.clone())
            .unwrap_or_else(|| theme.tokens.text_muted.clone()),
        label_weight: class_style
            .and_then(|style| style.label_weight)
            .unwrap_or(800),
    }
}
