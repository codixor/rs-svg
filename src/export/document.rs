use crate::xml::{is_qname, push_attribute};
use crate::{
    SvgAnimation, SvgAttr, SvgDefs, SvgDocument, SvgDocumentNode, SvgError, SvgFilterPrimitive,
    SvgLinkNode, SvgNodeStyle, SvgPathArtifact, SvgPathWriteCfg, SvgTextNode, SvgViewBox,
    format_num, minify_svg, parse_transform_list, rewrite_path_data, svg_base64,
    svg_data_uri_base64, svgz_base64, transform_path_data,
};
use rs_html::encode_text_to_string;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SvgDocumentWriteCfg {
    pub path_write: SvgPathWriteCfg,
    pub minify: bool,
    pub flatten_transforms: bool,
}

impl SvgDocumentWriteCfg {
    #[must_use]
    pub fn new() -> Self {
        Self {
            path_write: SvgPathWriteCfg::new(),
            minify: false,
            flatten_transforms: false,
        }
    }

    #[must_use]
    pub fn with_path_write(mut self, path_write: SvgPathWriteCfg) -> Self {
        self.path_write = path_write;
        self
    }

    #[must_use]
    pub fn with_minify(mut self, minify: bool) -> Self {
        self.minify = minify;
        self
    }

    #[must_use]
    pub fn with_flattened_transforms(mut self, flatten_transforms: bool) -> Self {
        self.flatten_transforms = flatten_transforms;
        self
    }
}

impl Default for SvgDocumentWriteCfg {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct LoweredSvgDocumentArtifact {
    pub markup: String,
    pub view_box: Option<SvgViewBox>,
    pub size: Option<crate::SvgSize>,
    pub defs: SvgDefs,
    pub node_count: usize,
}

impl LoweredSvgDocumentArtifact {
    #[must_use]
    pub fn minified_markup(&self) -> String {
        minify_svg(&self.markup, crate::SvgCompressionCfg::default())
    }

    #[must_use]
    pub fn base64(&self) -> String {
        svg_base64(&self.markup)
    }

    #[must_use]
    pub fn data_uri_base64(&self) -> String {
        svg_data_uri_base64(&self.markup)
    }

    pub fn svgz_base64(&self) -> std::io::Result<String> {
        svgz_base64(&self.markup)
    }
}

/// Serializes a document, preserving attribute values including empty strings and whitespace.
/// Returns an error if a custom attribute name is not an XML qualified name.
pub fn lower_document(
    doc: &SvgDocument,
    cfg: SvgDocumentWriteCfg,
) -> Result<LoweredSvgDocumentArtifact, SvgError> {
    write_document(doc, cfg, true)
}

pub(crate) fn write_document(
    doc: &SvgDocument,
    cfg: SvgDocumentWriteCfg,
    rewrite_paths: bool,
) -> Result<LoweredSvgDocumentArtifact, SvgError> {
    let mut markup = String::new();
    markup.push_str("<svg");
    if doc.include_xmlns {
        push_attr(&mut markup, "xmlns", Some("http://www.w3.org/2000/svg"));
        push_attr(
            &mut markup,
            "xmlns:xlink",
            Some("http://www.w3.org/1999/xlink"),
        );
    }
    if let Some(view_box) = doc.view_box {
        let value = format!(
            "{} {} {} {}",
            format_num(view_box.x, cfg.path_write.precision),
            format_num(view_box.y, cfg.path_write.precision),
            format_num(view_box.width, cfg.path_write.precision),
            format_num(view_box.height, cfg.path_write.precision),
        );
        push_attr(&mut markup, "viewBox", Some(&value));
    }
    if let Some(size) = doc.size {
        push_attr(
            &mut markup,
            "width",
            Some(&format_num(size.width, cfg.path_write.precision)),
        );
        push_attr(
            &mut markup,
            "height",
            Some(&format_num(size.height, cfg.path_write.precision)),
        );
    }
    push_custom_attrs(&mut markup, &doc.attrs)?;
    markup.push('>');

    if has_defs(&doc.defs) {
        markup.push_str("<defs>");
        emit_defs(&mut markup, &doc.defs, cfg, rewrite_paths)?;
        markup.push_str("</defs>");
    }

    for node in &doc.nodes {
        emit_node(&mut markup, node, cfg, rewrite_paths)?;
    }
    markup.push_str("</svg>");

    if cfg.minify {
        markup = minify_svg(&markup, crate::SvgCompressionCfg::default());
    }

    Ok(LoweredSvgDocumentArtifact {
        markup,
        view_box: doc.view_box,
        size: doc.size,
        defs: doc.defs.clone(),
        node_count: doc.nodes.len(),
    })
}

fn has_defs(defs: &SvgDefs) -> bool {
    !(defs.filters.is_empty()
        && defs.linear_gradients.is_empty()
        && defs.radial_gradients.is_empty()
        && defs.symbols.is_empty())
}

fn emit_defs(
    out: &mut String,
    defs: &SvgDefs,
    cfg: SvgDocumentWriteCfg,
    rewrite_paths: bool,
) -> Result<(), SvgError> {
    for gradient in &defs.linear_gradients {
        out.push_str("<linearGradient");
        push_attr(out, "id", Some(&gradient.id));
        push_attr(out, "x1", gradient.x1.as_deref());
        push_attr(out, "y1", gradient.y1.as_deref());
        push_attr(out, "x2", gradient.x2.as_deref());
        push_attr(out, "y2", gradient.y2.as_deref());
        push_attr(out, "gradientUnits", gradient.gradient_units.as_deref());
        push_attr(
            out,
            "gradientTransform",
            gradient.gradient_transform.as_deref(),
        );
        push_attr(out, "spreadMethod", gradient.spread_method.as_deref());
        push_attr(out, "href", gradient.href.as_deref());
        push_attr(out, "xlink:href", gradient.href.as_deref());
        push_custom_attrs(out, &gradient.attrs)?;
        out.push('>');
        for stop in &gradient.stops {
            out.push_str("<stop");
            push_attr(out, "offset", Some(&stop.offset));
            push_attr(out, "stop-color", Some(&stop.color));
            if let Some(opacity) = stop.opacity {
                push_attr(out, "stop-opacity", Some(&format_num(opacity, 4)));
            }
            push_custom_attrs(out, &stop.attrs)?;
            out.push_str("/>");
        }
        out.push_str("</linearGradient>");
    }
    for gradient in &defs.radial_gradients {
        out.push_str("<radialGradient");
        push_attr(out, "id", Some(&gradient.id));
        push_attr(out, "cx", gradient.cx.as_deref());
        push_attr(out, "cy", gradient.cy.as_deref());
        push_attr(out, "r", gradient.r.as_deref());
        push_attr(out, "fx", gradient.fx.as_deref());
        push_attr(out, "fy", gradient.fy.as_deref());
        push_attr(out, "fr", gradient.fr.as_deref());
        push_attr(out, "gradientUnits", gradient.gradient_units.as_deref());
        push_attr(
            out,
            "gradientTransform",
            gradient.gradient_transform.as_deref(),
        );
        push_attr(out, "spreadMethod", gradient.spread_method.as_deref());
        push_attr(out, "href", gradient.href.as_deref());
        push_attr(out, "xlink:href", gradient.href.as_deref());
        push_custom_attrs(out, &gradient.attrs)?;
        out.push('>');
        for stop in &gradient.stops {
            out.push_str("<stop");
            push_attr(out, "offset", Some(&stop.offset));
            push_attr(out, "stop-color", Some(&stop.color));
            if let Some(opacity) = stop.opacity {
                push_attr(out, "stop-opacity", Some(&format_num(opacity, 4)));
            }
            push_custom_attrs(out, &stop.attrs)?;
            out.push_str("/>");
        }
        out.push_str("</radialGradient>");
    }
    for filter in &defs.filters {
        out.push_str("<filter");
        push_attr(out, "id", Some(&filter.id));
        push_attr(out, "x", filter.x.as_deref());
        push_attr(out, "y", filter.y.as_deref());
        push_attr(out, "width", filter.width.as_deref());
        push_attr(out, "height", filter.height.as_deref());
        push_attr(out, "filterUnits", filter.filter_units.as_deref());
        push_attr(
            out,
            "color-interpolation-filters",
            filter.color_interpolation_filters.as_deref(),
        );
        push_custom_attrs(out, &filter.attrs)?;
        out.push('>');
        for primitive in &filter.primitives {
            emit_filter_primitive(out, primitive)?;
        }
        out.push_str("</filter>");
    }
    for symbol in &defs.symbols {
        out.push_str("<symbol");
        push_attr(out, "id", Some(&symbol.id));
        if let Some(view_box) = symbol.view_box {
            let value = format!(
                "{} {} {} {}",
                format_num(view_box.x, 4),
                format_num(view_box.y, 4),
                format_num(view_box.width, 4),
                format_num(view_box.height, 4),
            );
            push_attr(out, "viewBox", Some(&value));
        }
        if let Some(size) = symbol.size {
            push_attr(out, "width", Some(&format_num(size.width, 4)));
            push_attr(out, "height", Some(&format_num(size.height, 4)));
        }
        push_custom_attrs(out, &symbol.attrs)?;
        out.push('>');
        for node in &symbol.nodes {
            emit_node(out, node, cfg, rewrite_paths)?;
        }
        out.push_str("</symbol>");
    }
    Ok(())
}

fn emit_filter_primitive(out: &mut String, primitive: &SvgFilterPrimitive) -> Result<(), SvgError> {
    out.push('<');
    out.push_str(primitive.tag_name());
    push_custom_attrs(out, primitive.attrs())?;
    if primitive.children().is_empty() {
        out.push_str("/>");
        return Ok(());
    }
    out.push('>');
    for child in primitive.children() {
        emit_filter_primitive(out, child)?;
    }
    out.push_str("</");
    out.push_str(primitive.tag_name());
    out.push('>');
    Ok(())
}

fn emit_node(
    out: &mut String,
    node: &SvgDocumentNode,
    cfg: SvgDocumentWriteCfg,
    rewrite_paths: bool,
) -> Result<(), SvgError> {
    match node {
        SvgDocumentNode::Path(path) => emit_path(out, path, cfg, rewrite_paths),
        SvgDocumentNode::Group(group) => {
            out.push_str("<g");
            push_style(out, &group.style)?;
            out.push('>');
            emit_animations(out, &group.style.animations)?;
            for child in &group.children {
                emit_node(out, child, cfg, rewrite_paths)?;
            }
            out.push_str("</g>");
            Ok(())
        }
        SvgDocumentNode::Link(node) => emit_link(out, node, cfg, rewrite_paths),
        SvgDocumentNode::Use(node) => {
            out.push_str("<use");
            push_attr(out, "href", Some(&node.href));
            push_attr(out, "xlink:href", Some(&node.href));
            if let Some(x) = node.x {
                push_attr(out, "x", Some(&format_num(x, cfg.path_write.precision)));
            }
            if let Some(y) = node.y {
                push_attr(out, "y", Some(&format_num(y, cfg.path_write.precision)));
            }
            if let Some(width) = node.width {
                push_attr(
                    out,
                    "width",
                    Some(&format_num(width, cfg.path_write.precision)),
                );
            }
            if let Some(height) = node.height {
                push_attr(
                    out,
                    "height",
                    Some(&format_num(height, cfg.path_write.precision)),
                );
            }
            push_style(out, &node.style)?;
            if node.style.animations.is_empty() {
                out.push_str("/>");
            } else {
                out.push('>');
                emit_animations(out, &node.style.animations)?;
                out.push_str("</use>");
            }
            Ok(())
        }
        SvgDocumentNode::Text(node) => emit_text(out, node, cfg),
    }
}

fn emit_link(
    out: &mut String,
    node: &SvgLinkNode,
    cfg: SvgDocumentWriteCfg,
    rewrite_paths: bool,
) -> Result<(), SvgError> {
    out.push_str("<a");
    push_attr(out, "href", Some(&node.href));
    push_attr(out, "xlink:href", Some(&node.href));
    push_attr(out, "target", node.target.as_deref());
    push_attr(out, "rel", node.rel.as_deref());
    push_attr(out, "title", node.title.as_deref());
    push_attr(out, "download", node.download.as_deref());
    push_style(out, &node.style)?;
    out.push('>');
    emit_animations(out, &node.style.animations)?;
    for child in &node.children {
        emit_node(out, child, cfg, rewrite_paths)?;
    }
    out.push_str("</a>");
    Ok(())
}

fn emit_path(
    out: &mut String,
    path: &SvgPathArtifact,
    cfg: SvgDocumentWriteCfg,
    rewrite_paths: bool,
) -> Result<(), SvgError> {
    out.push_str("<path");
    if let Some(id) = &path.id {
        push_attr(out, "id", Some(id.as_str()));
    }
    if let Some(class_attr) = path.meta.class_attr() {
        push_attr(out, "class", Some(&class_attr));
    }
    if let Some(style) = &path.meta.style {
        push_attr(out, "style", Some(style));
    }
    let mut data = path.data.clone();
    let mut transform = path.meta.transform.clone();
    if cfg.flatten_transforms
        && path.meta.can_flatten_transform()
        && let Some(raw) = transform.as_deref()
    {
        let affine = parse_transform_list(raw)?.to_affine();
        data = transform_path_data(&data, affine, cfg.path_write)?;
        transform = None;
    }
    if let Some(transform) = transform.as_deref() {
        push_attr(out, "transform", Some(transform));
    }
    push_custom_attrs(out, &path.meta.attrs)?;
    if rewrite_paths {
        data = rewrite_path_data(&data, cfg.path_write)?;
    }
    push_attr(out, "d", Some(data.as_str()));
    out.push_str("/>");
    Ok(())
}

fn emit_text(
    out: &mut String,
    node: &SvgTextNode,
    cfg: SvgDocumentWriteCfg,
) -> Result<(), SvgError> {
    out.push_str("<text");
    push_attr(
        out,
        "x",
        Some(&format_num(node.x, cfg.path_write.precision)),
    );
    push_attr(
        out,
        "y",
        Some(&format_num(node.y, cfg.path_write.precision)),
    );
    if let Some(anchor) = node.anchor {
        push_attr(out, "text-anchor", Some(anchor.as_str()));
    }
    push_style(out, &node.style)?;
    out.push('>');
    if !node.text.is_empty() {
        push_escaped_text(out, &node.text);
    }
    for span in &node.spans {
        out.push_str("<tspan");
        if let Some(dx) = span.dx {
            push_attr(out, "dx", Some(&format_num(dx, cfg.path_write.precision)));
        }
        if let Some(dy) = span.dy {
            push_attr(out, "dy", Some(&format_num(dy, cfg.path_write.precision)));
        }
        push_style(out, &span.style)?;
        out.push('>');
        push_escaped_text(out, &span.text);
        emit_animations(out, &span.style.animations)?;
        out.push_str("</tspan>");
    }
    emit_animations(out, &node.style.animations)?;
    out.push_str("</text>");
    Ok(())
}

fn emit_animations(out: &mut String, animations: &[SvgAnimation]) -> Result<(), SvgError> {
    for animation in animations {
        match animation.kind {
            crate::animation::SvgAnimationKind::Attribute => out.push_str("<animate"),
            crate::animation::SvgAnimationKind::Transform => out.push_str("<animateTransform"),
        }
        push_attr(out, "attributeName", Some(&animation.attribute_name));
        if let Some(transform_type) = animation.transform_type.as_deref() {
            push_attr(out, "type", Some(transform_type));
        }
        push_attr(out, "from", animation.from.as_deref());
        push_attr(out, "to", animation.to.as_deref());
        push_attr(out, "by", animation.by.as_deref());
        if !animation.values.is_empty() {
            push_attr(out, "values", Some(&animation.values.join(";")));
        }
        if !animation.key_times.is_empty() {
            let values = animation
                .key_times
                .iter()
                .map(|value| format_num(*value, 4))
                .collect::<Vec<_>>()
                .join(";");
            push_attr(out, "keyTimes", Some(&values));
        }
        if !animation.key_splines.is_empty() {
            push_attr(out, "keySplines", Some(&animation.key_splines.join(";")));
        }
        push_attr(out, "dur", Some(&animation.dur));
        push_attr(out, "begin", animation.begin.as_deref());
        if let Some(repeat) = &animation.repeat {
            match repeat {
                crate::animation::SvgAnimationRepeat::Count(value) => {
                    push_attr(out, "repeatCount", Some(&format_num(*value, 4)));
                }
                crate::animation::SvgAnimationRepeat::Indefinite => {
                    push_attr(out, "repeatCount", Some("indefinite"));
                }
            }
        }
        push_attr(out, "fill", animation.fill.as_deref());
        push_attr(out, "calcMode", animation.calc_mode.as_deref());
        push_attr(out, "additive", animation.additive.as_deref());
        push_custom_attrs(out, &animation.attrs)?;
        out.push_str("/>");
    }
    Ok(())
}

fn push_style(out: &mut String, style: &SvgNodeStyle) -> Result<(), SvgError> {
    push_attr(out, "id", style.id.as_deref());
    if let Some(class_attr) = style.class_attr() {
        push_attr(out, "class", Some(&class_attr));
    }
    push_attr(out, "style", style.style.as_deref());
    push_attr(out, "transform", style.transform.as_deref());
    push_custom_attrs(out, &style.attrs)
}

fn push_custom_attrs(out: &mut String, attrs: &[SvgAttr]) -> Result<(), SvgError> {
    for attr in attrs {
        if !is_qname(&attr.name) {
            return Err(SvgError::InvalidAttribute("XML attribute name"));
        }
        push_attribute(out, &attr.name, &attr.value);
    }
    Ok(())
}

fn push_attr(out: &mut String, name: &'static str, value: Option<&str>) {
    if let Some(value) = value {
        push_attribute(out, name, value);
    }
}

fn push_escaped_text(out: &mut String, value: &str) {
    let _ = encode_text_to_string(value, out);
}
