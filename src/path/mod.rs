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
    #[must_use]
    pub fn class_attr(&self) -> Option<String> {
        if self.classes.is_empty() {
            None
        } else {
            Some(self.classes.join(" "))
        }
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
    let source = data.as_str().trim();
    if source.is_empty() {
        return Err(SvgError::EmptyPathData);
    }

    let bytes = source.as_bytes();
    let mut i = 0usize;
    let mut commands = Vec::new();
    let mut current = SvgPoint::new(0.0, 0.0);
    let mut start = SvgPoint::new(0.0, 0.0);
    let mut last_cmd: Option<u8> = None;

    while i < bytes.len() {
        skip_separators(bytes, &mut i);
        if i >= bytes.len() {
            break;
        }

        let byte = bytes[i];
        let is_command = (byte as char).is_ascii_alphabetic();
        let command = if is_command {
            i += 1;
            last_cmd = Some(byte);
            byte
        } else if let Some(previous) = last_cmd {
            previous
        } else {
            return Err(SvgError::InvalidPathSyntax(i));
        };

        if !matches!(command, b'Z' | b'z') && !peek_number(bytes, &mut i) {
            return Err(SvgError::InvalidPathSyntax(i));
        }

        match command {
            b'M' | b'm' => {
                let relative = command == b'm';
                let point = read_point(bytes, &mut i)?;
                let absolute = if relative {
                    SvgPoint::new(current.x + point.x, current.y + point.y)
                } else {
                    point
                };
                current = absolute;
                start = absolute;
                commands.push(SvgPathCommand::MoveTo(absolute));

                loop {
                    let save = i;
                    if !peek_number(bytes, &mut i) {
                        i = save;
                        break;
                    }
                    i = save;
                    let point = read_point(bytes, &mut i)?;
                    let absolute = if relative {
                        SvgPoint::new(current.x + point.x, current.y + point.y)
                    } else {
                        point
                    };
                    current = absolute;
                    commands.push(SvgPathCommand::LineTo(absolute));
                }
            }
            b'L' | b'l' => {
                let relative = command == b'l';
                while peek_number(bytes, &mut i) {
                    let point = read_point(bytes, &mut i)?;
                    let absolute = if relative {
                        SvgPoint::new(current.x + point.x, current.y + point.y)
                    } else {
                        point
                    };
                    current = absolute;
                    commands.push(SvgPathCommand::LineTo(absolute));
                    skip_separators(bytes, &mut i);
                }
            }
            b'H' | b'h' => {
                let relative = command == b'h';
                while peek_number(bytes, &mut i) {
                    let x = read_number(bytes, &mut i)?;
                    let absolute_x = if relative { current.x + x } else { x };
                    current = SvgPoint::new(absolute_x, current.y);
                    commands.push(SvgPathCommand::LineTo(current));
                    skip_separators(bytes, &mut i);
                }
            }
            b'V' | b'v' => {
                let relative = command == b'v';
                while peek_number(bytes, &mut i) {
                    let y = read_number(bytes, &mut i)?;
                    let absolute_y = if relative { current.y + y } else { y };
                    current = SvgPoint::new(current.x, absolute_y);
                    commands.push(SvgPathCommand::LineTo(current));
                    skip_separators(bytes, &mut i);
                }
            }
            b'C' | b'c' => {
                let relative = command == b'c';
                while peek_number(bytes, &mut i) {
                    let c1 = read_point(bytes, &mut i)?;
                    let c2 = read_point(bytes, &mut i)?;
                    let point = read_point(bytes, &mut i)?;
                    let (c1, c2, point) = if relative {
                        (
                            SvgPoint::new(current.x + c1.x, current.y + c1.y),
                            SvgPoint::new(current.x + c2.x, current.y + c2.y),
                            SvgPoint::new(current.x + point.x, current.y + point.y),
                        )
                    } else {
                        (c1, c2, point)
                    };
                    commands.push(SvgPathCommand::CubicTo { c1, c2, point });
                    current = point;
                    skip_separators(bytes, &mut i);
                }
            }
            b'Q' | b'q' => {
                let relative = command == b'q';
                while peek_number(bytes, &mut i) {
                    let control = read_point(bytes, &mut i)?;
                    let point = read_point(bytes, &mut i)?;
                    let (control, point) = if relative {
                        (
                            SvgPoint::new(current.x + control.x, current.y + control.y),
                            SvgPoint::new(current.x + point.x, current.y + point.y),
                        )
                    } else {
                        (control, point)
                    };
                    commands.push(SvgPathCommand::QuadraticTo { control, point });
                    current = point;
                    skip_separators(bytes, &mut i);
                }
            }
            b'Z' | b'z' => {
                last_cmd = None;
                commands.push(SvgPathCommand::ClosePath);
                current = start;
            }
            _ => return Err(SvgError::InvalidPathSyntax(i)),
        }
    }

    Ok(commands)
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

fn skip_separators(bytes: &[u8], i: &mut usize) {
    while *i < bytes.len() {
        let ch = bytes[*i] as char;
        if ch.is_ascii_whitespace() || ch == ',' {
            *i += 1;
        } else {
            break;
        }
    }
}

fn peek_number(bytes: &[u8], i: &mut usize) -> bool {
    skip_separators(bytes, i);
    if *i >= bytes.len() {
        return false;
    }
    let ch = bytes[*i] as char;
    ch == '-' || ch == '+' || ch == '.' || ch.is_ascii_digit()
}

fn read_point(bytes: &[u8], i: &mut usize) -> Result<SvgPoint, SvgError> {
    let x = read_number(bytes, i)?;
    let y = read_number(bytes, i)?;
    Ok(SvgPoint::new(x, y))
}

fn read_number(bytes: &[u8], i: &mut usize) -> Result<f32, SvgError> {
    skip_separators(bytes, i);
    let start = *i;
    if start >= bytes.len() {
        return Err(SvgError::InvalidPathNumber(start));
    }

    let mut cursor = start;
    if cursor < bytes.len() {
        let ch = bytes[cursor] as char;
        if ch == '-' || ch == '+' {
            cursor += 1;
        }
    }

    let mut saw_digit = false;
    while cursor < bytes.len() {
        let ch = bytes[cursor] as char;
        if ch.is_ascii_digit() {
            saw_digit = true;
            cursor += 1;
        } else {
            break;
        }
    }

    if cursor < bytes.len() && bytes[cursor] as char == '.' {
        cursor += 1;
        while cursor < bytes.len() {
            let ch = bytes[cursor] as char;
            if ch.is_ascii_digit() {
                saw_digit = true;
                cursor += 1;
            } else {
                break;
            }
        }
    }

    if !saw_digit {
        return Err(SvgError::InvalidPathNumber(start));
    }

    if cursor < bytes.len() {
        let ch = bytes[cursor] as char;
        if ch == 'e' || ch == 'E' {
            cursor += 1;
            if cursor < bytes.len() {
                let ch = bytes[cursor] as char;
                if ch == '-' || ch == '+' {
                    cursor += 1;
                }
            }
            let mut exponent_digits = 0usize;
            while cursor < bytes.len() {
                let ch = bytes[cursor] as char;
                if ch.is_ascii_digit() {
                    exponent_digits += 1;
                    cursor += 1;
                } else {
                    break;
                }
            }
            if exponent_digits == 0 {
                return Err(SvgError::InvalidPathNumber(start));
            }
        }
    }

    let token = std::str::from_utf8(&bytes[start..cursor])
        .map_err(|_| SvgError::InvalidPathNumber(start))?;
    let value = token
        .parse::<f32>()
        .map_err(|_| SvgError::InvalidPathNumber(start))?;
    *i = cursor;
    Ok(value)
}
