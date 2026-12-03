use crate::{SvgBounds, SvgError, SvgPoint, SvgTransformList, parse_transform_list};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SvgPathId(String);

impl SvgPathId {
    pub fn new(value: impl AsRef<str>) -> Result<Self, SvgError> {
        let value = value.as_ref().trim();
        if value.is_empty() {
            Err(SvgError::EmptyPathData)
        } else {
            Ok(Self(value.to_string()))
        }
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SvgPathData(String);

impl SvgPathData {
    pub fn new(value: impl AsRef<str>) -> Result<Self, SvgError> {
        let value = value.as_ref().trim();
        if value.is_empty() {
            Err(SvgError::EmptyPathData)
        } else {
            Ok(Self(value.to_string()))
        }
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SvgAttr {
    pub name: String,
    pub value: String,
}

impl SvgAttr {
    #[must_use]
    pub fn new(name: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            value: value.into(),
        }
    }
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SvgNodeMeta {
    pub source_tag: Option<String>,
    pub classes: Vec<String>,
    pub style: Option<String>,
    pub transform: Option<String>,
    pub attrs: Vec<SvgAttr>,
}

impl SvgNodeMeta {
    // Baking coordinates alone loses stroke width, dashes and vector effects.
    // Keep the matrix so the renderer applies the full paint transform.
    pub(crate) fn can_flatten_transform(&self) -> bool {
        self.presentation_value("stroke")
            .is_none_or(|paint| paint.eq_ignore_ascii_case("none"))
    }

    #[must_use]
    pub fn class_attr(&self) -> Option<String> {
        if self.classes.is_empty() {
            None
        } else {
            Some(self.classes.join(" "))
        }
    }

    pub(crate) fn presentation_value(&self, property: &str) -> Option<&str> {
        inline_style_value(self.style.as_deref(), property).or_else(|| {
            self.attrs
                .iter()
                .find(|attr| attr.name == property)
                .map(|attr| attr.value.trim())
        })
    }

    pub fn parsed_transform(&self) -> Result<Option<SvgTransformList>, SvgError> {
        self.transform
            .as_deref()
            .map(parse_transform_list)
            .transpose()
    }

    pub fn set_attr(&mut self, name: impl Into<String>, value: impl Into<String>) {
        let name = name.into();
        let value = value.into();
        if let Some(existing) = self.attrs.iter_mut().find(|attr| attr.name == name) {
            existing.value = value;
        } else {
            self.attrs.push(SvgAttr::new(name, value));
        }
    }
}

pub(crate) fn inline_style_value<'a>(style: Option<&'a str>, property: &str) -> Option<&'a str> {
    simplecss::DeclarationTokenizer::from(style?)
        .filter(|decl| decl.name.eq_ignore_ascii_case(property))
        .max_by_key(|decl| decl.important)
        .map(|decl| decl.value)
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SvgPathArtifact {
    pub id: Option<SvgPathId>,
    pub data: SvgPathData,
    pub closed: bool,
    pub meta: SvgNodeMeta,
}

impl SvgPathArtifact {
    #[must_use]
    pub fn new(id: Option<SvgPathId>, data: SvgPathData, closed: bool) -> Self {
        Self {
            id,
            data,
            closed,
            meta: SvgNodeMeta::default(),
        }
    }

    #[must_use]
    pub fn with_meta(mut self, meta: SvgNodeMeta) -> Self {
        self.meta = meta;
        self
    }

    #[must_use]
    pub fn with_class(mut self, class: impl Into<String>) -> Self {
        let class = class.into();
        if !class.trim().is_empty() {
            self.meta.classes.push(class);
        }
        self
    }

    #[must_use]
    pub fn with_style(mut self, style: impl Into<String>) -> Self {
        let style = style.into();
        if !style.trim().is_empty() {
            self.meta.style = Some(style);
        }
        self
    }

    #[must_use]
    pub fn with_transform(mut self, transform: impl Into<String>) -> Self {
        let transform = transform.into();
        if !transform.trim().is_empty() {
            self.meta.transform = Some(transform);
        }
        self
    }

    #[must_use]
    pub fn with_attr(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.meta.set_attr(name, value);
        self
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgPathSet(Vec<SvgPathArtifact>);

impl SvgPathSet {
    pub fn new(paths: Vec<SvgPathArtifact>) -> Result<Self, SvgError> {
        if paths.is_empty() {
            Err(SvgError::EmptyPathSet)
        } else {
            Ok(Self(paths))
        }
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.0.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    #[must_use]
    pub fn as_slice(&self) -> &[SvgPathArtifact] {
        self.0.as_slice()
    }

    #[must_use]
    pub fn into_vec(self) -> Vec<SvgPathArtifact> {
        self.0
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum SvgPathCommand {
    MoveTo(SvgPoint),
    LineTo(SvgPoint),
    CubicTo {
        c1: SvgPoint,
        c2: SvgPoint,
        point: SvgPoint,
    },
    QuadraticTo {
        control: SvgPoint,
        point: SvgPoint,
    },
    ClosePath,
}

pub fn parse_path_commands(data: &SvgPathData) -> Result<Vec<SvgPathCommand>, SvgError> {
    use svgtypes::PathSegment as Seg;
    let text = data.as_str();
    let mut commands = Vec::new();
    let mut current = kurbo::Point::ORIGIN;
    let mut start = current;
    let mut cubic_control = None;
    let mut quadratic_control = None;
    for segment in svgtypes::PathParser::from(text) {
        let segment = segment.map_err(|error| path_error(error, text))?;
        let coord = |x, y| {
            if segment.is_abs() {
                kurbo::Point::new(x, y)
            } else {
                current + kurbo::Vec2::new(x, y)
            }
        };
        let previous_cubic = cubic_control.take();
        let previous_quadratic = quadratic_control.take();
        let cmd = match segment {
            Seg::MoveTo { x, y, .. } => {
                current = coord(x, y);
                start = current;
                SvgPathCommand::MoveTo(path_point(current)?)
            }
            Seg::LineTo { x, y, .. } => {
                current = coord(x, y);
                SvgPathCommand::LineTo(path_point(current)?)
            }
            Seg::HorizontalLineTo { x, .. } => {
                current.x = coord(x, 0.0).x;
                SvgPathCommand::LineTo(path_point(current)?)
            }
            Seg::VerticalLineTo { y, .. } => {
                current.y = coord(0.0, y).y;
                SvgPathCommand::LineTo(path_point(current)?)
            }
            Seg::CurveTo { x2, y2, x, y, .. } | Seg::SmoothCurveTo { x2, y2, x, y, .. } => {
                let c1 = if let Seg::CurveTo { x1, y1, .. } = segment {
                    coord(x1, y1)
                } else {
                    current + (current - previous_cubic.unwrap_or(current))
                };
                let c2 = coord(x2, y2);
                cubic_control = Some(c2);
                current = coord(x, y);
                SvgPathCommand::CubicTo {
                    c1: path_point(c1)?,
                    c2: path_point(c2)?,
                    point: path_point(current)?,
                }
            }
            Seg::Quadratic { x, y, .. } | Seg::SmoothQuadratic { x, y, .. } => {
                let control = if let Seg::Quadratic { x1, y1, .. } = segment {
                    coord(x1, y1)
                } else {
                    current + (current - previous_quadratic.unwrap_or(current))
                };
                quadratic_control = Some(control);
                current = coord(x, y);
                SvgPathCommand::QuadraticTo {
                    control: path_point(control)?,
                    point: path_point(current)?,
                }
            }
            Seg::EllipticalArc {
                rx,
                ry,
                x_axis_rotation,
                large_arc,
                sweep,
                x,
                y,
                ..
            } => {
                let to = coord(x, y);
                append_arc(
                    &mut commands,
                    kurbo::SvgArc {
                        from: current,
                        to,
                        radii: kurbo::Vec2::new(rx, ry),
                        x_rotation: x_axis_rotation.to_radians(),
                        large_arc,
                        sweep,
                    },
                )?;
                current = to;
                continue;
            }
            Seg::ClosePath { .. } => {
                current = start;
                SvgPathCommand::ClosePath
            }
        };
        commands.push(cmd);
    }
    if commands.is_empty() {
        return Err(SvgError::EmptyPathData);
    }
    Ok(commands)
}

fn path_error(error: svgtypes::Error, text: &str) -> SvgError {
    // svgtypes reports one-based character positions. Our public errors use byte offsets.
    let byte = |pos: usize| {
        text.char_indices()
            .nth(pos.saturating_sub(1))
            .map_or(text.len(), |(i, _)| i)
    };
    match error {
        svgtypes::Error::InvalidNumber(pos) => SvgError::InvalidPathNumber(byte(pos)),
        svgtypes::Error::InvalidChar(_, pos)
        | svgtypes::Error::InvalidString(_, pos)
        | svgtypes::Error::UnexpectedData(pos) => SvgError::InvalidPathSyntax(byte(pos)),
        _ => SvgError::InvalidPathSyntax(text.len()),
    }
}

fn path_point(p: kurbo::Point) -> Result<SvgPoint, SvgError> {
    let p = SvgPoint::new(p.x as f32, p.y as f32);
    if p.x.is_finite() && p.y.is_finite() {
        Ok(p)
    } else {
        Err(SvgError::InvalidAttribute("path coordinate"))
    }
}

fn append_arc(commands: &mut Vec<SvgPathCommand>, svg: kurbo::SvgArc) -> Result<(), SvgError> {
    let endpoint = path_point(svg.to)?;
    path_point(svg.radii.to_point())?;
    if svg.from == svg.to {
        return Ok(());
    }
    let Some(arc) = kurbo::Arc::from_svg_arc(&svg) else {
        commands.push(SvgPathCommand::LineTo(endpoint));
        return Ok(());
    };
    if !arc.radii.is_finite() || !arc.sweep_angle.is_finite() {
        return Err(SvgError::InvalidAttribute("arc"));
    }
    // Bound subdivisions independently of coordinate scale, including large illustration canvases.
    let tolerance = (arc.radii.x.max(arc.radii.y) * 1e-6).max(1e-6);
    let mut curves = Vec::new();
    arc.to_cubic_beziers(tolerance, |a, b, p| curves.push((a, b, p)));
    if let Some(last) = curves.last_mut() {
        last.2 = svg.to;
    }
    for (a, b, p) in curves {
        commands.push(SvgPathCommand::CubicTo {
            c1: path_point(a)?,
            c2: path_point(b)?,
            point: path_point(p)?,
        });
    }
    Ok(())
}

#[must_use]
pub fn flatten_path(commands: &[SvgPathCommand], curve_steps: usize) -> Vec<SvgPoint> {
    let mut output = Vec::new();
    for (points, _) in flatten_subpaths_with_closed(commands, curve_steps) {
        output.extend(points);
    }
    output.dedup_by(|a, b| a.x == b.x && a.y == b.y);
    output
}

#[must_use]
pub fn flatten_subpaths(commands: &[SvgPathCommand], curve_steps: usize) -> Vec<Vec<SvgPoint>> {
    flatten_subpaths_with_closed(commands, curve_steps)
        .into_iter()
        .map(|(points, _)| points)
        .collect()
}

#[must_use]
pub fn flatten_subpaths_with_closed(
    commands: &[SvgPathCommand],
    curve_steps: usize,
) -> Vec<(Vec<SvgPoint>, bool)> {
    let steps = curve_steps.max(1);
    let mut output = Vec::new();
    let mut current = SvgPoint::new(0.0, 0.0);
    let mut start = SvgPoint::new(0.0, 0.0);
    let mut current_path = Vec::new();
    let mut closed = false;

    for command in commands {
        match *command {
            SvgPathCommand::MoveTo(point) => {
                flush_path(&mut current_path, closed, &mut output);
                closed = false;
                current = point;
                start = point;
                current_path.push(point);
            }
            SvgPathCommand::LineTo(point) => {
                current = point;
                current_path.push(point);
            }
            SvgPathCommand::QuadraticTo { control, point } => {
                let p0 = current;
                for step in 1..=steps {
                    let t = step as f32 / steps as f32;
                    current_path.push(quadratic(p0, control, point, t));
                }
                current = point;
            }
            SvgPathCommand::CubicTo { c1, c2, point } => {
                let p0 = current;
                for step in 1..=steps {
                    let t = step as f32 / steps as f32;
                    current_path.push(cubic(p0, c1, c2, point, t));
                }
                current = point;
            }
            SvgPathCommand::ClosePath => {
                if current != start {
                    current_path.push(start);
                }
                current = start;
                closed = true;
            }
        }
    }

    flush_path(&mut current_path, closed, &mut output);
    output
}

#[must_use]
pub fn path_bounds(commands: &[SvgPathCommand], curve_steps: usize) -> Option<SvgBounds> {
    let flattened = flatten_path(commands, curve_steps);
    SvgBounds::from_points(&flattened)
}

fn quadratic(p0: SvgPoint, control: SvgPoint, p1: SvgPoint, t: f32) -> SvgPoint {
    let u = 1.0 - t;
    let uu = u * u;
    let tt = t * t;
    SvgPoint::new(
        uu * p0.x + 2.0 * u * t * control.x + tt * p1.x,
        uu * p0.y + 2.0 * u * t * control.y + tt * p1.y,
    )
}

fn cubic(p0: SvgPoint, c1: SvgPoint, c2: SvgPoint, p1: SvgPoint, t: f32) -> SvgPoint {
    let u = 1.0 - t;
    let uu = u * u;
    let uuu = uu * u;
    let tt = t * t;
    let ttt = tt * t;
    SvgPoint::new(
        uuu * p0.x + 3.0 * uu * t * c1.x + 3.0 * u * tt * c2.x + ttt * p1.x,
        uuu * p0.y + 3.0 * uu * t * c1.y + 3.0 * u * tt * c2.y + ttt * p1.y,
    )
}

fn flush_path(current: &mut Vec<SvgPoint>, closed: bool, output: &mut Vec<(Vec<SvgPoint>, bool)>) {
    current.dedup_by(|a, b| a.x == b.x && a.y == b.y);
    if current.len() >= 2 {
        output.push((std::mem::take(current), closed));
    } else {
        current.clear();
    }
}
