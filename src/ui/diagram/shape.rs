use super::super::core::SvgTextMetrics;
use super::super::helpers::rounded_rect_path;
use super::model::{SvgDiagramNode, SvgDiagramNodeKind, node_center};
use super::style::ResolvedNodeStyle;
use crate::SvgTheme;
use crate::{
    SvgDocumentNode, SvgError, SvgGroupNode, SvgPathArtifact, SvgPathCommand, SvgPathData,
    SvgPathWriteCfg, SvgPoint, SvgRect, SvgTextAnchor, SvgTextNode, format_num,
    serialize_path_commands,
};

pub(super) fn node_shape(
    node: &SvgDiagramNode,
    style: &ResolvedNodeStyle,
) -> Result<SvgDocumentNode, SvgError> {
    let (outline, accents) = shape_paths(node)?;
    let mut children = vec![path_node(outline, true, style)];
    for accent in accents {
        children.push(path_node(accent, false, style));
    }
    match children.len() {
        1 => Ok(children.remove(0)),
        _ => Ok(SvgDocumentNode::Group(SvgGroupNode::new(children))),
    }
}

pub(super) fn node_label(
    node: &SvgDiagramNode,
    theme: &SvgTheme,
    style: &ResolvedNodeStyle,
) -> Result<SvgDocumentNode, SvgError> {
    Ok(SvgDocumentNode::Text(
        SvgTextNode::new(
            node.x + node.width * 0.5,
            node.y + node.height * label_y_factor(node.kind),
            node.label.clone(),
        )
        .with_anchor(SvgTextAnchor::Middle)
        .with_style(
            SvgTextMetrics::body(theme)
                .to_style()
                .with_attr("font-size", "13")
                .with_attr("font-weight", style.text_weight.to_string())
                .with_attr("fill", style.text_fill.clone()),
        ),
    ))
}

pub(super) fn node_glass_overlay(
    node: &SvgDiagramNode,
    fill: &str,
    fill_opacity: f32,
) -> Result<SvgDocumentNode, SvgError> {
    Ok(SvgDocumentNode::Path(
        SvgPathArtifact::new(None, node_outline_path(node)?, true)
            .with_attr("fill", fill)
            .with_attr("fill-opacity", format_num(fill_opacity, 2))
            .with_attr("stroke", "none"),
    ))
}

fn path_node(path: SvgPathData, filled: bool, style: &ResolvedNodeStyle) -> SvgDocumentNode {
    let mut artifact = SvgPathArtifact::new(None, path, filled)
        .with_attr("stroke", style.stroke.clone())
        .with_attr("stroke-width", format_num(style.stroke_width, 2));
    if let Some(stroke_dasharray) = &style.stroke_dasharray {
        artifact = artifact.with_attr("stroke-dasharray", stroke_dasharray.clone());
    }
    artifact = if filled {
        let mut filled_artifact = artifact.with_attr("fill", style.fill.clone());
        if let Some(fill_opacity) = style.fill_opacity {
            filled_artifact =
                filled_artifact.with_attr("fill-opacity", format_num(fill_opacity, 2));
        }
        filled_artifact
    } else {
        artifact.with_attr("fill", "none")
    };
    SvgDocumentNode::Path(artifact)
}

pub(super) fn node_outline_path(node: &SvgDiagramNode) -> Result<SvgPathData, SvgError> {
    let (outline, _) = shape_paths(node)?;
    Ok(outline)
}

fn shape_paths(node: &SvgDiagramNode) -> Result<(SvgPathData, Vec<SvgPathData>), SvgError> {
    let outline = match node.kind {
        SvgDiagramNodeKind::StartEnd => rounded_rect_path(
            SvgRect::new(node.x, node.y, node.width, node.height),
            node.height * 0.5,
        )?,
        SvgDiagramNodeKind::Process => {
            rounded_rect_path(SvgRect::new(node.x, node.y, node.width, node.height), 14.0)?
        }
        SvgDiagramNodeKind::Decision => diamond_path(node)?,
        SvgDiagramNodeKind::Hexagon => hexagon_path(node)?,
        SvgDiagramNodeKind::Subroutine => {
            rounded_rect_path(SvgRect::new(node.x, node.y, node.width, node.height), 12.0)?
        }
        SvgDiagramNodeKind::Database => database_path(node)?,
        SvgDiagramNodeKind::Circle | SvgDiagramNodeKind::DoubleCircle => ellipse_path(
            node.x + node.width * 0.5,
            node.y + node.height * 0.5,
            node.width * 0.5,
            node.height * 0.5,
        )?,
        SvgDiagramNodeKind::Parallelogram => parallelogram_path(node)?,
        SvgDiagramNodeKind::Trapezoid => trapezoid_path(node)?,
    };
    let accents = match node.kind {
        SvgDiagramNodeKind::Subroutine => vec![
            vertical_line_path(node.x + line_inset(node.width), node.y, node.height)?,
            vertical_line_path(
                node.x + node.width - line_inset(node.width),
                node.y,
                node.height,
            )?,
        ],
        SvgDiagramNodeKind::Database => vec![database_top_arc_path(node)?],
        SvgDiagramNodeKind::DoubleCircle => {
            let inset = (node.width.min(node.height) * 0.12).clamp(4.0, 10.0);
            vec![ellipse_path(
                node.x + node.width * 0.5,
                node.y + node.height * 0.5,
                (node.width * 0.5 - inset).max(4.0),
                (node.height * 0.5 - inset).max(4.0),
            )?]
        }
        _ => Vec::new(),
    };
    Ok((outline, accents))
}

pub(super) fn boundary_point(node: &SvgDiagramNode, toward: SvgPoint) -> SvgPoint {
    let center = node_center(node);
    let dx = toward.x - center.x;
    let dy = toward.y - center.y;
    if dx.abs() <= f32::EPSILON && dy.abs() <= f32::EPSILON {
        return center;
    }

    match node.kind {
        SvgDiagramNodeKind::Circle
        | SvgDiagramNodeKind::DoubleCircle
        | SvgDiagramNodeKind::StartEnd => Some(ellipse_boundary(
            center,
            node.width * 0.5,
            node.height * 0.5,
            toward,
        )),
        SvgDiagramNodeKind::Process
        | SvgDiagramNodeKind::Subroutine
        | SvgDiagramNodeKind::Database => Some(rect_boundary(node, toward)),
        SvgDiagramNodeKind::Decision => polygon_boundary(&diamond_points(node), center, toward),
        SvgDiagramNodeKind::Hexagon => polygon_boundary(&hexagon_points(node), center, toward),
        SvgDiagramNodeKind::Parallelogram => {
            polygon_boundary(&parallelogram_points(node), center, toward)
        }
        SvgDiagramNodeKind::Trapezoid => polygon_boundary(&trapezoid_points(node), center, toward),
    }
    .unwrap_or_else(|| rect_boundary(node, toward))
}

fn label_y_factor(kind: SvgDiagramNodeKind) -> f32 {
    match kind {
        SvgDiagramNodeKind::Circle | SvgDiagramNodeKind::DoubleCircle => 0.53,
        SvgDiagramNodeKind::Database => 0.6,
        _ => 0.56,
    }
}

fn line_inset(width: f32) -> f32 {
    (width * 0.12).clamp(12.0, 18.0)
}

fn diamond_path(node: &SvgDiagramNode) -> Result<SvgPathData, SvgError> {
    polygon_path(&diamond_points(node))
}

fn hexagon_path(node: &SvgDiagramNode) -> Result<SvgPathData, SvgError> {
    polygon_path(&hexagon_points(node))
}

fn parallelogram_path(node: &SvgDiagramNode) -> Result<SvgPathData, SvgError> {
    polygon_path(&parallelogram_points(node))
}

fn trapezoid_path(node: &SvgDiagramNode) -> Result<SvgPathData, SvgError> {
    polygon_path(&trapezoid_points(node))
}

fn diamond_points(node: &SvgDiagramNode) -> [SvgPoint; 4] {
    let center = node_center(node);
    [
        SvgPoint::new(center.x, node.y),
        SvgPoint::new(node.x + node.width, center.y),
        SvgPoint::new(center.x, node.y + node.height),
        SvgPoint::new(node.x, center.y),
    ]
}

fn hexagon_points(node: &SvgDiagramNode) -> [SvgPoint; 6] {
    let center = node_center(node);
    let inset = (node.width * 0.16)
        .min(node.height * 0.58)
        .min(node.width * 0.28);
    [
        SvgPoint::new(node.x + inset, node.y),
        SvgPoint::new(node.x + node.width - inset, node.y),
        SvgPoint::new(node.x + node.width, center.y),
        SvgPoint::new(node.x + node.width - inset, node.y + node.height),
        SvgPoint::new(node.x + inset, node.y + node.height),
        SvgPoint::new(node.x, center.y),
    ]
}

fn parallelogram_points(node: &SvgDiagramNode) -> [SvgPoint; 4] {
    let inset = (node.width * 0.14)
        .min(node.height * 0.45)
        .clamp(10.0, node.width * 0.3);
    [
        SvgPoint::new(node.x + inset, node.y),
        SvgPoint::new(node.x + node.width, node.y),
        SvgPoint::new(node.x + node.width - inset, node.y + node.height),
        SvgPoint::new(node.x, node.y + node.height),
    ]
}

fn trapezoid_points(node: &SvgDiagramNode) -> [SvgPoint; 4] {
    let inset = (node.width * 0.18)
        .min(node.height * 0.45)
        .clamp(12.0, node.width * 0.26);
    [
        SvgPoint::new(node.x + inset, node.y),
        SvgPoint::new(node.x + node.width - inset, node.y),
        SvgPoint::new(node.x + node.width, node.y + node.height),
        SvgPoint::new(node.x, node.y + node.height),
    ]
}

fn database_path(node: &SvgDiagramNode) -> Result<SvgPathData, SvgError> {
    let ry = (node.height * 0.14).clamp(8.0, node.height * 0.26);
    let x = node.x;
    let top_y = node.y + ry;
    let bottom_y = node.y + node.height - ry;
    let k = 0.552_284_8_f32;
    serialize_path_commands(
        &[
            SvgPathCommand::MoveTo(SvgPoint::new(x, top_y)),
            SvgPathCommand::CubicTo {
                c1: SvgPoint::new(x, top_y - ry * k),
                c2: SvgPoint::new(x + node.width, top_y - ry * k),
                point: SvgPoint::new(x + node.width, top_y),
            },
            SvgPathCommand::LineTo(SvgPoint::new(x + node.width, bottom_y)),
            SvgPathCommand::CubicTo {
                c1: SvgPoint::new(x + node.width, bottom_y + ry * k),
                c2: SvgPoint::new(x, bottom_y + ry * k),
                point: SvgPoint::new(x, bottom_y),
            },
            SvgPathCommand::ClosePath,
        ],
        SvgPathWriteCfg::default(),
    )
}

fn database_top_arc_path(node: &SvgDiagramNode) -> Result<SvgPathData, SvgError> {
    let ry = (node.height * 0.14).clamp(8.0, node.height * 0.26);
    let x = node.x;
    let top_y = node.y + ry;
    let k = 0.552_284_8_f32;
    serialize_path_commands(
        &[
            SvgPathCommand::MoveTo(SvgPoint::new(x, top_y)),
            SvgPathCommand::CubicTo {
                c1: SvgPoint::new(x, top_y + ry * k),
                c2: SvgPoint::new(x + node.width, top_y + ry * k),
                point: SvgPoint::new(x + node.width, top_y),
            },
        ],
        SvgPathWriteCfg::default(),
    )
}

fn vertical_line_path(x: f32, y: f32, height: f32) -> Result<SvgPathData, SvgError> {
    serialize_path_commands(
        &[
            SvgPathCommand::MoveTo(SvgPoint::new(x, y + 8.0)),
            SvgPathCommand::LineTo(SvgPoint::new(x, y + height - 8.0)),
        ],
        SvgPathWriteCfg::default(),
    )
}

fn ellipse_path(cx: f32, cy: f32, rx: f32, ry: f32) -> Result<SvgPathData, SvgError> {
    let k = 0.552_284_8_f32;
    let p0 = SvgPoint::new(cx + rx, cy);
    let p1 = SvgPoint::new(cx, cy + ry);
    let p2 = SvgPoint::new(cx - rx, cy);
    let p3 = SvgPoint::new(cx, cy - ry);
    serialize_path_commands(
        &[
            SvgPathCommand::MoveTo(p0),
            SvgPathCommand::CubicTo {
                c1: SvgPoint::new(cx + rx, cy + ry * k),
                c2: SvgPoint::new(cx + rx * k, cy + ry),
                point: p1,
            },
            SvgPathCommand::CubicTo {
                c1: SvgPoint::new(cx - rx * k, cy + ry),
                c2: SvgPoint::new(cx - rx, cy + ry * k),
                point: p2,
            },
            SvgPathCommand::CubicTo {
                c1: SvgPoint::new(cx - rx, cy - ry * k),
                c2: SvgPoint::new(cx - rx * k, cy - ry),
                point: p3,
            },
            SvgPathCommand::CubicTo {
                c1: SvgPoint::new(cx + rx * k, cy - ry),
                c2: SvgPoint::new(cx + rx, cy - ry * k),
                point: p0,
            },
            SvgPathCommand::ClosePath,
        ],
        SvgPathWriteCfg::default(),
    )
}

fn polygon_path(points: &[SvgPoint]) -> Result<SvgPathData, SvgError> {
    let mut commands = Vec::with_capacity(points.len() + 2);
    let Some(first) = points.first().copied() else {
        return Err(SvgError::InvalidPreset("diagram"));
    };
    commands.push(SvgPathCommand::MoveTo(first));
    for point in &points[1..] {
        commands.push(SvgPathCommand::LineTo(*point));
    }
    commands.push(SvgPathCommand::ClosePath);
    serialize_path_commands(&commands, SvgPathWriteCfg::default())
}

fn ellipse_boundary(center: SvgPoint, rx: f32, ry: f32, toward: SvgPoint) -> SvgPoint {
    let dx = toward.x - center.x;
    let dy = toward.y - center.y;
    let scale = 1.0
        / ((dx * dx) / (rx * rx) + (dy * dy) / (ry * ry))
            .sqrt()
            .max(f32::EPSILON);
    SvgPoint::new(center.x + dx * scale, center.y + dy * scale)
}

fn rect_boundary(node: &SvgDiagramNode, toward: SvgPoint) -> SvgPoint {
    let center = node_center(node);
    let dx = toward.x - center.x;
    let dy = toward.y - center.y;
    let half_w = node.width * 0.5;
    let half_h = node.height * 0.5;
    let scale = 1.0 / ((dx.abs() / half_w).max(dy.abs() / half_h)).max(f32::EPSILON);
    SvgPoint::new(center.x + dx * scale, center.y + dy * scale)
}

fn polygon_boundary(points: &[SvgPoint], center: SvgPoint, toward: SvgPoint) -> Option<SvgPoint> {
    let direction = SvgPoint::new(toward.x - center.x, toward.y - center.y);
    points
        .iter()
        .copied()
        .zip(points.iter().copied().cycle().skip(1))
        .take(points.len())
        .find_map(|(start, end)| ray_segment_intersection(center, direction, start, end))
}

fn ray_segment_intersection(
    origin: SvgPoint,
    direction: SvgPoint,
    start: SvgPoint,
    end: SvgPoint,
) -> Option<SvgPoint> {
    let segment = SvgPoint::new(end.x - start.x, end.y - start.y);
    let denom = cross(direction, segment);
    if denom.abs() <= f32::EPSILON {
        return None;
    }
    let delta = SvgPoint::new(start.x - origin.x, start.y - origin.y);
    let t = cross(delta, segment) / denom;
    let u = cross(delta, direction) / denom;
    if (0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u) {
        Some(SvgPoint::new(
            origin.x + direction.x * t,
            origin.y + direction.y * t,
        ))
    } else {
        None
    }
}

fn cross(a: SvgPoint, b: SvgPoint) -> f32 {
    a.x * b.y - a.y * b.x
}

#[cfg(test)]
mod tests {
    use super::boundary_point;
    use crate::SvgPoint;

    use super::super::model::{SvgDiagramNodeKind, node};

    fn approx_eq(left: f32, right: f32) -> bool {
        (left - right).abs() <= 0.01
    }

    #[test]
    fn diamond_boundary_hits_the_true_right_vertex() {
        let node = node(
            "Valid?",
            120.0,
            60.0,
            100.0,
            68.0,
            SvgDiagramNodeKind::Decision,
        );
        let point = boundary_point(&node, SvgPoint::new(340.0, 94.0));

        assert!(approx_eq(point.x, 220.0));
        assert!(approx_eq(point.y, 94.0));
    }

    #[test]
    fn circle_boundary_respects_the_round_outline() {
        let node = node("Done", 40.0, 40.0, 88.0, 88.0, SvgDiagramNodeKind::Circle);
        let point = boundary_point(&node, SvgPoint::new(84.0, 180.0));

        assert!(approx_eq(point.x, 84.0));
        assert!(approx_eq(point.y, 128.0));
    }
}
