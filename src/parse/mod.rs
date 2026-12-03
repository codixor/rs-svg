use std::collections::BTreeMap;
use std::rc::Rc;

use crate::{
    SvgAffine, SvgArtifact, SvgAttr, SvgError, SvgNodeMeta, SvgPathArtifact, SvgPathData,
    SvgPathId, SvgPathSet, SvgPathWriteCfg, SvgPoint, SvgSize, SvgViewBox, emit_polyline_path_data,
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
    let document = roxmltree::Document::parse(source.markup.as_str())
        .map_err(|_| SvgError::InvalidAttribute("SVG XML"))?;
    let root = document.root_element();
    if root.tag_name().name() != "svg" || !is_svg_element(root, true) {
        return Err(SvgError::MissingSvgRoot);
    }
    let parsed_view_box = root
        .attribute("viewBox")
        .map(parse_view_box)
        .transpose()?
        .flatten();
    let outer = Element {
        node: root,
        viewport: source.size,
    };
    let parsed_size = match (outer.length("width")?, outer.length("height")?) {
        (Some(w), Some(h)) => Some(SvgSize::new(w, h)?),
        _ => None,
    };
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

    let viewport = resolved_view_box
        .map(|v| SvgSize {
            width: v.width,
            height: v.height,
        })
        .or(resolved_size);
    let paths = collect_paths(root, viewport, cfg)?;
    let paths = SvgPathSet::new(paths)?;

    Ok(ParsedSvgArtifact {
        source,
        resolved_view_box,
        resolved_size,
        paths,
    })
}

#[derive(Clone, Copy)]
struct Element<'a, 'input> {
    node: roxmltree::Node<'a, 'input>,
    viewport: Option<SvgSize>,
}

impl Element<'_, '_> {
    fn length(self, name: &'static str) -> Result<Option<f32>, SvgError> {
        self.node
            .attribute(name)
            .map(|raw| resolve_length(raw, name, self.viewport))
            .transpose()
    }

    fn coord(self, name: &'static str) -> Result<f32, SvgError> {
        Ok(self.length(name)?.unwrap_or(0.0))
    }
}

fn is_svg_element(node: roxmltree::Node<'_, '_>, allow_unqualified: bool) -> bool {
    match node.tag_name().namespace() {
        Some(namespace) => namespace == "http://www.w3.org/2000/svg",
        None => allow_unqualified,
    }
}

fn combined(parent: Option<SvgAffine>, child: Option<SvgAffine>) -> Option<SvgAffine> {
    match (parent, child) {
        (Some(parent), Some(child)) => Some(child.then(parent)),
        _ => child.or(parent),
    }
}

// Inherited SVG paint properties carried by standalone geometry. Group opacity,
// filters and clipping apply to composited groups and cannot be copied to each path.
const INHERITED_PAINT: &[&str] = &[
    "color",
    "fill",
    "fill-opacity",
    "fill-rule",
    "paint-order",
    "stroke",
    "stroke-dasharray",
    "stroke-dashoffset",
    "stroke-linecap",
    "stroke-linejoin",
    "stroke-miterlimit",
    "stroke-opacity",
    "stroke-width",
];

type Paint<'a> = Rc<BTreeMap<&'static str, &'a str>>;

fn container_paint<'a>(mut parent: Paint<'a>, node: roxmltree::Node<'a, '_>) -> Paint<'a> {
    for &key in INHERITED_PAINT {
        let value = crate::path::inline_style_value(node.attribute("style"), key)
            .or_else(|| node.attribute(key).map(str::trim));
        if let Some(value) = value {
            if value.eq_ignore_ascii_case("initial") {
                Rc::make_mut(&mut parent).remove(key);
            } else if !inherits(value) {
                Rc::make_mut(&mut parent).insert(key, value);
            }
        }
    }
    parent
}

fn inherits(value: &str) -> bool {
    value.eq_ignore_ascii_case("inherit") || value.eq_ignore_ascii_case("unset")
}

fn apply_inherited_paint(meta: &mut SvgNodeMeta, parent: &Paint<'_>) {
    let mut resolved_keywords = Vec::new();
    for &key in INHERITED_PAINT {
        let local = meta.presentation_value(key);
        let value = match local {
            None => parent.get(key).copied(),
            Some(v) if inherits(v) => parent.get(key).copied(),
            Some(v) if v.eq_ignore_ascii_case("initial") => None,
            Some(_) => continue,
        };
        if local.is_some() {
            // The detached path no longer has its source parent. Remove explicit
            // CSS-wide keywords so the resolved presentation attribute takes effect.
            if crate::path::inline_style_value(meta.style.as_deref(), key).is_some() {
                resolved_keywords.push(key);
            }
            meta.attrs.retain(|attr| attr.name != key);
        }
        if let Some(value) = value {
            meta.set_attr(key, value);
        }
    }
    if !resolved_keywords.is_empty()
        && let Some(style) = &meta.style
    {
        use std::fmt::Write;
        let mut retained = String::new();
        for decl in simplecss::DeclarationTokenizer::from(style.as_str()) {
            if !resolved_keywords
                .iter()
                .any(|key| decl.name.eq_ignore_ascii_case(key))
            {
                let important = if decl.important { " !important" } else { "" };
                let _ = write!(retained, "{}:{}{important};", decl.name, decl.value);
            }
        }
        meta.style = (!retained.is_empty()).then_some(retained);
    }
}

fn collect_paths(
    root: roxmltree::Node<'_, '_>,
    viewport: Option<SvgSize>,
    cfg: SvgParseCfg,
) -> Result<Vec<SvgPathArtifact>, SvgError> {
    let mut paths = Vec::new();
    let allow_unqualified = root.tag_name().namespace().is_none();
    let mut pending = vec![(root, None, viewport, Paint::default())];
    while let Some((node, parent_transform, viewport, parent_paint)) = pending.pop() {
        if !is_svg_element(node, allow_unqualified) {
            continue;
        }
        let tag = Element { node, viewport };
        let name = node.tag_name().name();
        if matches!(name, "svg" | "g" | "a" | "switch") {
            let local = node
                .attribute("transform")
                .map(parse_transform_list)
                .transpose()?
                .map(|t| t.to_affine());
            let mut transform = combined(parent_transform, local);
            let mut child_viewport = viewport;
            if name == "svg" && node != root {
                let (nested, coordinates) = nested_viewport(tag)?;
                transform = combined(transform, Some(nested));
                child_viewport = coordinates;
            }
            let paint = container_paint(parent_paint, node);
            pending.extend(
                node.children()
                    .rev()
                    .filter(roxmltree::Node::is_element)
                    .map(|n| (n, transform, child_viewport, Rc::clone(&paint))),
            );
            continue;
        }
        let mut path = match name {
            "path" => parse_path_tag(tag, cfg)?,
            _ if !cfg.include_basic_shapes => continue,
            "line" => parse_line_tag(tag)?,
            "polyline" | "polygon" => parse_points_tag(tag, name == "polygon", name)?,
            "rect" => parse_rect_tag(tag)?,
            "circle" => parse_circle_tag(tag)?,
            "ellipse" => parse_ellipse_tag(tag)?,
            _ => continue,
        };
        apply_inherited_paint(&mut path.meta, &parent_paint);
        paths.push(apply_transform(path, parent_transform, cfg)?);
    }
    Ok(paths)
}

fn parse_path_tag(tag: Element<'_, '_>, cfg: SvgParseCfg) -> Result<SvgPathArtifact, SvgError> {
    let d = tag
        .node
        .attribute("d")
        .ok_or(SvgError::EmptyPathData)
        .and_then(SvgPathData::new)?;
    if cfg.validate_path_data {
        parse_path_commands(&d)?;
    }
    let closed = d.as_str().trim_end().ends_with(['z', 'Z']);
    let id = tag.node.attribute("id").map(SvgPathId::new).transpose()?;
    let meta = parse_meta(tag, "path", &["id", "d", "class", "style", "transform"]);
    Ok(SvgPathArtifact::new(id, d, closed).with_meta(meta))
}

fn parse_line_tag(tag: Element<'_, '_>) -> Result<SvgPathArtifact, SvgError> {
    let id = tag.node.attribute("id").map(SvgPathId::new).transpose()?;
    let x1 = tag.coord("x1")?;
    let y1 = tag.coord("y1")?;
    let x2 = tag.coord("x2")?;
    let y2 = tag.coord("y2")?;
    let data = emit_polyline_path_data(&[SvgPoint::new(x1, y1), SvgPoint::new(x2, y2)], false)?;
    let meta = parse_meta(
        tag,
        "line",
        &["id", "x1", "y1", "x2", "y2", "class", "style", "transform"],
    );
    Ok(SvgPathArtifact::new(id, data, false).with_meta(meta))
}

fn parse_points_tag(
    tag: Element<'_, '_>,
    closed: bool,
    name: &str,
) -> Result<SvgPathArtifact, SvgError> {
    let id = tag.node.attribute("id").map(SvgPathId::new).transpose()?;
    let raw = tag
        .node
        .attribute("points")
        .ok_or(SvgError::InvalidAttribute("points"))?;
    let points = parse_points_attr(raw)?;
    let data = emit_polyline_path_data(&points, closed)?;
    let meta = parse_meta(tag, name, &["id", "points", "class", "style", "transform"]);
    Ok(SvgPathArtifact::new(id, data, closed).with_meta(meta))
}

fn parse_rect_tag(tag: Element<'_, '_>) -> Result<SvgPathArtifact, SvgError> {
    let id = tag.node.attribute("id").map(SvgPathId::new).transpose()?;
    let x = tag.coord("x")?;
    let y = tag.coord("y")?;
    let width = tag
        .length("width")?
        .ok_or(SvgError::InvalidAttribute("width"))?;
    let height = tag
        .length("height")?
        .ok_or(SvgError::InvalidAttribute("height"))?;
    if !(width.is_finite() && height.is_finite() && width > 0.0 && height > 0.0) {
        return Err(SvgError::InvalidAttribute("rect"));
    }

    let radius = |name| {
        if tag.node.attribute(name) == Some("auto") {
            Ok(None)
        } else {
            tag.length(name)
        }
    };
    let rx = radius("rx")?;
    let ry = radius("ry")?;
    let (rx, ry) = (
        rx.or(ry).unwrap_or_default().clamp(0.0, width * 0.5),
        ry.or(rx).unwrap_or_default().clamp(0.0, height * 0.5),
    );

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
    );
    Ok(SvgPathArtifact::new(id, data, true).with_meta(meta))
}

fn parse_circle_tag(tag: Element<'_, '_>) -> Result<SvgPathArtifact, SvgError> {
    let id = tag.node.attribute("id").map(SvgPathId::new).transpose()?;
    let cx = tag.coord("cx")?;
    let cy = tag.coord("cy")?;
    let r = tag.length("r")?.ok_or(SvgError::InvalidAttribute("r"))?;
    if !(r.is_finite() && r > 0.0) {
        return Err(SvgError::InvalidAttribute("circle"));
    }
    let data = ellipse_path(cx, cy, r, r)?;
    let meta = parse_meta(
        tag,
        "circle",
        &["id", "cx", "cy", "r", "class", "style", "transform"],
    );
    Ok(SvgPathArtifact::new(id, data, true).with_meta(meta))
}

fn parse_ellipse_tag(tag: Element<'_, '_>) -> Result<SvgPathArtifact, SvgError> {
    let id = tag.node.attribute("id").map(SvgPathId::new).transpose()?;
    let cx = tag.coord("cx")?;
    let cy = tag.coord("cy")?;
    let rx = tag.length("rx")?.ok_or(SvgError::InvalidAttribute("rx"))?;
    let ry = tag.length("ry")?.ok_or(SvgError::InvalidAttribute("ry"))?;
    if !(rx.is_finite() && ry.is_finite() && rx > 0.0 && ry > 0.0) {
        return Err(SvgError::InvalidAttribute("ellipse"));
    }
    let data = ellipse_path(cx, cy, rx, ry)?;
    let meta = parse_meta(
        tag,
        "ellipse",
        &["id", "cx", "cy", "rx", "ry", "class", "style", "transform"],
    );
    Ok(SvgPathArtifact::new(id, data, true).with_meta(meta))
}

fn apply_transform(
    mut path: SvgPathArtifact,
    parent: Option<SvgAffine>,
    cfg: SvgParseCfg,
) -> Result<SvgPathArtifact, SvgError> {
    let own = path
        .meta
        .transform
        .as_deref()
        .map(parse_transform_list)
        .transpose()?
        .map(|t| t.to_affine());
    if let Some(m) = combined(parent, own) {
        if cfg.flatten_transforms && path.meta.can_flatten_transform() {
            path.data = transform_path_data(&path.data, m, cfg.path_write)?;
            path.meta.transform = None;
        } else if parent.is_some() {
            path.meta.transform = Some(format!(
                "matrix({} {} {} {} {} {})",
                m.a, m.b, m.c, m.d, m.e, m.f
            ));
        }
    }
    Ok(path)
}

fn parse_meta(tag: Element<'_, '_>, name: &str, reserved: &[&str]) -> SvgNodeMeta {
    let node = tag.node;
    let mut attrs = Vec::new();
    for attr in node.attributes() {
        if attr.namespace().is_none() && reserved.contains(&attr.name()) {
            continue;
        }
        let qname = &node.document().input_text()[attr.range_qname()];
        if let Some((prefix, _)) = qname.split_once(':')
            && prefix != "xml"
            && let Some(uri) = attr.namespace()
        {
            let declaration = format!("xmlns:{prefix}");
            if !attrs.iter().any(|a: &SvgAttr| a.name == declaration) {
                attrs.push(SvgAttr::new(declaration, uri));
            }
        }
        attrs.push(SvgAttr::new(qname, attr.value()));
    }
    SvgNodeMeta {
        source_tag: Some(name.to_owned()),
        classes: node
            .attribute("class")
            .unwrap_or_default()
            .split_ascii_whitespace()
            .map(str::to_owned)
            .collect(),
        style: node.attribute("style").map(str::to_owned),
        transform: node.attribute("transform").map(str::to_owned),
        attrs,
    }
}

pub(crate) fn resolve_length(
    raw: &str,
    name: &'static str,
    viewport: Option<SvgSize>,
) -> Result<f32, SvgError> {
    use svgtypes::LengthUnit::{Cm, Em, Ex, In, Mm, None, Pc, Percent, Pt, Px};
    let error = || SvgError::InvalidAttribute(name);
    let raw = raw.trim();
    // Q is a quarter of a millimetre, introduced after the SVG 1.1 units.
    let value = if let Some(n) = raw.strip_suffix(['Q', 'q']) {
        n.parse::<f64>().map_err(|_| error())? * (96.0 / 101.6)
    } else {
        let length = raw.parse::<svgtypes::Length>().map_err(|_| error())?;
        let scale = match length.unit {
            None | Px => 1.0,
            In => 96.0,
            Cm => 96.0 / 2.54,
            Mm => 96.0 / 25.4,
            Pt => 96.0 / 72.0,
            Pc => 16.0,
            Percent => {
                let v = viewport.ok_or_else(error)?;
                let w = f64::from(v.width);
                let h = f64::from(v.height);
                match name {
                    "y" | "y1" | "y2" | "cy" | "ry" | "height" => h / 100.0,
                    "r" => w.hypot(h) / (std::f64::consts::SQRT_2 * 100.0),
                    _ => w / 100.0,
                }
            }
            Em | Ex => return Err(error()),
        };
        length.number * scale
    };
    let value = value as f32;
    value.is_finite().then_some(value).ok_or_else(error)
}

fn nested_viewport(tag: Element<'_, '_>) -> Result<(SvgAffine, Option<SvgSize>), SvgError> {
    use svgtypes::Align;
    let x = tag.coord("x")?;
    let y = tag.coord("y")?;
    let width = tag.length("width")?.or(tag.viewport.map(|v| v.width));
    let height = tag.length("height")?.or(tag.viewport.map(|v| v.height));
    let size = width
        .zip(height)
        .map(|(w, h)| SvgSize::new(w, h))
        .transpose()?;
    let Some(v) = tag
        .node
        .attribute("viewBox")
        .map(parse_view_box)
        .transpose()?
        .flatten()
    else {
        return Ok((SvgAffine::translate(x, y), size));
    };
    let size = size.ok_or(SvgError::InvalidAttribute("nested svg viewport"))?;
    let ratio = tag
        .node
        .attribute("preserveAspectRatio")
        .map(str::parse::<svgtypes::AspectRatio>)
        .transpose()
        .map_err(|_| SvgError::InvalidAttribute("preserveAspectRatio"))?
        .unwrap_or_default();
    let (mut sx, mut sy) = (size.width / v.width, size.height / v.height);
    if ratio.align != Align::None {
        sx = if ratio.slice { sx.max(sy) } else { sx.min(sy) };
        sy = sx;
    }
    let dx = match ratio.align {
        Align::XMidYMin | Align::XMidYMid | Align::XMidYMax => 0.5,
        Align::XMaxYMin | Align::XMaxYMid | Align::XMaxYMax => 1.0,
        _ => 0.0,
    };
    let dy = match ratio.align {
        Align::XMinYMid | Align::XMidYMid | Align::XMaxYMid => 0.5,
        Align::XMinYMax | Align::XMidYMax | Align::XMaxYMax => 1.0,
        _ => 0.0,
    };
    let matrix = SvgAffine::translate(-v.x, -v.y)
        .then(SvgAffine::scale(sx, sy))
        .then(SvgAffine::translate(
            x + dx * (size.width - v.width * sx),
            y + dy * (size.height - v.height * sy),
        ));
    Ok((
        matrix,
        Some(SvgSize {
            width: v.width,
            height: v.height,
        }),
    ))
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
