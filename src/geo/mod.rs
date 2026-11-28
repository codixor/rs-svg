#![cfg(feature = "geo-hooks")]

use std::f64::consts::PI;

use geo::algorithm::bool_ops::{BooleanOps, FillRule, unary_union};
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
    let empty = MultiPolygon::new(Vec::new());
    let mut elements = Vec::with_capacity(paths.len());
    for path in paths.as_slice() {
        let commands = parse_path_commands(&path.data)?;
        let mut contours = Vec::new();
        for (points, _) in flatten_subpaths_with_closed(&commands, curve_steps) {
            if points.len() < 3 {
                continue;
            }
            // SVG fills open contours as though closed. Polygon::new closes the ring
            // while preserving its original winding, including self-intersections.
            let ring =
                LineString::from_iter(points.into_iter().map(|p| (f64::from(p.x), f64::from(p.y))));
            contours.push(Polygon::new(ring, Vec::new()));
        }
        let rule = match path.meta.presentation_value("fill-rule") {
            Some("evenodd") => FillRule::EvenOdd,
            _ => FillRule::NonZero,
        };
        // Resolve all crossings within this one element first. The normalized
        // polygons then have consistent winding and separate elements add coverage.
        elements.push(MultiPolygon::new(contours).union_with_fill_rule(&empty, rule));
    }
    Ok(unary_union(&elements))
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
