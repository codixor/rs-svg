use crate::{
    SvgBounds, SvgError, SvgNodeMeta, SvgPathArtifact, SvgPathCommand, SvgPathData, SvgPathSet,
    SvgPoint, SvgScaleMode, SvgViewBox, compute_normalize_transform, flatten_subpaths_with_closed,
    parse_path_commands, path_bounds,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SvgAffine {
    pub a: f32,
    pub b: f32,
    pub c: f32,
    pub d: f32,
    pub e: f32,
    pub f: f32,
}

impl SvgAffine {
    #[must_use]
    #[allow(clippy::many_single_char_names)]
    pub const fn new(a: f32, b: f32, c: f32, d: f32, e: f32, f: f32) -> Self {
        Self { a, b, c, d, e, f }
    }

    #[must_use]
    pub const fn identity() -> Self {
        Self::new(1.0, 0.0, 0.0, 1.0, 0.0, 0.0)
    }

    #[must_use]
    pub const fn translate(tx: f32, ty: f32) -> Self {
        Self::new(1.0, 0.0, 0.0, 1.0, tx, ty)
    }

    #[must_use]
    pub const fn scale(sx: f32, sy: f32) -> Self {
        Self::new(sx, 0.0, 0.0, sy, 0.0, 0.0)
    }

    #[must_use]
    pub fn rotate_radians(radians: f32) -> Self {
        let (sin, cos) = radians.sin_cos();
        Self::new(cos, sin, -sin, cos, 0.0, 0.0)
    }

    #[must_use]
    pub fn rotate_degrees(degrees: f32) -> Self {
        Self::rotate_radians(degrees.to_radians())
    }

    #[must_use]
    pub fn rotate_degrees_at(degrees: f32, center: SvgPoint) -> Self {
        Self::translate(-center.x, -center.y)
            .then(Self::rotate_degrees(degrees))
            .then(Self::translate(center.x, center.y))
    }

    #[must_use]
    pub fn skew_x_radians(radians: f32) -> Self {
        Self::new(1.0, 0.0, radians.tan(), 1.0, 0.0, 0.0)
    }

    #[must_use]
    pub fn skew_y_radians(radians: f32) -> Self {
        Self::new(1.0, radians.tan(), 0.0, 1.0, 0.0, 0.0)
    }

    #[must_use]
    pub fn skew_x_degrees(degrees: f32) -> Self {
        Self::skew_x_radians(degrees.to_radians())
    }

    #[must_use]
    pub fn skew_y_degrees(degrees: f32) -> Self {
        Self::skew_y_radians(degrees.to_radians())
    }

    #[must_use]
    pub fn then(self, next: Self) -> Self {
        Self::new(
            next.a * self.a + next.c * self.b,
            next.b * self.a + next.d * self.b,
            next.a * self.c + next.c * self.d,
            next.b * self.c + next.d * self.d,
            next.a * self.e + next.c * self.f + next.e,
            next.b * self.e + next.d * self.f + next.f,
        )
    }

    #[must_use]
    pub fn apply(self, point: SvgPoint) -> SvgPoint {
        SvgPoint::new(
            self.a * point.x + self.c * point.y + self.e,
            self.b * point.x + self.d * point.y + self.f,
        )
    }
}

impl Default for SvgAffine {
    fn default() -> Self {
        Self::identity()
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SvgPathWriteCfg {
    pub precision: usize,
    pub minify: bool,
}

impl SvgPathWriteCfg {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            precision: 4,
            minify: false,
        }
    }

    #[must_use]
    pub const fn with_precision(mut self, precision: usize) -> Self {
        self.precision = precision;
        self
    }

    #[must_use]
    pub const fn with_minify(mut self, minify: bool) -> Self {
        self.minify = minify;
        self
    }
}

impl Default for SvgPathWriteCfg {
    fn default() -> Self {
        Self::new()
    }
}

pub fn rewrite_path_data(
    data: &SvgPathData,
    cfg: SvgPathWriteCfg,
) -> Result<SvgPathData, SvgError> {
    let commands = parse_path_commands(data)?;
    serialize_path_commands(&commands, cfg)
}

pub fn rewrite_path_set(paths: &SvgPathSet, cfg: SvgPathWriteCfg) -> Result<SvgPathSet, SvgError> {
    let mut out = Vec::with_capacity(paths.len());
    for path in paths.as_slice() {
        out.push(SvgPathArtifact {
            id: path.id.clone(),
            data: rewrite_path_data(&path.data, cfg)?,
            closed: path.closed,
            meta: path.meta.clone(),
        });
    }
    SvgPathSet::new(out)
}

pub fn transform_path_data(
    data: &SvgPathData,
    transform: SvgAffine,
    cfg: SvgPathWriteCfg,
) -> Result<SvgPathData, SvgError> {
    let commands = parse_path_commands(data)?;
    let commands = transform_commands(&commands, transform);
    serialize_path_commands(&commands, cfg)
}

pub fn transform_path_set(
    paths: &SvgPathSet,
    transform: SvgAffine,
    cfg: SvgPathWriteCfg,
) -> Result<SvgPathSet, SvgError> {
    let mut out = Vec::with_capacity(paths.len());
    for path in paths.as_slice() {
        out.push(SvgPathArtifact {
            id: path.id.clone(),
            data: transform_path_data(&path.data, transform, cfg)?,
            closed: path.closed,
            meta: path.meta.clone(),
        });
    }
    SvgPathSet::new(out)
}

pub fn translate_path_set(
    paths: &SvgPathSet,
    tx: f32,
    ty: f32,
    cfg: SvgPathWriteCfg,
) -> Result<SvgPathSet, SvgError> {
    transform_path_set(paths, SvgAffine::translate(tx, ty), cfg)
}

pub fn scale_path_set(
    paths: &SvgPathSet,
    sx: f32,
    sy: f32,
    cfg: SvgPathWriteCfg,
) -> Result<SvgPathSet, SvgError> {
    transform_path_set(paths, SvgAffine::scale(sx, sy), cfg)
}

pub fn rotate_path_set(
    paths: &SvgPathSet,
    degrees: f32,
    center: SvgPoint,
    cfg: SvgPathWriteCfg,
) -> Result<SvgPathSet, SvgError> {
    transform_path_set(paths, SvgAffine::rotate_degrees_at(degrees, center), cfg)
}

pub fn fit_path_set_to_view_box(
    paths: &SvgPathSet,
    target_view_box: SvgViewBox,
    padding: f32,
    scale_mode: SvgScaleMode,
    curve_steps: usize,
    cfg: SvgPathWriteCfg,
) -> Result<SvgPathSet, SvgError> {
    let Some(bounds) = path_set_bounds(paths, curve_steps)? else {
        return Ok(paths.clone());
    };
    let transform = compute_normalize_transform(bounds, target_view_box, padding, scale_mode);
    transform_path_set(
        paths,
        SvgAffine::new(
            transform.sx,
            0.0,
            0.0,
            transform.sy,
            transform.tx,
            transform.ty,
        ),
        cfg,
    )
}

pub fn path_set_bounds(
    paths: &SvgPathSet,
    curve_steps: usize,
) -> Result<Option<SvgBounds>, SvgError> {
    let mut corners = Vec::with_capacity(paths.len() * 2);
    for path in paths.as_slice() {
        let commands = parse_path_commands(&path.data)?;
        let Some(bounds) = path_bounds(&commands, curve_steps) else {
            continue;
        };
        corners.push(bounds.min);
        corners.push(bounds.max);
    }
    Ok(SvgBounds::from_points(&corners))
}

#[must_use]
pub fn transform_commands(
    commands: &[SvgPathCommand],
    transform: SvgAffine,
) -> Vec<SvgPathCommand> {
    commands
        .iter()
        .map(|command| match *command {
            SvgPathCommand::MoveTo(point) => SvgPathCommand::MoveTo(transform.apply(point)),
            SvgPathCommand::LineTo(point) => SvgPathCommand::LineTo(transform.apply(point)),
            SvgPathCommand::QuadraticTo { control, point } => SvgPathCommand::QuadraticTo {
                control: transform.apply(control),
                point: transform.apply(point),
            },
            SvgPathCommand::CubicTo { c1, c2, point } => SvgPathCommand::CubicTo {
                c1: transform.apply(c1),
                c2: transform.apply(c2),
                point: transform.apply(point),
            },
            SvgPathCommand::ClosePath => SvgPathCommand::ClosePath,
        })
        .collect()
}

pub fn serialize_path_commands(
    commands: &[SvgPathCommand],
    cfg: SvgPathWriteCfg,
) -> Result<SvgPathData, SvgError> {
    if commands.is_empty() {
        return Err(SvgError::EmptyPathData);
    }

    let mut out = String::new();
    for command in commands {
        match *command {
            SvgPathCommand::MoveTo(point) => push_pair(&mut out, 'M', point, cfg),
            SvgPathCommand::LineTo(point) => push_pair(&mut out, 'L', point, cfg),
            SvgPathCommand::QuadraticTo { control, point } => {
                push_sep(&mut out, cfg, false);
                out.push('Q');
                push_num(&mut out, control.x, cfg);
                push_num(&mut out, control.y, cfg);
                push_num(&mut out, point.x, cfg);
                push_num(&mut out, point.y, cfg);
            }
            SvgPathCommand::CubicTo { c1, c2, point } => {
                push_sep(&mut out, cfg, false);
                out.push('C');
                push_num(&mut out, c1.x, cfg);
                push_num(&mut out, c1.y, cfg);
                push_num(&mut out, c2.x, cfg);
                push_num(&mut out, c2.y, cfg);
                push_num(&mut out, point.x, cfg);
                push_num(&mut out, point.y, cfg);
            }
            SvgPathCommand::ClosePath => {
                if !cfg.minify && !out.is_empty() && !out.ends_with(' ') {
                    out.push(' ');
                }
                out.push('Z');
            }
        }
    }

    SvgPathData::new(out)
}

pub fn simplify_path_data(
    data: &SvgPathData,
    tolerance: f32,
    curve_steps: usize,
    cfg: SvgPathWriteCfg,
) -> Result<SvgPathData, SvgError> {
    let commands = parse_path_commands(data)?;
    let subpaths = flatten_subpaths_with_closed(&commands, curve_steps);
    compound_polyline_path_data(&subpaths, tolerance.max(0.0), cfg)
}

pub fn simplify_path_set(
    paths: &SvgPathSet,
    tolerance: f32,
    curve_steps: usize,
    cfg: SvgPathWriteCfg,
) -> Result<SvgPathSet, SvgError> {
    let mut out = Vec::with_capacity(paths.len());
    for path in paths.as_slice() {
        out.push(SvgPathArtifact {
            id: path.id.clone(),
            data: simplify_path_data(&path.data, tolerance, curve_steps, cfg)?,
            closed: path.closed,
            meta: path.meta.clone(),
        });
    }
    SvgPathSet::new(out)
}

fn compound_polyline_path_data(
    subpaths: &[(Vec<SvgPoint>, bool)],
    tolerance: f32,
    cfg: SvgPathWriteCfg,
) -> Result<SvgPathData, SvgError> {
    let mut commands = Vec::new();
    for (points, closed) in subpaths {
        let simplified = simplify_points(points, tolerance, *closed);
        if simplified.is_empty() {
            continue;
        }
        commands.push(SvgPathCommand::MoveTo(simplified[0]));
        for point in simplified.iter().copied().skip(1) {
            commands.push(SvgPathCommand::LineTo(point));
        }
        if *closed {
            commands.push(SvgPathCommand::ClosePath);
        }
    }
    serialize_path_commands(&commands, cfg)
}

#[must_use]
pub fn simplify_points(points: &[SvgPoint], tolerance: f32, closed: bool) -> Vec<SvgPoint> {
    if points.len() <= 2 || tolerance <= 0.0 {
        return points.to_vec();
    }

    let mut work = points.to_vec();
    let mut reclose = false;
    if closed && work.first() == work.last() {
        work.pop();
        reclose = true;
    }
    if work.len() <= 2 {
        if reclose {
            work.push(work[0]);
        }
        return work;
    }

    let mut keep = vec![false; work.len()];
    keep[0] = true;
    keep[work.len() - 1] = true;
    simplify_range(&work, 0, work.len() - 1, tolerance * tolerance, &mut keep);

    let mut out: Vec<SvgPoint> = work
        .into_iter()
        .enumerate()
        .filter_map(|(index, point)| keep[index].then_some(point))
        .collect();
    if (closed || reclose) && out.first().copied() != out.last().copied() {
        out.push(out[0]);
    }
    out
}

fn simplify_range(
    points: &[SvgPoint],
    start: usize,
    end: usize,
    tolerance_sq: f32,
    keep: &mut [bool],
) {
    if end <= start + 1 {
        return;
    }
    let a = points[start];
    let b = points[end];
    let mut max_distance = 0.0f32;
    let mut max_index = start + 1;
    for (index, point) in points.iter().copied().enumerate().take(end).skip(start + 1) {
        let distance = perpendicular_distance_sq(point, a, b);
        if distance > max_distance {
            max_distance = distance;
            max_index = index;
        }
    }
    if max_distance > tolerance_sq {
        keep[max_index] = true;
        simplify_range(points, start, max_index, tolerance_sq, keep);
        simplify_range(points, max_index, end, tolerance_sq, keep);
    }
}

fn perpendicular_distance_sq(point: SvgPoint, a: SvgPoint, b: SvgPoint) -> f32 {
    let dx = b.x - a.x;
    let dy = b.y - a.y;
    if dx.abs() <= f32::EPSILON && dy.abs() <= f32::EPSILON {
        let px = point.x - a.x;
        let py = point.y - a.y;
        return px * px + py * py;
    }
    let t = ((point.x - a.x) * dx + (point.y - a.y) * dy) / (dx * dx + dy * dy);
    let t = t.clamp(0.0, 1.0);
    let projected = SvgPoint::new(a.x + dx * t, a.y + dy * t);
    let px = point.x - projected.x;
    let py = point.y - projected.y;
    px * px + py * py
}

fn push_pair(out: &mut String, op: char, point: SvgPoint, cfg: SvgPathWriteCfg) {
    push_sep(out, cfg, false);
    out.push(op);
    push_num(out, point.x, cfg);
    push_num(out, point.y, cfg);
}

fn push_num(out: &mut String, value: f32, cfg: SvgPathWriteCfg) {
    let compact = format_num(value, cfg.precision);
    if cfg.minify {
        if needs_number_separator(out, &compact) {
            out.push(' ');
        }
        out.push_str(&compact);
    } else {
        out.push(' ');
        out.push_str(&compact);
    }
}

fn push_sep(out: &mut String, cfg: SvgPathWriteCfg, force: bool) {
    if out.is_empty() {
        return;
    }
    if !cfg.minify || force {
        out.push(' ');
    }
}

fn needs_number_separator(out: &str, next: &str) -> bool {
    let Some(prev) = out.chars().last() else {
        return false;
    };
    let Some(first) = next.chars().next() else {
        return false;
    };
    prev.is_ascii_digit() && !matches!(first, '-' | '+')
}

#[must_use]
pub fn format_num(value: f32, precision: usize) -> String {
    if !value.is_finite() {
        return value.to_string();
    }

    let mut s = format!("{value:.precision$}");
    if let Some(dot) = s.find('.') {
        let mut end = s.len();
        while end > dot + 1 && s.as_bytes()[end - 1] == b'0' {
            end -= 1;
        }
        if end > dot && s.as_bytes()[end - 1] == b'.' {
            end -= 1;
        }
        s.truncate(end);
    }
    if s == "-0" {
        s.clear();
        s.push('0');
    }
    s
}

pub fn attach_fill_rule_evenodd(path: SvgPathArtifact) -> SvgPathArtifact {
    let mut meta = path.meta.clone();
    let already_present = meta.attrs.iter().any(|attr| attr.name == "fill-rule");
    if !already_present {
        meta.attrs.push(crate::SvgAttr::new("fill-rule", "evenodd"));
    }
    SvgPathArtifact { meta, ..path }
}

pub fn new_path_with_meta(
    id: Option<crate::SvgPathId>,
    data: SvgPathData,
    closed: bool,
    meta: SvgNodeMeta,
) -> SvgPathArtifact {
    SvgPathArtifact {
        id,
        data,
        closed,
        meta,
    }
}
