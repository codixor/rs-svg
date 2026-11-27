use super::super::core::{SvgComponentScene, SvgTextMetrics, estimate_text_width};
use super::super::helpers::{outer_shadow_filter, rounded_rect_path};
use super::layout::layout_nodes;
use super::model::{
    SvgDiagramCluster, SvgDiagramEdge, SvgDiagramEdgeLabel, SvgDiagramLayoutDirection,
    SvgDiagramNode, SvgDiagramPreset,
};
use super::router::{route_path_commands, route_point_at, route_points};
use super::shape::{node_glass_overlay, node_label, node_outline_path, node_shape};
use super::style::{resolve_cluster_style, resolve_edge_style, resolve_node_style};
use crate::SvgTheme;
use crate::{
    SvgDefs, SvgDocument, SvgDocumentNode, SvgError, SvgGradientStop, SvgGroupNode,
    SvgLinearGradientDef, SvgNodeStyle, SvgPathArtifact, SvgPathCommand, SvgPathWriteCfg, SvgPoint,
    SvgRect, SvgTextAnchor, SvgTextNode, format_num, serialize_path_commands,
};

impl SvgDiagramPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        if self.nodes.is_empty() {
            return Err(SvgError::InvalidPreset("diagram"));
        }

        let nodes = layout_nodes(self)?;
        let mut group = SvgGroupNode::new(Vec::new());
        for cluster in &self.clusters {
            group.children.push(cluster_node(
                cluster,
                &nodes,
                &self.style_sheet,
                &self.theme,
            )?);
        }
        for edge in &self.edges {
            let Some(from) = nodes.get(edge.from) else {
                return Err(SvgError::InvalidPreset("diagram"));
            };
            let Some(to) = nodes.get(edge.to) else {
                return Err(SvgError::InvalidPreset("diagram"));
            };
            let edge_style = resolve_edge_style(&self.style_sheet, edge, &self.theme);
            group.children.push(edge_node(
                from,
                to,
                edge,
                self.layout.direction,
                &edge_style,
            )?);
            if let Some(label) = &edge.label {
                group.children.push(edge_label_node(
                    from,
                    to,
                    edge,
                    self.layout.direction,
                    label,
                    &edge_style,
                    &self.theme,
                )?);
            }
        }

        for node in &nodes {
            let node_style = resolve_node_style(&self.style_sheet, node, &self.theme);
            group
                .children
                .push(node_node(node, &node_style, &self.theme)?);
        }

        Ok(SvgComponentScene::new(self.width, self.height)?
            .with_defs(diagram_defs(&self.theme))
            .with_attr("data-svg-surface", "diagram")
            .with_attr("data-svg-theme", self.theme.name.clone())
            .with_node(SvgDocumentNode::Group(group))
            .to_document())
    }
}

fn edge_node(
    from: &SvgDiagramNode,
    to: &SvgDiagramNode,
    edge: &SvgDiagramEdge,
    direction: SvgDiagramLayoutDirection,
    style: &super::style::ResolvedEdgeStyle,
) -> Result<SvgDocumentNode, SvgError> {
    let points = route_points(from, to, edge.kind, direction);
    let data = serialize_path_commands(
        &route_path_commands(from, to, edge.kind, direction),
        SvgPathWriteCfg::default(),
    )?;
    let shadow = SvgPathArtifact::new(None, data.clone(), false)
        .with_attr("fill", "none")
        .with_attr("stroke", "#0F172A")
        .with_attr("stroke-opacity", "0.12")
        .with_attr("stroke-width", format_num(style.stroke_width + 2.4, 2))
        .with_attr("stroke-linecap", "round")
        .with_attr("stroke-linejoin", "round");
    let mut path = SvgPathArtifact::new(None, data, false)
        .with_attr("fill", "none")
        .with_attr("stroke", style.stroke.clone())
        .with_attr("stroke-width", format_num(style.stroke_width, 2))
        .with_attr("stroke-linecap", "round")
        .with_attr("stroke-linejoin", "round");
    if let Some(stroke_dasharray) = &style.stroke_dasharray {
        path = path.with_attr("stroke-dasharray", stroke_dasharray.clone());
    }
    let mut group = SvgGroupNode::new(vec![
        SvgDocumentNode::Path(shadow),
        SvgDocumentNode::Path(path),
    ]);
    let arrow_from = points
        .get(points.len().saturating_sub(2))
        .copied()
        .unwrap_or(points[0]);
    let arrow_to = points.last().copied().unwrap_or(points[0]);
    group
        .children
        .push(arrow_head(arrow_from, arrow_to, style)?);
    Ok(SvgDocumentNode::Group(group))
}

fn arrow_head(
    from: SvgPoint,
    to: SvgPoint,
    style: &super::style::ResolvedEdgeStyle,
) -> Result<SvgDocumentNode, SvgError> {
    let size = 8.0;
    let dx = to.x - from.x;
    let dy = to.y - from.y;
    let length = (dx * dx + dy * dy).sqrt().max(1.0);
    let ux = dx / length;
    let uy = dy / length;
    let px = -uy;
    let py = ux;
    let left = SvgPoint::new(
        to.x - ux * size + px * size * 0.55,
        to.y - uy * size + py * size * 0.55,
    );
    let right = SvgPoint::new(
        to.x - ux * size - px * size * 0.55,
        to.y - uy * size - py * size * 0.55,
    );
    let data = serialize_path_commands(
        &[
            SvgPathCommand::MoveTo(left),
            SvgPathCommand::LineTo(to),
            SvgPathCommand::LineTo(right),
        ],
        SvgPathWriteCfg::default(),
    )?;
    Ok(SvgDocumentNode::Path(
        SvgPathArtifact::new(None, data, false)
            .with_attr("fill", "none")
            .with_attr("stroke", style.stroke.clone())
            .with_attr("stroke-width", format_num(style.stroke_width, 2))
            .with_attr("stroke-linecap", "round")
            .with_attr("stroke-linejoin", "round"),
    ))
}

fn edge_label_node(
    from: &SvgDiagramNode,
    to: &SvgDiagramNode,
    edge: &SvgDiagramEdge,
    direction: SvgDiagramLayoutDirection,
    label: &SvgDiagramEdgeLabel,
    style: &super::style::ResolvedEdgeStyle,
    theme: &SvgTheme,
) -> Result<SvgDocumentNode, SvgError> {
    let point = route_point_at(from, to, edge.kind, direction, label.position);
    let (dx, dy) = label_offset(direction);
    let x = point.x + dx + label.dx;
    let y = point.y + dy + label.dy;
    let metrics = SvgTextMetrics::caption(theme);
    let chip_width = estimate_text_width(&label.text, &metrics) + 18.0;
    let chip_rect = SvgRect::new(x - chip_width * 0.5, y - 14.0, chip_width, 22.0);
    let chip = SvgDocumentNode::Path(
        SvgPathArtifact::new(None, rounded_rect_path(chip_rect, 11.0)?, true)
            .with_attr("fill", theme.tokens.surface.clone())
            .with_attr("fill-opacity", "0.82")
            .with_attr("stroke", theme.tokens.border_soft.clone())
            .with_attr("stroke-width", "1")
            .with_attr("filter", "url(#diagram-cluster-shadow)"),
    );
    let text = SvgDocumentNode::Text(
        SvgTextNode::new(x, y, label.text.clone())
            .with_anchor(SvgTextAnchor::Middle)
            .with_style(
                metrics
                    .to_style()
                    .with_attr("font-size", "12")
                    .with_attr("font-weight", style.label_weight.to_string())
                    .with_attr("fill", style.label_fill.clone()),
            ),
    );
    Ok(SvgDocumentNode::Group(SvgGroupNode::new(vec![chip, text])))
}

fn label_offset(direction: SvgDiagramLayoutDirection) -> (f32, f32) {
    match direction {
        SvgDiagramLayoutDirection::LeftToRight => (0.0, -10.0),
        SvgDiagramLayoutDirection::TopToBottom => (12.0, -4.0),
    }
}

fn cluster_node(
    cluster: &SvgDiagramCluster,
    nodes: &[SvgDiagramNode],
    style_sheet: &super::model::SvgDiagramStyleSheet,
    theme: &SvgTheme,
) -> Result<SvgDocumentNode, SvgError> {
    let style = resolve_cluster_style(style_sheet, cluster, theme);
    let frame = cluster_frame(cluster, nodes).ok_or(SvgError::InvalidPreset("diagram"))?;
    let outline = rounded_rect_path(frame, cluster.radius)?;
    let label = SvgDocumentNode::Text(
        SvgTextNode::new(frame.x + 16.0, frame.y + 22.0, cluster.label.clone()).with_style(
            SvgTextMetrics::caption(theme)
                .to_style()
                .with_attr("font-size", "12")
                .with_attr("font-weight", style.label_weight.to_string())
                .with_attr("fill", style.label_fill.clone()),
        ),
    );
    let mut path = SvgPathArtifact::new(None, outline.clone(), true)
        .with_attr("fill", style.fill.clone())
        .with_attr("fill-opacity", format_num(style.fill_opacity, 2))
        .with_attr("stroke", style.stroke.clone())
        .with_attr("stroke-width", format_num(style.stroke_width, 2));
    if let Some(stroke_dasharray) = &style.stroke_dasharray {
        path = path.with_attr("stroke-dasharray", stroke_dasharray.clone());
    }
    let gloss = SvgDocumentNode::Path(
        SvgPathArtifact::new(None, outline, true)
            .with_attr("fill", "url(#diagram-cluster-glass)")
            .with_attr("fill-opacity", "0.72")
            .with_attr("stroke", "none"),
    );
    Ok(SvgDocumentNode::Group(
        SvgGroupNode::new(vec![SvgDocumentNode::Path(path), gloss, label])
            .with_style(SvgNodeStyle::new().with_attr("filter", "url(#diagram-cluster-shadow)")),
    ))
}

fn node_node(
    node: &SvgDiagramNode,
    style: &super::style::ResolvedNodeStyle,
    theme: &SvgTheme,
) -> Result<SvgDocumentNode, SvgError> {
    let surface = SvgDocumentNode::Group(
        SvgGroupNode::new(vec![
            node_shape(node, style)?,
            node_glass_overlay(node, "url(#diagram-node-glass)", 0.7)?,
            node_top_edge_glow(node)?,
        ])
        .with_style(SvgNodeStyle::new().with_attr("filter", "url(#diagram-node-shadow)")),
    );
    Ok(SvgDocumentNode::Group(SvgGroupNode::new(vec![
        surface,
        node_label(node, theme, style)?,
    ])))
}

fn node_top_edge_glow(node: &SvgDiagramNode) -> Result<SvgDocumentNode, SvgError> {
    Ok(SvgDocumentNode::Path(
        SvgPathArtifact::new(None, node_outline_path(node)?, false)
            .with_attr("fill", "none")
            .with_attr("stroke", "#FFFFFF")
            .with_attr("stroke-opacity", "0.55")
            .with_attr("stroke-width", "1.1")
            .with_attr("stroke-linecap", "round")
            .with_attr("stroke-linejoin", "round"),
    ))
}

fn diagram_defs(theme: &SvgTheme) -> SvgDefs {
    let mut defs = SvgDefs::default();
    defs.filters
        .push(outer_shadow_filter("diagram-node-shadow", theme));
    defs.filters.push(
        outer_shadow_filter("diagram-cluster-shadow", theme)
            .with_attr("color-interpolation-filters", "sRGB"),
    );
    defs.linear_gradients.push(
        SvgLinearGradientDef::new("diagram-node-glass")
            .with_coords("0%", "0%", "0%", "100%")
            .with_stop(SvgGradientStop::new("0%", "#ffffff").with_opacity(0.42))
            .with_stop(SvgGradientStop::new("40%", "#ffffff").with_opacity(0.14))
            .with_stop(SvgGradientStop::new("100%", "#ffffff").with_opacity(0.02)),
    );
    defs.linear_gradients.push(
        SvgLinearGradientDef::new("diagram-cluster-glass")
            .with_coords("0%", "0%", "0%", "100%")
            .with_stop(SvgGradientStop::new("0%", "#ffffff").with_opacity(0.22))
            .with_stop(SvgGradientStop::new("48%", "#ffffff").with_opacity(0.08))
            .with_stop(SvgGradientStop::new("100%", "#ffffff").with_opacity(0.01)),
    );
    defs
}

fn cluster_frame(cluster: &SvgDiagramCluster, nodes: &[SvgDiagramNode]) -> Option<SvgRect> {
    let mut cluster_nodes = cluster.nodes.iter().filter_map(|index| nodes.get(*index));
    let first = cluster_nodes.next()?;
    let mut min_x = first.x;
    let mut min_y = first.y;
    let mut max_x = first.x + first.width;
    let mut max_y = first.y + first.height;
    for node in cluster_nodes {
        min_x = min_x.min(node.x);
        min_y = min_y.min(node.y);
        max_x = max_x.max(node.x + node.width);
        max_y = max_y.max(node.y + node.height);
    }
    let top_padding = cluster.padding_y + 20.0;
    Some(SvgRect::new(
        min_x - cluster.padding_x,
        min_y - top_padding,
        (max_x - min_x) + cluster.padding_x * 2.0,
        (max_y - min_y) + top_padding + cluster.padding_y,
    ))
}
