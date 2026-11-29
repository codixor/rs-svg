use crate::{SvgAffine, SvgError, SvgPoint, format_num};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SvgTransformOp {
    Matrix(SvgAffine),
    Translate {
        tx: f32,
        ty: f32,
    },
    Scale {
        sx: f32,
        sy: f32,
    },
    Rotate {
        degrees: f32,
        center: Option<SvgPoint>,
    },
    SkewX {
        degrees: f32,
    },
    SkewY {
        degrees: f32,
    },
}

impl SvgTransformOp {
    #[must_use]
    pub fn to_affine(self) -> SvgAffine {
        match self {
            Self::Matrix(value) => value,
            Self::Translate { tx, ty } => SvgAffine::translate(tx, ty),
            Self::Scale { sx, sy } => SvgAffine::scale(sx, sy),
            Self::Rotate { degrees, center } => match center {
                Some(center) => SvgAffine::rotate_degrees_at(degrees, center),
                None => SvgAffine::rotate_degrees(degrees),
            },
            Self::SkewX { degrees } => SvgAffine::skew_x_degrees(degrees),
            Self::SkewY { degrees } => SvgAffine::skew_y_degrees(degrees),
        }
    }

    #[must_use]
    pub fn to_svg_string(self, precision: usize) -> String {
        match self {
            Self::Matrix(value) => format!(
                "matrix({} {} {} {} {} {})",
                format_num(value.a, precision),
                format_num(value.b, precision),
                format_num(value.c, precision),
                format_num(value.d, precision),
                format_num(value.e, precision),
                format_num(value.f, precision),
            ),
            Self::Translate { tx, ty } => format!(
                "translate({} {})",
                format_num(tx, precision),
                format_num(ty, precision)
            ),
            Self::Scale { sx, sy } => format!(
                "scale({} {})",
                format_num(sx, precision),
                format_num(sy, precision)
            ),
            Self::Rotate { degrees, center } => {
                if let Some(center) = center {
                    format!(
                        "rotate({} {} {})",
                        format_num(degrees, precision),
                        format_num(center.x, precision),
                        format_num(center.y, precision)
                    )
                } else {
                    format!("rotate({})", format_num(degrees, precision))
                }
            }
            Self::SkewX { degrees } => format!("skewX({})", format_num(degrees, precision)),
            Self::SkewY { degrees } => format!("skewY({})", format_num(degrees, precision)),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SvgTransformList(Vec<SvgTransformOp>);

impl SvgTransformList {
    #[must_use]
    pub fn new(ops: Vec<SvgTransformOp>) -> Self {
        Self(ops)
    }

    #[must_use]
    pub fn as_slice(&self) -> &[SvgTransformOp] {
        self.0.as_slice()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn push(&mut self, op: SvgTransformOp) {
        self.0.push(op);
    }

    #[must_use]
    pub fn to_affine(&self) -> SvgAffine {
        let mut out = SvgAffine::identity();
        for op in &self.0 {
            // SVG post-multiplies each new operation into the current matrix.
            out = op.to_affine().then(out);
        }
        out
    }

    #[must_use]
    pub fn to_svg_string(&self, precision: usize) -> String {
        let mut out = String::new();
        for (index, op) in self.0.iter().copied().enumerate() {
            if index > 0 {
                out.push(' ');
            }
            out.push_str(&op.to_svg_string(precision));
        }
        out
    }
}

pub fn parse_transform_list(raw: &str) -> Result<SvgTransformList, SvgError> {
    let bytes = raw.as_bytes();
    let mut i = 0usize;
    let mut ops = Vec::new();

    while i < bytes.len() {
        skip_ws(bytes, &mut i);
        if i >= bytes.len() {
            break;
        }

        let name_start = i;
        while i < bytes.len() && (bytes[i] as char).is_ascii_alphabetic() {
            i += 1;
        }
        if i == name_start {
            return Err(SvgError::InvalidTransformSyntax(i));
        }

        let name = &raw[name_start..i];
        skip_ws(bytes, &mut i);
        if bytes.get(i) != Some(&b'(') {
            return Err(SvgError::InvalidTransformSyntax(i));
        }
        i += 1;

        let mut values = Vec::new();
        loop {
            skip_ws_and_comma(bytes, &mut i);
            if bytes.get(i) == Some(&b')') {
                i += 1;
                break;
            }
            values.push(read_number(bytes, &mut i)?);
            skip_ws_and_comma(bytes, &mut i);
            if bytes.get(i) == Some(&b')') {
                i += 1;
                break;
            }
        }

        let op = match name {
            "matrix" if values.len() == 6 => SvgTransformOp::Matrix(SvgAffine::new(
                values[0], values[1], values[2], values[3], values[4], values[5],
            )),
            "translate" if values.len() == 1 || values.len() == 2 => SvgTransformOp::Translate {
                tx: values[0],
                ty: values.get(1).copied().unwrap_or(0.0),
            },
            "scale" if values.len() == 1 || values.len() == 2 => SvgTransformOp::Scale {
                sx: values[0],
                sy: values.get(1).copied().unwrap_or(values[0]),
            },
            "rotate" if values.len() == 1 => SvgTransformOp::Rotate {
                degrees: values[0],
                center: None,
            },
            "rotate" if values.len() == 3 => SvgTransformOp::Rotate {
                degrees: values[0],
                center: Some(SvgPoint::new(values[1], values[2])),
            },
            "skewX" if values.len() == 1 => SvgTransformOp::SkewX { degrees: values[0] },
            "skewY" if values.len() == 1 => SvgTransformOp::SkewY { degrees: values[0] },
            _ => return Err(SvgError::InvalidAttribute("transform")),
        };
        ops.push(op);
        skip_ws(bytes, &mut i);
        if bytes.get(i) == Some(&b',') {
            i += 1;
            skip_ws(bytes, &mut i);
            if i == bytes.len() {
                return Err(SvgError::InvalidTransformSyntax(i));
            }
        }
    }

    Ok(SvgTransformList::new(ops))
}

fn skip_ws(bytes: &[u8], i: &mut usize) {
    while *i < bytes.len() && (bytes[*i] as char).is_ascii_whitespace() {
        *i += 1;
    }
}

fn skip_ws_and_comma(bytes: &[u8], i: &mut usize) {
    while *i < bytes.len() {
        let ch = bytes[*i] as char;
        if ch.is_ascii_whitespace() || ch == ',' {
            *i += 1;
        } else {
            break;
        }
    }
}

fn read_number(bytes: &[u8], i: &mut usize) -> Result<f32, SvgError> {
    skip_ws_and_comma(bytes, i);
    let start = *i;
    if start >= bytes.len() {
        return Err(SvgError::InvalidTransformSyntax(start));
    }

    let mut cursor = start;
    if matches!(bytes.get(cursor).copied(), Some(b'-' | b'+')) {
        cursor += 1;
    }

    let mut saw_digit = false;
    while cursor < bytes.len() && (bytes[cursor] as char).is_ascii_digit() {
        saw_digit = true;
        cursor += 1;
    }
    if bytes.get(cursor) == Some(&b'.') {
        cursor += 1;
        while cursor < bytes.len() && (bytes[cursor] as char).is_ascii_digit() {
            saw_digit = true;
            cursor += 1;
        }
    }
    if !saw_digit {
        return Err(SvgError::InvalidTransformSyntax(start));
    }
    if matches!(bytes.get(cursor).copied(), Some(b'e' | b'E')) {
        cursor += 1;
        if matches!(bytes.get(cursor).copied(), Some(b'-' | b'+')) {
            cursor += 1;
        }
        let exp_start = cursor;
        while cursor < bytes.len() && (bytes[cursor] as char).is_ascii_digit() {
            cursor += 1;
        }
        if cursor == exp_start {
            return Err(SvgError::InvalidTransformSyntax(start));
        }
    }

    let token = std::str::from_utf8(&bytes[start..cursor])
        .map_err(|_| SvgError::InvalidTransformSyntax(start))?;
    let value = token
        .parse::<f32>()
        .map_err(|_| SvgError::InvalidTransformSyntax(start))?;
    *i = cursor;
    Ok(value)
}
