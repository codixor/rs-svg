use core::fmt::Write;

use crate::{
    SvgBounds, SvgError, SvgPathArtifact, SvgPathData, SvgPathSet, SvgPoint, flatten_path,
    flatten_subpaths, parse_path_commands, saturate_unit,
};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SvgMorphName(String);

impl SvgMorphName {
    pub fn new(value: impl AsRef<str>) -> Result<Self, SvgError> {
        let value = value.as_ref().trim();
        if value.is_empty() {
            Err(SvgError::EmptySourceName)
        } else {
            Ok(Self(value.to_string()))
        }
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SvgMorphEmitMode {
    Polyline,
    Cubic,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SvgMorphCfg {
    pub points: usize,
    pub curve_steps: usize,
    pub close_if_near: bool,
    pub close_epsilon: f32,
    pub emit: SvgMorphEmitMode,
    pub cubic_tension: f32,
    pub align_direction: bool,
    pub rotate_start: bool,
}

impl SvgMorphCfg {
    #[must_use]
    pub fn new() -> Self {
        Self {
            points: 128,
            curve_steps: 16,
            close_if_near: true,
            close_epsilon: 0.75,
            emit: SvgMorphEmitMode::Polyline,
            cubic_tension: 0.5,
            align_direction: true,
            rotate_start: true,
        }
    }
}

impl Default for SvgMorphCfg {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgMorphArtifact {
    pub name: Option<SvgMorphName>,
    pub from: SvgPathSet,
    pub to: SvgPathSet,
    pub normalized: bool,
}

impl SvgMorphArtifact {
    pub fn new(
        name: Option<SvgMorphName>,
        from: SvgPathSet,
        to: SvgPathSet,
        normalized: bool,
    ) -> Result<Self, SvgError> {
        if from.len() != to.len() {
            return Err(SvgError::MorphPathCountMismatch {
                from: from.len(),
                to: to.len(),
            });
        }

        Ok(Self {
            name,
            from,
            to,
            normalized,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgMorphFrame {
    pub name: Option<SvgMorphName>,
    pub progress: f32,
    pub bounds: Option<SvgBounds>,
    pub paths: SvgPathSet,
}

impl SvgMorphFrame {
    #[must_use]
    pub fn new(
        name: Option<SvgMorphName>,
        progress: f32,
        bounds: Option<SvgBounds>,
        paths: SvgPathSet,
    ) -> Self {
        Self {
            name,
            progress,
            bounds,
            paths,
        }
    }
}

#[derive(Clone, Debug)]
struct MorphSubpair {
    from: Vec<SvgPoint>,
    to: Vec<SvgPoint>,
    closed: bool,
}

pub fn morph_frame(
    artifact: &SvgMorphArtifact,
    progress: f32,
    cfg: SvgMorphCfg,
) -> Result<SvgMorphFrame, SvgError> {
    let progress = saturate_unit(progress);
    let mut morphed_paths = Vec::with_capacity(artifact.from.len());
    let mut all_points = Vec::new();

    for (index, (from, to)) in artifact
        .from
        .as_slice()
        .iter()
        .zip(artifact.to.as_slice().iter())
        .enumerate()
    {
        let (path, points) = morph_path_artifact(index, from, to, progress, cfg)?;
        all_points.extend(points);
        morphed_paths.push(path);
    }

    let bounds = SvgBounds::from_points(&all_points);
    let paths = SvgPathSet::new(morphed_paths)?;
    Ok(SvgMorphFrame::new(
        artifact.name.clone(),
        progress,
        bounds,
        paths,
    ))
}

#[must_use]
pub fn resample_polyline(polyline: &[SvgPoint], points: usize) -> Vec<SvgPoint> {
    let points = points.max(2);
    if polyline.is_empty() {
        return Vec::new();
    }
    if polyline.len() == 1 {
        return vec![polyline[0]; points];
    }

    let mut distance = Vec::with_capacity(polyline.len());
    distance.push(0.0f32);
    for index in 1..polyline.len() {
        distance.push(distance[index - 1] + polyline[index - 1].distance(polyline[index]));
    }

    let total = *distance.last().unwrap_or(&0.0);
    if total <= f32::EPSILON {
        return vec![polyline[0]; points];
    }

    let step = total / (points.saturating_sub(1) as f32);
    let mut output = Vec::with_capacity(points);
    let mut target = 0.0f32;
    let mut segment = 1usize;

    output.push(polyline[0]);
    for _ in 1..points.saturating_sub(1) {
        target += step;
        while segment < distance.len() && distance[segment] < target {
            segment += 1;
        }

        if segment >= distance.len() {
            output.push(*polyline.last().unwrap_or(&polyline[0]));
            continue;
        }

        let previous = segment - 1;
        let d0 = distance[previous];
        let d1 = distance[segment];
        let t = if (d1 - d0).abs() <= f32::EPSILON {
            0.0
        } else {
            (target - d0) / (d1 - d0)
        };
        output.push(polyline[previous].lerp(polyline[segment], t));
    }
    output.push(*polyline.last().unwrap_or(&polyline[0]));
    output
}

pub fn emit_polyline_path_data(points: &[SvgPoint], closed: bool) -> Result<SvgPathData, SvgError> {
    if points.is_empty() {
        return Err(SvgError::EmptyPathData);
    }

    let mut output = String::new();
    push_command(&mut output, "M", points[0]);
    for point in &points[1..] {
        push_command(&mut output, "L", *point);
    }
    if closed {
        output.push('Z');
    }

    SvgPathData::new(output)
}

pub fn emit_cubic_path_data(
    points: &[SvgPoint],
    closed: bool,
    tension: f32,
) -> Result<SvgPathData, SvgError> {
    match points {
        [] => return Err(SvgError::EmptyPathData),
        [point] => {
            let mut output = String::new();
            push_command(&mut output, "M", *point);
            return SvgPathData::new(output);
        }
        _ => {}
    }

    let mut output = String::new();
    let tension = tension.clamp(0.0, 1.0);
    push_command(&mut output, "M", points[0]);
    for index in 0..points.len() - 1 {
        let p0 = knot(points, index as isize - 1, closed);
        let p1 = knot(points, index as isize, closed);
        let p2 = knot(points, index as isize + 1, closed);
        let p3 = knot(points, index as isize + 2, closed);
        let (c1, c2) = catmull_rom_to_cubic(p0, p1, p2, p3, tension);
        push_cubic(&mut output, c1, c2, p2);
    }
    if closed {
        output.push('Z');
    }

    SvgPathData::new(output)
}

fn morph_path_artifact(
    index: usize,
    from: &SvgPathArtifact,
    to: &SvgPathArtifact,
    progress: f32,
    cfg: SvgMorphCfg,
) -> Result<(SvgPathArtifact, Vec<SvgPoint>), SvgError> {
    let from_commands = parse_path_commands(&from.data)?;
    let to_commands = parse_path_commands(&to.data)?;
    let subpairs = build_subpairs(
        &from_commands,
        &to_commands,
        from.closed,
        to.closed,
        index,
        cfg,
    )?;

    let mut morphed_points = Vec::new();
    let mut segments = Vec::with_capacity(subpairs.len());
    let mut closed = false;

    for subpair in &subpairs {
        let points = interpolate_points(&subpair.from, &subpair.to, progress);
        if !points.is_empty() {
            morphed_points.extend(points.iter().copied());
            let data = match cfg.emit {
                SvgMorphEmitMode::Polyline => emit_polyline_path_data(&points, subpair.closed)?,
                SvgMorphEmitMode::Cubic => {
                    emit_cubic_path_data(&points, subpair.closed, cfg.cubic_tension)?
                }
            };
            segments.push(data);
            closed |= subpair.closed;
        }
    }

    let data = join_path_segments(&segments)?;
    let id = to.id.clone().or_else(|| from.id.clone());
    Ok((SvgPathArtifact::new(id, data, closed), morphed_points))
}

fn build_subpairs(
    from_commands: &[crate::SvgPathCommand],
    to_commands: &[crate::SvgPathCommand],
    from_closed: bool,
    to_closed: bool,
    index: usize,
    cfg: SvgMorphCfg,
) -> Result<Vec<MorphSubpair>, SvgError> {
    let from_subpaths = flatten_subpaths(from_commands, cfg.curve_steps);
    let to_subpaths = flatten_subpaths(to_commands, cfg.curve_steps);
    let fallback_single = from_subpaths.is_empty()
        || to_subpaths.is_empty()
        || from_subpaths.len() != to_subpaths.len();

    if fallback_single {
        let from = flatten_path(from_commands, cfg.curve_steps);
        let to = flatten_path(to_commands, cfg.curve_steps);
        if from.len() < 2 || to.len() < 2 {
            return Err(SvgError::MorphInsufficientGeometry(index));
        }

        let mut from = resample_polyline(&from, cfg.points.max(2));
        let mut to = resample_polyline(&to, cfg.points.max(2));
        let closed = infer_closed(&from, &to, from_closed, to_closed, cfg);
        align_pair(&mut from, &mut to, closed, cfg);

        return Ok(vec![MorphSubpair { from, to, closed }]);
    }

    let total = from_subpaths
        .iter()
        .map(|path| polyline_length(path))
        .sum::<f32>()
        .max(f32::EPSILON);
    // Every subpath needs both endpoints, even when the requested budget is smaller.
    let extra = cfg.points.saturating_sub(2 * from_subpaths.len());
    let mut remaining_extra = extra;
    let mut output = Vec::with_capacity(from_subpaths.len());

    for (subpath_index, (from, to)) in from_subpaths.iter().zip(to_subpaths.iter()).enumerate() {
        if from.len() < 2 || to.len() < 2 {
            return Err(SvgError::MorphInsufficientGeometry(index));
        }

        let share = if subpath_index + 1 == from_subpaths.len() {
            remaining_extra
        } else {
            let share = (polyline_length(from) / total) * extra as f32;
            (share.round() as usize).min(remaining_extra)
        };
        remaining_extra -= share;
        let points = 2 + share;

        let mut from = resample_polyline(from, points);
        let mut to = resample_polyline(to, points);
        let closed = infer_closed(&from, &to, from_closed, to_closed, cfg);
        align_pair(&mut from, &mut to, closed, cfg);
        output.push(MorphSubpair { from, to, closed });
    }

    Ok(output)
}

fn infer_closed(
    from: &[SvgPoint],
    to: &[SvgPoint],
    from_closed: bool,
    to_closed: bool,
    cfg: SvgMorphCfg,
) -> bool {
    from_closed
        || to_closed
        || (cfg.close_if_near
            && endpoints_within(from, cfg.close_epsilon)
            && endpoints_within(to, cfg.close_epsilon))
}

fn endpoints_within(points: &[SvgPoint], epsilon: f32) -> bool {
    points
        .first()
        .zip(points.last())
        .is_some_and(|(first, last)| first.distance(*last) <= epsilon)
}

fn align_pair(from: &mut Vec<SvgPoint>, to: &mut Vec<SvgPoint>, closed: bool, cfg: SvgMorphCfg) {
    if cfg.align_direction {
        align_direction_pair(from, to, closed);
    }
    if cfg.rotate_start && closed {
        rotate_to_best_match(from, to);
    }
}

fn interpolate_points(from: &[SvgPoint], to: &[SvgPoint], progress: f32) -> Vec<SvgPoint> {
    from.iter()
        .zip(to.iter())
        .map(|(from, to)| from.lerp(*to, progress))
        .collect()
}

fn join_path_segments(segments: &[SvgPathData]) -> Result<SvgPathData, SvgError> {
    let joined = segments
        .iter()
        .map(SvgPathData::as_str)
        .collect::<Vec<_>>()
        .join(" ");
    SvgPathData::new(joined)
}

fn polyline_length(points: &[SvgPoint]) -> f32 {
    if points.len() < 2 {
        return 0.0;
    }

    let mut total = 0.0;
    for index in 1..points.len() {
        total += points[index - 1].distance(points[index]);
    }
    total
}

fn align_direction_pair(from: &mut [SvgPoint], to: &mut [SvgPoint], closed: bool) {
    if !closed || from.len() < 3 || to.len() < 3 {
        return;
    }

    let from_area = signed_area(from);
    let to_area = signed_area(to);
    if from_area == 0.0 || to_area == 0.0 {
        return;
    }

    if (from_area > 0.0) != (to_area > 0.0) {
        to.reverse();
    }
}

fn rotate_to_best_match(from: &mut Vec<SvgPoint>, to: &mut Vec<SvgPoint>) {
    let len = from.len().min(to.len());
    if len < 3 {
        return;
    }

    from.truncate(len);
    to.truncate(len);

    let from_closed = endpoints_within(from, f32::EPSILON);
    let to_closed = endpoints_within(to, f32::EPSILON);
    let (from_core, from_tail) = if from_closed && len > 2 {
        (&from[..len - 1], true)
    } else {
        (&from[..], false)
    };
    let (to_core, to_tail) = if to_closed && len > 2 {
        (&to[..len - 1], true)
    } else {
        (&to[..], false)
    };
    if !from_tail || !to_tail || from_core.len() != to_core.len() || from_core.len() < 3 {
        return;
    }

    let mut best_shift = 0usize;
    let mut best_cost = f32::INFINITY;
    for shift in 0..from_core.len() {
        let mut cost = 0.0f32;
        for index in 0..from_core.len() {
            cost += from_core[index].distance(to_core[(index + shift) % from_core.len()]);
            if cost >= best_cost {
                break;
            }
        }
        if cost < best_cost {
            best_cost = cost;
            best_shift = shift;
        }
    }

    if best_shift != 0 {
        rotate_left_preserve_last(to, best_shift);
    }
}

fn rotate_left_preserve_last(points: &mut Vec<SvgPoint>, shift: usize) {
    if points.len() < 3 || shift == 0 {
        return;
    }

    if endpoints_within(points, f32::EPSILON) {
        if points.pop().is_some() {
            let len = points.len();
            points.rotate_left(shift % len);
            let first = points[0];
            points.push(first);
        }
    } else {
        let len = points.len();
        points.rotate_left(shift % len);
    }
}

fn signed_area(points: &[SvgPoint]) -> f32 {
    if points.len() < 3 {
        return 0.0;
    }

    let mut total = 0.0f32;
    for index in 0..points.len() {
        let point = points[index];
        let next = points[(index + 1) % points.len()];
        total += point.x * next.y - next.x * point.y;
    }
    0.5 * total
}

fn knot(points: &[SvgPoint], index: isize, closed: bool) -> SvgPoint {
    let len = points.len() as isize;
    if closed {
        let mut wrapped = index % len;
        if wrapped < 0 {
            wrapped += len;
        }
        points[wrapped as usize]
    } else if index < 0 {
        points[0]
    } else if index >= len {
        points[(len - 1) as usize]
    } else {
        points[index as usize]
    }
}

fn catmull_rom_to_cubic(
    p0: SvgPoint,
    p1: SvgPoint,
    p2: SvgPoint,
    p3: SvgPoint,
    tension: f32,
) -> (SvgPoint, SvgPoint) {
    let factor = tension / 6.0;
    (
        SvgPoint::new(p1.x + (p2.x - p0.x) * factor, p1.y + (p2.y - p0.y) * factor),
        SvgPoint::new(p2.x - (p3.x - p1.x) * factor, p2.y - (p3.y - p1.y) * factor),
    )
}

fn push_command(output: &mut String, command: &str, point: SvgPoint) {
    let _ = write!(output, "{command}{:.3},{:.3} ", point.x, point.y);
}

fn push_cubic(output: &mut String, c1: SvgPoint, c2: SvgPoint, point: SvgPoint) {
    let _ = write!(
        output,
        "C{:.3},{:.3} {:.3},{:.3} {:.3},{:.3} ",
        c1.x, c1.y, c2.x, c2.y, point.x, point.y
    );
}
