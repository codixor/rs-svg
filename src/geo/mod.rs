#![cfg(feature = "geo-hooks")]

use std::f64::consts::PI;

use geo::algorithm::bool_ops::BooleanOps;
use geo::algorithm::buffer::{BufferStyle, LineCap, LineJoin};
use geo::{Buffer, LineString, MultiLineString, MultiPolygon, Polygon};

use crate::{
    SvgAttr, SvgError, SvgPathArtifact, SvgPathData, SvgPathSet, flatten_subpaths_with_closed,
    format_num, parse_path_commands,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SvgBooleanOp {
    Union,
    Intersection,
    Difference,
    Xor,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SvgBooleanCfg {
    pub curve_steps: usize,
    pub precision: usize,
}

impl SvgBooleanCfg {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            curve_steps: 16,
            precision: 4,
        }
    }
}

impl Default for SvgBooleanCfg {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SvgStrokeCap {
    Round,
    Butt,
    Square,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SvgStrokeJoin {
    Round,
    Bevel,
    Miter(f32),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SvgStrokeExpandCfg {
    pub width: f32,
    pub curve_steps: usize,
    pub precision: usize,
    pub cap: SvgStrokeCap,
    pub join: SvgStrokeJoin,
}

impl SvgStrokeExpandCfg {
    #[must_use]
    pub const fn new(width: f32) -> Self {
        Self {
            width,
            curve_steps: 16,
            precision: 4,
            cap: SvgStrokeCap::Round,
            join: SvgStrokeJoin::Round,
        }
    }
}

pub fn boolean_path_sets(
    lhs: &SvgPathSet,
    rhs: &SvgPathSet,
    op: SvgBooleanOp,
    cfg: SvgBooleanCfg,
) -> Result<SvgPathSet, SvgError> {
    let lhs = path_set_to_multipolygon(lhs, cfg.curve_steps)?;
    let rhs = path_set_to_multipolygon(rhs, cfg.curve_steps)?;
    let result = match op {
        SvgBooleanOp::Union => lhs.union(&rhs),
        SvgBooleanOp::Intersection => lhs.intersection(&rhs),
        SvgBooleanOp::Difference => lhs.difference(&rhs),
        SvgBooleanOp::Xor => lhs.xor(&rhs),
    };
    multipolygon_to_path_set(&result, cfg.precision)
}

pub fn stroke_expand_path_set(
    paths: &SvgPathSet,
    cfg: SvgStrokeExpandCfg,
) -> Result<SvgPathSet, SvgError> {
    let mut lines = Vec::new();
    for path in paths.as_slice() {
        let commands = parse_path_commands(&path.data)?;
        let subpaths = flatten_subpaths_with_closed(&commands, cfg.curve_steps);
        for (points, closed) in subpaths {
            if points.len() < 2 {
                continue;
            }
            let mut coords: Vec<(f64, f64)> = points
                .iter()
                .map(|point| (point.x as f64, point.y as f64))
                .collect();
            if closed && coords.first() != coords.last() {
                coords.push(coords[0]);
            }
            lines.push(LineString::from(coords));
        }
    }
    let multiline = MultiLineString(lines);
    let round_angle = round_angle_from_curve_steps(cfg.curve_steps);
    let style = BufferStyle::new((cfg.width * 0.5) as f64)
        .line_cap(match cfg.cap {
            SvgStrokeCap::Round => LineCap::Round(round_angle),
            SvgStrokeCap::Butt => LineCap::Butt,
            SvgStrokeCap::Square => LineCap::Square,
        })
        .line_join(match cfg.join {
            SvgStrokeJoin::Round => LineJoin::Round(round_angle),
            SvgStrokeJoin::Bevel => LineJoin::Bevel,
            SvgStrokeJoin::Miter(limit) => LineJoin::Miter(limit as f64),
        });
    let buffered = multiline.buffer_with_style(style);
    multipolygon_to_path_set(&buffered, cfg.precision)
}

fn path_set_to_multipolygon(
    paths: &SvgPathSet,
    curve_steps: usize,
) -> Result<MultiPolygon<f64>, SvgError> {
    #[derive(Clone)]
    struct RingRec {
        ring: LineString<f64>,
        area: f64,
        parent: Option<usize>,
        depth: usize,
    }

    let mut rings = Vec::new();
    for path in paths.as_slice() {
        let commands = parse_path_commands(&path.data)?;
        let subpaths = flatten_subpaths_with_closed(&commands, curve_steps);
        for (points, closed) in subpaths {
            if !closed || points.len() < 4 {
                continue;
            }
            let mut coords: Vec<(f64, f64)> = points
                .iter()
                .map(|point| (point.x as f64, point.y as f64))
                .collect();
            if coords.first() != coords.last() {
                coords.push(coords[0]);
            }
            let area = signed_area(&coords);
            if area.abs() <= f64::EPSILON {
                continue;
            }
            rings.push(RingRec {
                ring: LineString::from(coords),
                area,
                parent: None,
                depth: 0,
            });
        }
    }

    let count = rings.len();
    for index in 0..count {
        let probe = sample_point(&rings[index].ring).unwrap_or((0.0, 0.0));
        let mut parent: Option<usize> = None;
        let mut parent_area = f64::INFINITY;
        for candidate in 0..count {
            if candidate == index {
                continue;
            }
            let candidate_abs_area = rings[candidate].area.abs();
            if candidate_abs_area <= rings[index].area.abs() {
                continue;
            }
            if point_in_ring(&rings[candidate].ring, probe) && candidate_abs_area < parent_area {
                parent = Some(candidate);
                parent_area = candidate_abs_area;
            }
        }
        rings[index].parent = parent;
    }

    for index in 0..count {
        let mut depth = 0usize;
        let mut cursor = rings[index].parent;
        while let Some(parent) = cursor {
            depth += 1;
            cursor = rings[parent].parent;
        }
        rings[index].depth = depth;
    }

    let mut polygons = Vec::new();
    for index in 0..count {
        if rings[index].depth % 2 != 0 {
            continue;
        }
        let exterior = orient_ring(&rings[index].ring, true);
        let mut holes = Vec::new();
        for child in 0..count {
            if rings[child].parent == Some(index) && rings[child].depth == rings[index].depth + 1 {
                holes.push(orient_ring(&rings[child].ring, false));
            }
        }
        polygons.push(Polygon::new(exterior, holes));
    }

    Ok(MultiPolygon(polygons))
}

fn round_angle_from_curve_steps(curve_steps: usize) -> f64 {
    PI / curve_steps.max(4) as f64
}

fn multipolygon_to_path_set(
    multi: &MultiPolygon<f64>,
    precision: usize,
) -> Result<SvgPathSet, SvgError> {
    let mut out = Vec::new();
    for polygon in &multi.0 {
        let data = polygon_to_path_data(polygon, precision)?;
        let mut path = SvgPathArtifact::new(None, data, true);
        path.meta.attrs.push(SvgAttr::new("fill-rule", "evenodd"));
        out.push(path);
    }
    SvgPathSet::new(out)
}

fn polygon_to_path_data(polygon: &Polygon<f64>, precision: usize) -> Result<SvgPathData, SvgError> {
    let mut out = String::new();
    append_ring(&mut out, polygon.exterior(), precision);
    for ring in polygon.interiors() {
        append_ring(&mut out, ring, precision);
    }
    SvgPathData::new(out)
}

fn append_ring(out: &mut String, ring: &LineString<f64>, precision: usize) {
    let mut points = ring.0.iter().copied();
    let Some(first) = points.next() else {
        return;
    };
    out.push('M');
    out.push_str(&format_num(first.x as f32, precision));
    out.push(' ');
    out.push_str(&format_num(first.y as f32, precision));
    for coord in points {
        out.push(' ');
        out.push('L');
        out.push_str(&format_num(coord.x as f32, precision));
        out.push(' ');
        out.push_str(&format_num(coord.y as f32, precision));
    }
    out.push(' ');
    out.push('Z');
}

fn signed_area(coords: &[(f64, f64)]) -> f64 {
    if coords.len() < 4 {
        return 0.0;
    }
    let mut area = 0.0;
    for pair in coords.windows(2) {
        let (x0, y0) = pair[0];
        let (x1, y1) = pair[1];
        area += x0 * y1 - x1 * y0;
    }
    area * 0.5
}

fn sample_point(ring: &LineString<f64>) -> Option<(f64, f64)> {
    ring.0.first().map(|coord| (coord.x, coord.y))
}

fn point_in_ring(ring: &LineString<f64>, point: (f64, f64)) -> bool {
    let (px, py) = point;
    let coords = &ring.0;
    if coords.len() < 4 {
        return false;
    }
    let mut inside = false;
    for pair in coords.windows(2) {
        let (x0, y0) = (pair[0].x, pair[0].y);
        let (x1, y1) = (pair[1].x, pair[1].y);
        let intersects = ((y0 > py) != (y1 > py))
            && (px < (x1 - x0) * (py - y0) / ((y1 - y0) + f64::EPSILON.copysign(y1 - y0)) + x0);
        if intersects {
            inside = !inside;
        }
    }
    inside
}

fn orient_ring(ring: &LineString<f64>, clockwise: bool) -> LineString<f64> {
    let area = signed_area(
        &ring
            .0
            .iter()
            .map(|coord| (coord.x, coord.y))
            .collect::<Vec<_>>(),
    );
    let should_reverse = if clockwise { area > 0.0 } else { area < 0.0 };
    if !should_reverse {
        return ring.clone();
    }
    let mut coords = ring.0.clone();
    coords.reverse();
    LineString(coords)
}
