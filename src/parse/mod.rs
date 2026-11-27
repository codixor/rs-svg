use crate::{
    SvgArtifact, SvgAttr, SvgError, SvgNodeMeta, SvgPathArtifact, SvgPathData, SvgPathId,
    SvgPathSet, SvgPathWriteCfg, SvgPoint, SvgSize, SvgViewBox, emit_polyline_path_data,
    parse_path_commands, parse_transform_list, transform_path_data,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SvgParseCfg {
    pub prefer_source_geometry: bool,
    pub include_basic_shapes: bool,
    pub validate_path_data: bool,
    pub flatten_transforms: bool,
    pub path_write: SvgPathWriteCfg,
}

impl SvgParseCfg {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            prefer_source_geometry: true,
            include_basic_shapes: true,
            validate_path_data: true,
            flatten_transforms: false,
            path_write: SvgPathWriteCfg::new(),
        }
    }

    #[must_use]
    pub const fn with_prefer_source_geometry(mut self, prefer_source_geometry: bool) -> Self {
        self.prefer_source_geometry = prefer_source_geometry;
        self
    }

    #[must_use]
    pub const fn with_basic_shapes(mut self, include_basic_shapes: bool) -> Self {
        self.include_basic_shapes = include_basic_shapes;
        self
    }

    #[must_use]
    pub const fn with_path_validation(mut self, validate_path_data: bool) -> Self {
        self.validate_path_data = validate_path_data;
        self
    }

    #[must_use]
    pub const fn with_flattened_transforms(mut self, flatten_transforms: bool) -> Self {
        self.flatten_transforms = flatten_transforms;
        self
    }

    #[must_use]
    pub const fn with_path_write(mut self, path_write: SvgPathWriteCfg) -> Self {
        self.path_write = path_write;
        self
    }
}

impl Default for SvgParseCfg {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ParsedSvgArtifact {
    pub source: SvgArtifact,
    pub resolved_view_box: Option<SvgViewBox>,
    pub resolved_size: Option<SvgSize>,
    pub paths: SvgPathSet,
}

pub fn parse_svg(source: SvgArtifact, cfg: SvgParseCfg) -> Result<ParsedSvgArtifact, SvgError> {
    let markup = source.markup.as_str();
    let svg_open = find_tag(markup, "svg").ok_or(SvgError::MissingSvgRoot)?;

    let parsed_view_box = attribute_value(svg_open, "viewBox")
        .map(parse_view_box)
        .transpose()?
        .flatten();
    let parsed_size = parse_size_from_tag(svg_open)?;
    let resolved_view_box = if cfg.prefer_source_geometry {
        source.view_box.or(parsed_view_box)
    } else {
        parsed_view_box.or(source.view_box)
    };
    let resolved_size = if cfg.prefer_source_geometry {
        source.size.or(parsed_size)
    } else {
        parsed_size.or(source.size)
    };

    let mut paths = Vec::new();
    collect_path_tags(markup, cfg, &mut paths)?;
    if cfg.include_basic_shapes {
        collect_basic_shape_tags(markup, cfg, &mut paths)?;
    }
    let paths = SvgPathSet::new(paths)?;

    Ok(ParsedSvgArtifact {
        source,
        resolved_view_box,
        resolved_size,
        paths,
    })
}

fn collect_path_tags(
    markup: &str,
    cfg: SvgParseCfg,
    paths: &mut Vec<SvgPathArtifact>,
) -> Result<(), SvgError> {
    let mut remainder = markup;
    while let Some(tag) = find_tag(remainder, "path") {
        let d = attribute_value(tag, "d")
            .ok_or(SvgError::EmptyPathData)
            .and_then(SvgPathData::new)?;
        if cfg.validate_path_data {
            parse_path_commands(&d)?;
        }
        let id = attribute_value(tag, "id").map(SvgPathId::new).transpose()?;
        let closed = d.as_str().trim_end().ends_with(['z', 'Z']);
        let meta = parse_meta(tag, "path", &["id", "d", "class", "style", "transform"])?;
        let path = SvgPathArtifact::new(id, d, closed).with_meta(meta);
        paths.push(maybe_flatten_path(path, cfg)?);

        let Some(offset) = remainder.find(tag) else {
            break;
        };
        let advance = offset + tag.len();
        remainder = &remainder[advance..];
    }
    Ok(())
}

fn collect_basic_shape_tags(
    markup: &str,
    cfg: SvgParseCfg,
    paths: &mut Vec<SvgPathArtifact>,
) -> Result<(), SvgError> {
    collect_shape(markup, "line", cfg, paths, parse_line_tag)?;
    collect_shape(markup, "polyline", cfg, paths, parse_polyline_tag)?;
    collect_shape(markup, "polygon", cfg, paths, parse_polygon_tag)?;
    collect_shape(markup, "rect", cfg, paths, parse_rect_tag)?;
    collect_shape(markup, "circle", cfg, paths, parse_circle_tag)?;
    collect_shape(markup, "ellipse", cfg, paths, parse_ellipse_tag)?;
    Ok(())
}

fn collect_shape(
    markup: &str,
    name: &str,
    cfg: SvgParseCfg,
    paths: &mut Vec<SvgPathArtifact>,
    parse: fn(&str, SvgParseCfg) -> Result<SvgPathArtifact, SvgError>,
) -> Result<(), SvgError> {
    let mut remainder = markup;
    while let Some(tag) = find_tag(remainder, name) {
        paths.push(parse(tag, cfg)?);
        let Some(offset) = remainder.find(tag) else {
            break;
        };
        let advance = offset + tag.len();
        remainder = &remainder[advance..];
    }
    Ok(())
}

fn parse_line_tag(tag: &str, cfg: SvgParseCfg) -> Result<SvgPathArtifact, SvgError> {
    let id = attribute_value(tag, "id").map(SvgPathId::new).transpose()?;
    let x1 = parse_coord_attr_with_default(tag, "x1", 0.0)?;
    let y1 = parse_coord_attr_with_default(tag, "y1", 0.0)?;
    let x2 = parse_coord_attr_with_default(tag, "x2", 0.0)?;
    let y2 = parse_coord_attr_with_default(tag, "y2", 0.0)?;
    let data = emit_polyline_path_data(&[SvgPoint::new(x1, y1), SvgPoint::new(x2, y2)], false)?;
    let meta = parse_meta(
        tag,
        "line",
        &["id", "x1", "y1", "x2", "y2", "class", "style", "transform"],
    )?;
    maybe_flatten_path(SvgPathArtifact::new(id, data, false).with_meta(meta), cfg)
}

fn parse_polyline_tag(tag: &str, cfg: SvgParseCfg) -> Result<SvgPathArtifact, SvgError> {
    parse_points_tag(tag, false, "polyline", cfg)
}

fn parse_polygon_tag(tag: &str, cfg: SvgParseCfg) -> Result<SvgPathArtifact, SvgError> {
    parse_points_tag(tag, true, "polygon", cfg)
}

fn parse_points_tag(
    tag: &str,
    closed: bool,
    name: &str,
    cfg: SvgParseCfg,
) -> Result<SvgPathArtifact, SvgError> {
    let id = attribute_value(tag, "id").map(SvgPathId::new).transpose()?;
    let raw = attribute_value(tag, "points").ok_or(SvgError::InvalidAttribute("points"))?;
    let points = parse_points_attr(raw)?;
    let data = emit_polyline_path_data(&points, closed)?;
    let meta = parse_meta(tag, name, &["id", "points", "class", "style", "transform"])?;
    maybe_flatten_path(SvgPathArtifact::new(id, data, closed).with_meta(meta), cfg)
}

fn parse_rect_tag(tag: &str, cfg: SvgParseCfg) -> Result<SvgPathArtifact, SvgError> {
    let id = attribute_value(tag, "id").map(SvgPathId::new).transpose()?;
    let x = parse_coord_attr_with_default(tag, "x", 0.0)?;
    let y = parse_coord_attr_with_default(tag, "y", 0.0)?;
    let width = parse_coord_attr(tag, "width")?.ok_or(SvgError::InvalidAttribute("width"))?;
    let height = parse_coord_attr(tag, "height")?.ok_or(SvgError::InvalidAttribute("height"))?;
    if !(width.is_finite() && height.is_finite() && width > 0.0 && height > 0.0) {
        return Err(SvgError::InvalidAttribute("rect"));
    }

    let mut rx = parse_coord_attr_with_default(tag, "rx", 0.0)?;
    let mut ry = parse_coord_attr_with_default(tag, "ry", 0.0)?;
    if rx > 0.0 && ry == 0.0 {
        ry = rx;
    } else if ry > 0.0 && rx == 0.0 {
        rx = ry;
    }
    rx = rx.clamp(0.0, width * 0.5);
    ry = ry.clamp(0.0, height * 0.5);

    let data = if rx == 0.0 || ry == 0.0 {
        emit_polyline_path_data(
            &[
                SvgPoint::new(x, y),
                SvgPoint::new(x + width, y),
                SvgPoint::new(x + width, y + height),
                SvgPoint::new(x, y + height),
            ],
            true,
        )?
    } else {
        rounded_rect_path(x, y, width, height, rx, ry)?
    };
    let meta = parse_meta(
        tag,
        "rect",
        &[
            "id",
            "x",
            "y",
            "width",
            "height",
            "rx",
            "ry",
            "class",
            "style",
            "transform",
        ],
    )?;
    maybe_flatten_path(SvgPathArtifact::new(id, data, true).with_meta(meta), cfg)
}

fn parse_circle_tag(tag: &str, cfg: SvgParseCfg) -> Result<SvgPathArtifact, SvgError> {
    let id = attribute_value(tag, "id").map(SvgPathId::new).transpose()?;
    let cx = parse_coord_attr_with_default(tag, "cx", 0.0)?;
    let cy = parse_coord_attr_with_default(tag, "cy", 0.0)?;
    let r = parse_coord_attr(tag, "r")?.ok_or(SvgError::InvalidAttribute("r"))?;
    if !(r.is_finite() && r > 0.0) {
        return Err(SvgError::InvalidAttribute("circle"));
    }
    let data = ellipse_path(cx, cy, r, r)?;
    let meta = parse_meta(
        tag,
        "circle",
        &["id", "cx", "cy", "r", "class", "style", "transform"],
    )?;
    maybe_flatten_path(SvgPathArtifact::new(id, data, true).with_meta(meta), cfg)
}

fn parse_ellipse_tag(tag: &str, cfg: SvgParseCfg) -> Result<SvgPathArtifact, SvgError> {
    let id = attribute_value(tag, "id").map(SvgPathId::new).transpose()?;
    let cx = parse_coord_attr_with_default(tag, "cx", 0.0)?;
    let cy = parse_coord_attr_with_default(tag, "cy", 0.0)?;
    let rx = parse_coord_attr(tag, "rx")?.ok_or(SvgError::InvalidAttribute("rx"))?;
    let ry = parse_coord_attr(tag, "ry")?.ok_or(SvgError::InvalidAttribute("ry"))?;
    if !(rx.is_finite() && ry.is_finite() && rx > 0.0 && ry > 0.0) {
        return Err(SvgError::InvalidAttribute("ellipse"));
    }
    let data = ellipse_path(cx, cy, rx, ry)?;
    let meta = parse_meta(
        tag,
        "ellipse",
        &["id", "cx", "cy", "rx", "ry", "class", "style", "transform"],
    )?;
    maybe_flatten_path(SvgPathArtifact::new(id, data, true).with_meta(meta), cfg)
}

fn maybe_flatten_path(
    mut path: SvgPathArtifact,
    cfg: SvgParseCfg,
) -> Result<SvgPathArtifact, SvgError> {
    if !cfg.flatten_transforms {
        return Ok(path);
    }
    let Some(transform) = path.meta.transform.as_deref() else {
        return Ok(path);
    };
    let affine = parse_transform_list(transform)?.to_affine();
    path.data = transform_path_data(&path.data, affine, cfg.path_write)?;
    path.meta.transform = None;
    Ok(path)
}

fn parse_meta(tag: &str, source_tag: &str, reserved: &[&str]) -> Result<SvgNodeMeta, SvgError> {
    let class_attr = attribute_value(tag, "class").map_or_default(str::trim);
    let classes = if class_attr.is_empty() {
        Vec::new()
    } else {
        class_attr
            .split_ascii_whitespace()
            .map(str::to_string)
            .collect()
    };
    let style = attribute_value(tag, "style").map(str::to_string);
    let transform = attribute_value(tag, "transform").map(str::to_string);
    if let Some(transform) = transform.as_deref() {
        parse_transform_list(transform)?;
    }

    let attrs = collect_attributes(tag)
        .into_iter()
        .filter(|(name, _)| !reserved.contains(&name.as_str()))
        .map(|(name, value)| SvgAttr::new(name, value))
        .collect();

    Ok(SvgNodeMeta {
        source_tag: Some(source_tag.to_string()),
        classes,
        style,
        transform,
        attrs,
    })
}

fn collect_attributes(tag: &str) -> Vec<(String, String)> {
    let bytes = tag.as_bytes();
    let mut i = 0usize;
    let mut out = Vec::new();

    while i < bytes.len() && bytes[i] != b'<' {
        i += 1;
    }
    if i < bytes.len() {
        i += 1;
    }
    while i < bytes.len() && !(bytes[i] as char).is_ascii_whitespace() && bytes[i] != b'>' {
        i += 1;
    }

    while i < bytes.len() {
        while i < bytes.len() && ((bytes[i] as char).is_ascii_whitespace() || bytes[i] == b'/') {
            i += 1;
        }
        if i >= bytes.len() || bytes[i] == b'>' {
            break;
        }

        let name_start = i;
        while i < bytes.len()
            && !matches!(bytes[i], b'=' | b'>' | b'/' | b' ' | b'\n' | b'\r' | b'\t')
        {
            i += 1;
        }
        let Some(name) = tag.get(name_start..i) else {
            break;
        };
        while i < bytes.len() && (bytes[i] as char).is_ascii_whitespace() {
            i += 1;
        }
        if bytes.get(i) == Some(&b'=') {
            i += 1;
            while i < bytes.len() && (bytes[i] as char).is_ascii_whitespace() {
                i += 1;
            }
            let quote = bytes.get(i).copied().unwrap_or(b' ');
            if !matches!(quote, b'\'' | b'"') {
                break;
            }
            i += 1;
            let value_start = i;
            while i < bytes.len() && bytes[i] != quote {
                i += 1;
            }
            let value = tag.get(value_start..i).unwrap_or_default().to_string();
            out.push((name.to_string(), value));
        } else {
            out.push((name.to_string(), String::new()));
        }
        if i < bytes.len() {
            i += 1;
        }
    }

    out
}

fn find_tag<'a>(markup: &'a str, name: &str) -> Option<&'a str> {
    let bytes = markup.as_bytes();
    let needle = name.as_bytes();
    let mut i = 0usize;

    while i + needle.len() + 1 < bytes.len() {
        if bytes[i] == b'<'
            && bytes.get(i + 1..i + 1 + needle.len()) == Some(needle)
            && matches!(
                bytes.get(i + 1 + needle.len()).copied(),
                Some(b' ' | b'\n' | b'\r' | b'\t' | b'/' | b'>')
            )
        {
            let after = &markup[i..];
            let end = after.find('>')?;
            return Some(&after[..=end]);
        }
        i += 1;
    }

    None
}

fn attribute_value<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let bytes = tag.as_bytes();
    let needle = name.as_bytes();
    let mut i = 0usize;

    while i + needle.len() < bytes.len() {
        if bytes.get(i..i + needle.len()) == Some(needle)
            && is_attr_boundary(bytes.get(i.wrapping_sub(1)).copied())
        {
            let mut cursor = i + needle.len();
            while matches!(bytes.get(cursor), Some(b' ' | b'\n' | b'\r' | b'\t')) {
                cursor += 1;
            }
            if bytes.get(cursor) != Some(&b'=') {
                i += needle.len();
                continue;
            }
            cursor += 1;
            while matches!(bytes.get(cursor), Some(b' ' | b'\n' | b'\r' | b'\t')) {
                cursor += 1;
            }

            let quote = match bytes.get(cursor).copied() {
                Some(b'"' | b'\'') => bytes[cursor],
                _ => {
                    i += needle.len();
                    continue;
                }
            };
            let start = cursor + 1;
            let end = bytes[start..]
                .iter()
                .position(|byte| *byte == quote)
                .map(|offset| start + offset)?;
            return tag.get(start..end);
        }

        i += 1;
    }

    None
}

fn is_attr_boundary(prev: Option<u8>) -> bool {
    matches!(
        prev,
        None | Some(b'<' | b' ' | b'\n' | b'\r' | b'\t' | b'/')
    )
}

fn parse_size_from_tag(tag: &str) -> Result<Option<SvgSize>, SvgError> {
    let width = attribute_value(tag, "width")
        .map(parse_numeric_attr)
        .transpose()?
        .flatten();
    let height = attribute_value(tag, "height")
        .map(parse_numeric_attr)
        .transpose()?
        .flatten();

    match (width, height) {
        (Some(width), Some(height)) => Ok(Some(SvgSize::new(width, height)?)),
        _ => Ok(None),
    }
}

fn parse_view_box(raw: &str) -> Result<Option<SvgViewBox>, SvgError> {
    let numbers = raw
        .split(|ch: char| ch.is_ascii_whitespace() || ch == ',')
        .filter(|part| !part.trim().is_empty())
        .map(|part| {
            part.trim()
                .parse::<f32>()
                .map_err(|_| SvgError::InvalidAttribute("viewBox"))
        })
        .collect::<Result<Vec<_>, _>>()?;

    if numbers.is_empty() {
        return Ok(None);
    }
    if numbers.len() != 4 {
        return Err(SvgError::InvalidAttribute("viewBox"));
    }

    SvgViewBox::new(numbers[0], numbers[1], numbers[2], numbers[3])
        .map(Some)
        .map_err(|_| SvgError::InvalidAttribute("viewBox"))
}

fn parse_coord_attr(tag: &str, name: &'static str) -> Result<Option<f32>, SvgError> {
    attribute_value(tag, name)
        .map(parse_numeric_attr)
        .transpose()
        .map(Option::flatten)
}

fn parse_coord_attr_with_default(
    tag: &str,
    name: &'static str,
    default: f32,
) -> Result<f32, SvgError> {
    Ok(parse_coord_attr(tag, name)?.unwrap_or(default))
}

fn parse_numeric_attr(raw: &str) -> Result<Option<f32>, SvgError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }

    let numeric = trimmed.trim_end_matches(|ch: char| ch.is_ascii_alphabetic() || ch == '%');
    numeric
        .parse::<f32>()
        .map(Some)
        .map_err(|_| SvgError::InvalidAttribute("size"))
}

fn parse_points_attr(raw: &str) -> Result<Vec<SvgPoint>, SvgError> {
    let numbers = raw
        .split(|ch: char| ch.is_ascii_whitespace() || ch == ',')
        .filter(|part| !part.trim().is_empty())
        .map(|part| {
            part.trim()
                .parse::<f32>()
                .map_err(|_| SvgError::InvalidAttribute("points"))
        })
        .collect::<Result<Vec<_>, _>>()?;

    if numbers.len() < 4 || numbers.len() % 2 != 0 {
        return Err(SvgError::InvalidAttribute("points"));
    }

    Ok(numbers
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| SvgPoint::new(pair[0], pair[1]))
        .collect())
}

fn ellipse_path(cx: f32, cy: f32, rx: f32, ry: f32) -> Result<SvgPathData, SvgError> {
    let k = 0.552_284_8_f32;
    let p0 = SvgPoint::new(cx + rx, cy);
    let p1 = SvgPoint::new(cx, cy + ry);
    let p2 = SvgPoint::new(cx - rx, cy);
    let p3 = SvgPoint::new(cx, cy - ry);
    let c0a = SvgPoint::new(cx + rx, cy + ry * k);
    let c0b = SvgPoint::new(cx + rx * k, cy + ry);
    let c1a = SvgPoint::new(cx - rx * k, cy + ry);
    let c1b = SvgPoint::new(cx - rx, cy + ry * k);
    let c2a = SvgPoint::new(cx - rx, cy - ry * k);
    let c2b = SvgPoint::new(cx - rx * k, cy - ry);
    let c3a = SvgPoint::new(cx + rx * k, cy - ry);
    let c3b = SvgPoint::new(cx + rx, cy - ry * k);

    let mut output = String::new();
    output.push_str(&format!("M{:.4},{:.4}", p0.x, p0.y));
    push_cubic(&mut output, c0a, c0b, p1);
    push_cubic(&mut output, c1a, c1b, p2);
    push_cubic(&mut output, c2a, c2b, p3);
    push_cubic(&mut output, c3a, c3b, p0);
    output.push('Z');
    SvgPathData::new(output)
}

fn rounded_rect_path(
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    rx: f32,
    ry: f32,
) -> Result<SvgPathData, SvgError> {
    let k = 0.552_284_8_f32;
    let mut output = String::new();
    output.push_str(&format!("M{:.4},{:.4}", x + rx, y));
    output.push_str(&format!("L{:.4},{:.4}", x + width - rx, y));
    push_cubic(
        &mut output,
        SvgPoint::new(x + width - rx + rx * k, y),
        SvgPoint::new(x + width, y + ry - ry * k),
        SvgPoint::new(x + width, y + ry),
    );
    output.push_str(&format!("L{:.4},{:.4}", x + width, y + height - ry));
    push_cubic(
        &mut output,
        SvgPoint::new(x + width, y + height - ry + ry * k),
        SvgPoint::new(x + width - rx + rx * k, y + height),
        SvgPoint::new(x + width - rx, y + height),
    );
    output.push_str(&format!("L{:.4},{:.4}", x + rx, y + height));
    push_cubic(
        &mut output,
        SvgPoint::new(x + rx - rx * k, y + height),
        SvgPoint::new(x, y + height - ry + ry * k),
        SvgPoint::new(x, y + height - ry),
    );
    output.push_str(&format!("L{:.4},{:.4}", x, y + ry));
    push_cubic(
        &mut output,
        SvgPoint::new(x, y + ry - ry * k),
        SvgPoint::new(x + rx - rx * k, y),
        SvgPoint::new(x + rx, y),
    );
    output.push('Z');
    SvgPathData::new(output)
}

fn push_cubic(out: &mut String, c1: SvgPoint, c2: SvgPoint, point: SvgPoint) {
    out.push_str(&format!(
        "C{:.4},{:.4} {:.4},{:.4} {:.4},{:.4}",
        c1.x, c1.y, c2.x, c2.y, point.x, point.y
    ));
}
