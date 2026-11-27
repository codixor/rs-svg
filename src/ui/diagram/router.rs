use crate::SvgPoint;

use super::model::{SvgDiagramEdgeKind, SvgDiagramLayoutDirection, SvgDiagramNode, node_center};
use super::shape::boundary_point;

pub(super) fn route_points(
    from: &SvgDiagramNode,
    to: &SvgDiagramNode,
    kind: SvgDiagramEdgeKind,
    direction: SvgDiagramLayoutDirection,
) -> Vec<SvgPoint> {
    let from_center = node_center(from);
    let to_center = node_center(to);
    match kind {
        SvgDiagramEdgeKind::Straight => vec![
            boundary_point(from, to_center),
            boundary_point(to, from_center),
        ],
        SvgDiagramEdgeKind::Elbow => elbow_route(from, to, from_center, to_center, direction),
        SvgDiagramEdgeKind::Curved => curved_route(from, to, from_center, to_center, direction),
    }
}

pub(super) fn route_path_commands(
    from: &SvgDiagramNode,
    to: &SvgDiagramNode,
    kind: SvgDiagramEdgeKind,
    direction: SvgDiagramLayoutDirection,
) -> Vec<crate::SvgPathCommand> {
    match kind {
        SvgDiagramEdgeKind::Curved => curved_path_commands(from, to, direction),
        SvgDiagramEdgeKind::Straight | SvgDiagramEdgeKind::Elbow => {
            path_commands(&route_points(from, to, kind, direction))
        }
    }
}

pub(super) fn route_point_at(
    from: &SvgDiagramNode,
    to: &SvgDiagramNode,
    kind: SvgDiagramEdgeKind,
    direction: SvgDiagramLayoutDirection,
    position: f32,
) -> SvgPoint {
    match kind {
        SvgDiagramEdgeKind::Curved => {
            let from_center = node_center(from);
            let to_center = node_center(to);
            let start = boundary_point(from, to_center);
            let end = boundary_point(to, from_center);
            let (control_a, control_b) =
                curved_controls(start, end, from_center, to_center, direction);
            cubic_point(start, control_a, control_b, end, position.clamp(0.0, 1.0))
        }
        SvgDiagramEdgeKind::Straight | SvgDiagramEdgeKind::Elbow => {
            polyline_point(&route_points(from, to, kind, direction), position)
        }
    }
}

pub(super) fn polyline_point(points: &[SvgPoint], position: f32) -> SvgPoint {
    let clamped = position.clamp(0.0, 1.0);
    if points.is_empty() {
        return SvgPoint::new(0.0, 0.0);
    }
    if points.len() == 1 {
        return points[0];
    }

    let total = points
        .windows(2)
        .map(|segment| segment[0].distance(segment[1]))
        .sum::<f32>();
    if total <= f32::EPSILON {
        return points[0];
    }

    let target = total * clamped;
    let mut consumed = 0.0;
    for segment in points.windows(2) {
        let length = segment[0].distance(segment[1]);
        if consumed + length >= target {
            let local = ((target - consumed) / length).clamp(0.0, 1.0);
            return segment[0].lerp(segment[1], local);
        }
        consumed += length;
    }
    *points.last().unwrap_or(&points[0])
}

pub(super) fn path_commands(points: &[SvgPoint]) -> Vec<crate::SvgPathCommand> {
    let mut commands = Vec::with_capacity(points.len());
    if let Some(first) = points.first().copied() {
        commands.push(crate::SvgPathCommand::MoveTo(first));
        for point in &points[1..] {
            commands.push(crate::SvgPathCommand::LineTo(*point));
        }
    }
    commands
}

fn elbow_route(
    from: &SvgDiagramNode,
    to: &SvgDiagramNode,
    from_center: SvgPoint,
    to_center: SvgPoint,
    direction: SvgDiagramLayoutDirection,
) -> Vec<SvgPoint> {
    match direction {
        SvgDiagramLayoutDirection::LeftToRight => {
            let (bend_a, bend_b) = if to_center.x >= from_center.x {
                let bend_x = f32::midpoint(from_center.x, to_center.x);
                (
                    SvgPoint::new(bend_x, from_center.y),
                    SvgPoint::new(bend_x, to_center.y),
                )
            } else {
                let lane_x = (from.x + from.width).max(to.x + to.width) + 36.0;
                (
                    SvgPoint::new(lane_x, from_center.y),
                    SvgPoint::new(lane_x, to_center.y),
                )
            };
            vec![
                boundary_point(from, bend_a),
                bend_a,
                bend_b,
                boundary_point(to, bend_b),
            ]
        }
        SvgDiagramLayoutDirection::TopToBottom => {
            let (bend_a, bend_b) = if to_center.y >= from_center.y {
                let bend_y = f32::midpoint(from_center.y, to_center.y);
                (
                    SvgPoint::new(from_center.x, bend_y),
                    SvgPoint::new(to_center.x, bend_y),
                )
            } else {
                let lane_y = (from.y + from.height).max(to.y + to.height) + 36.0;
                (
                    SvgPoint::new(from_center.x, lane_y),
                    SvgPoint::new(to_center.x, lane_y),
                )
            };
            vec![
                boundary_point(from, bend_a),
                bend_a,
                bend_b,
                boundary_point(to, bend_b),
            ]
        }
    }
}

fn curved_route(
    from: &SvgDiagramNode,
    to: &SvgDiagramNode,
    from_center: SvgPoint,
    to_center: SvgPoint,
    direction: SvgDiagramLayoutDirection,
) -> Vec<SvgPoint> {
    let start = boundary_point(from, to_center);
    let end = boundary_point(to, from_center);
    let (control_a, control_b) = curved_controls(start, end, from_center, to_center, direction);
    vec![start, control_a, control_b, end]
}

fn curved_path_commands(
    from: &SvgDiagramNode,
    to: &SvgDiagramNode,
    direction: SvgDiagramLayoutDirection,
) -> Vec<crate::SvgPathCommand> {
    let from_center = node_center(from);
    let to_center = node_center(to);
    let start = boundary_point(from, to_center);
    let end = boundary_point(to, from_center);
    let (control_a, control_b) = curved_controls(start, end, from_center, to_center, direction);
    vec![
        crate::SvgPathCommand::MoveTo(start),
        crate::SvgPathCommand::CubicTo {
            c1: control_a,
            c2: control_b,
            point: end,
        },
    ]
}

fn curved_controls(
    start: SvgPoint,
    end: SvgPoint,
    from_center: SvgPoint,
    to_center: SvgPoint,
    direction: SvgDiagramLayoutDirection,
) -> (SvgPoint, SvgPoint) {
    match direction {
        SvgDiagramLayoutDirection::LeftToRight => {
            if to_center.x >= from_center.x {
                let bend = ((end.x - start.x).abs() * 0.38).max(28.0);
                (
                    SvgPoint::new(start.x + bend, start.y),
                    SvgPoint::new(end.x - bend, end.y),
                )
            } else {
                let lane_y = if start.y <= end.y {
                    start.y.min(end.y) - 64.0
                } else {
                    start.y.max(end.y) + 64.0
                };
                (
                    SvgPoint::new(start.x + 44.0, lane_y),
                    SvgPoint::new(end.x - 44.0, lane_y),
                )
            }
        }
        SvgDiagramLayoutDirection::TopToBottom => {
            if to_center.y >= from_center.y {
                let bend = ((end.y - start.y).abs() * 0.38).max(28.0);
                (
                    SvgPoint::new(start.x, start.y + bend),
                    SvgPoint::new(end.x, end.y - bend),
                )
            } else {
                let lane_x = if start.x <= end.x {
                    start.x.min(end.x) - 64.0
                } else {
                    start.x.max(end.x) + 64.0
                };
                (
                    SvgPoint::new(lane_x, start.y + 44.0),
                    SvgPoint::new(lane_x, end.y - 44.0),
                )
            }
        }
    }
}

fn cubic_point(
    start: SvgPoint,
    control_a: SvgPoint,
    control_b: SvgPoint,
    end: SvgPoint,
    progress: f32,
) -> SvgPoint {
    let one_minus_progress = 1.0 - progress;
    let start_weight = one_minus_progress * one_minus_progress * one_minus_progress;
    let control_a_weight = 3.0 * one_minus_progress * one_minus_progress * progress;
    let control_b_weight = 3.0 * one_minus_progress * progress * progress;
    let end_weight = progress * progress * progress;
    SvgPoint::new(
        start.x * start_weight
            + control_a.x * control_a_weight
            + control_b.x * control_b_weight
            + end.x * end_weight,
        start.y * start_weight
            + control_a.y * control_a_weight
            + control_b.y * control_b_weight
            + end.y * end_weight,
    )
}

#[cfg(test)]
mod tests {
    use super::{route_path_commands, route_point_at, route_points};
    use crate::SvgPoint;

    use super::super::model::{
        SvgDiagramEdgeKind, SvgDiagramLayoutDirection, SvgDiagramNodeKind, node,
    };

    fn approx_eq(left: f32, right: f32) -> bool {
        (left - right).abs() <= 0.01
    }

    #[test]
    fn backward_elbow_routes_outside_the_rightmost_lane() {
        let from = node(
            "Ship",
            404.0,
            82.0,
            106.0,
            46.0,
            SvgDiagramNodeKind::StartEnd,
        );
        let to = node(
            "Review",
            224.0,
            82.0,
            116.0,
            46.0,
            SvgDiagramNodeKind::Process,
        );
        let points = route_points(
            &from,
            &to,
            SvgDiagramEdgeKind::Elbow,
            SvgDiagramLayoutDirection::LeftToRight,
        );

        assert_eq!(points.len(), 4);
        assert!(points[1].x > from.x + from.width);
        assert!(points[1].x > to.x + to.width);
        assert!(approx_eq(points[1].x, points[2].x));
    }

    #[test]
    fn top_to_bottom_elbow_uses_a_shared_horizontal_bend() {
        let from = node(
            "Start",
            50.0,
            30.0,
            100.0,
            46.0,
            SvgDiagramNodeKind::StartEnd,
        );
        let to = node(
            "Next",
            240.0,
            160.0,
            120.0,
            46.0,
            SvgDiagramNodeKind::Process,
        );
        let points = route_points(
            &from,
            &to,
            SvgDiagramEdgeKind::Elbow,
            SvgDiagramLayoutDirection::TopToBottom,
        );

        assert_eq!(points.len(), 4);
        assert!(approx_eq(points[1].y, points[2].y));
        assert!(points[0].y < points[3].y);
        let _ = SvgPoint::new(points[1].x, points[1].y);
    }

    #[test]
    fn curved_routes_emit_a_cubic_segment() {
        let from = node(
            "Fetch",
            36.0,
            80.0,
            110.0,
            46.0,
            SvgDiagramNodeKind::StartEnd,
        );
        let to = node(
            "Serve",
            548.0,
            80.0,
            112.0,
            46.0,
            SvgDiagramNodeKind::StartEnd,
        );
        let commands = route_path_commands(
            &from,
            &to,
            SvgDiagramEdgeKind::Curved,
            SvgDiagramLayoutDirection::LeftToRight,
        );

        assert_eq!(commands.len(), 2);
        assert!(matches!(commands[1], crate::SvgPathCommand::CubicTo { .. }));
    }

    #[test]
    fn curved_midpoint_tracks_the_curve_body() {
        let from = node(
            "Ship",
            404.0,
            82.0,
            106.0,
            46.0,
            SvgDiagramNodeKind::StartEnd,
        );
        let to = node(
            "Review",
            224.0,
            82.0,
            116.0,
            46.0,
            SvgDiagramNodeKind::Process,
        );
        let point = route_point_at(
            &from,
            &to,
            SvgDiagramEdgeKind::Curved,
            SvgDiagramLayoutDirection::LeftToRight,
            0.5,
        );

        assert!(point.x > to.x + to.width);
        assert!(point.x < from.x);
        assert!(point.y < from.y);
    }
}
