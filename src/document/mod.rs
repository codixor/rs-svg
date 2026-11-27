use crate::{SvgAnimation, SvgAttr, SvgError, SvgPathArtifact, SvgPathSet, SvgSize, SvgViewBox};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SvgDefs {
    pub filters: Vec<SvgFilterDef>,
    pub linear_gradients: Vec<SvgLinearGradientDef>,
    pub radial_gradients: Vec<SvgRadialGradientDef>,
    pub symbols: Vec<SvgSymbolDef>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgGradientStop {
    pub offset: String,
    pub color: String,
    pub opacity: Option<f32>,
    pub attrs: Vec<SvgAttr>,
}

impl SvgGradientStop {
    #[must_use]
    pub fn new(offset: impl Into<String>, color: impl Into<String>) -> Self {
        Self {
            offset: offset.into(),
            color: color.into(),
            opacity: None,
            attrs: Vec::new(),
        }
    }

    #[must_use]
    pub fn with_opacity(mut self, opacity: f32) -> Self {
        self.opacity = Some(opacity);
        self
    }

    #[must_use]
    pub fn with_attr(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        let name = name.into();
        let value = value.into();
        if let Some(existing) = self.attrs.iter_mut().find(|attr| attr.name == name) {
            existing.value = value;
            return self;
        }
        self.attrs.push(SvgAttr::new(name, value));
        self
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgLinearGradientDef {
    pub id: String,
    pub x1: Option<String>,
    pub y1: Option<String>,
    pub x2: Option<String>,
    pub y2: Option<String>,
    pub gradient_units: Option<String>,
    pub gradient_transform: Option<String>,
    pub spread_method: Option<String>,
    pub href: Option<String>,
    pub attrs: Vec<SvgAttr>,
    pub stops: Vec<SvgGradientStop>,
}

impl SvgLinearGradientDef {
    #[must_use]
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            x1: None,
            y1: None,
            x2: None,
            y2: None,
            gradient_units: None,
            gradient_transform: None,
            spread_method: None,
            href: None,
            attrs: Vec::new(),
            stops: Vec::new(),
        }
    }

    #[must_use]
    pub fn with_coords(
        mut self,
        x1: impl Into<String>,
        y1: impl Into<String>,
        x2: impl Into<String>,
        y2: impl Into<String>,
    ) -> Self {
        self.x1 = Some(x1.into());
        self.y1 = Some(y1.into());
        self.x2 = Some(x2.into());
        self.y2 = Some(y2.into());
        self
    }

    #[must_use]
    pub fn with_units(mut self, units: impl Into<String>) -> Self {
        self.gradient_units = Some(units.into());
        self
    }

    #[must_use]
    pub fn with_transform(mut self, transform: impl Into<String>) -> Self {
        self.gradient_transform = Some(transform.into());
        self
    }

    #[must_use]
    pub fn with_spread_method(mut self, spread_method: impl Into<String>) -> Self {
        self.spread_method = Some(spread_method.into());
        self
    }

    #[must_use]
    pub fn with_href(mut self, href: impl Into<String>) -> Self {
        self.href = Some(href.into());
        self
    }

    #[must_use]
    pub fn with_stop(mut self, stop: SvgGradientStop) -> Self {
        self.stops.push(stop);
        self
    }

    #[must_use]
    pub fn with_attr(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.attrs.push(SvgAttr::new(name, value));
        self
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgRadialGradientDef {
    pub id: String,
    pub cx: Option<String>,
    pub cy: Option<String>,
    pub r: Option<String>,
    pub fx: Option<String>,
    pub fy: Option<String>,
    pub fr: Option<String>,
    pub gradient_units: Option<String>,
    pub gradient_transform: Option<String>,
    pub spread_method: Option<String>,
    pub href: Option<String>,
    pub attrs: Vec<SvgAttr>,
    pub stops: Vec<SvgGradientStop>,
}

impl SvgRadialGradientDef {
    #[must_use]
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            cx: None,
            cy: None,
            r: None,
            fx: None,
            fy: None,
            fr: None,
            gradient_units: None,
            gradient_transform: None,
            spread_method: None,
            href: None,
            attrs: Vec::new(),
            stops: Vec::new(),
        }
    }

    #[must_use]
    pub fn with_center(
        mut self,
        cx: impl Into<String>,
        cy: impl Into<String>,
        r: impl Into<String>,
    ) -> Self {
        self.cx = Some(cx.into());
        self.cy = Some(cy.into());
        self.r = Some(r.into());
        self
    }

    #[must_use]
    pub fn with_focus(
        mut self,
        fx: impl Into<String>,
        fy: impl Into<String>,
        fr: Option<String>,
    ) -> Self {
        self.fx = Some(fx.into());
        self.fy = Some(fy.into());
        self.fr = fr;
        self
    }

    #[must_use]
    pub fn with_units(mut self, units: impl Into<String>) -> Self {
        self.gradient_units = Some(units.into());
        self
    }

    #[must_use]
    pub fn with_transform(mut self, transform: impl Into<String>) -> Self {
        self.gradient_transform = Some(transform.into());
        self
    }

    #[must_use]
    pub fn with_spread_method(mut self, spread_method: impl Into<String>) -> Self {
        self.spread_method = Some(spread_method.into());
        self
    }

    #[must_use]
    pub fn with_href(mut self, href: impl Into<String>) -> Self {
        self.href = Some(href.into());
        self
    }

    #[must_use]
    pub fn with_stop(mut self, stop: SvgGradientStop) -> Self {
        self.stops.push(stop);
        self
    }

    #[must_use]
    pub fn with_attr(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.attrs.push(SvgAttr::new(name, value));
        self
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum SvgFilterPrimitive {
    DropShadow {
        attrs: Vec<SvgAttr>,
    },
    Offset {
        attrs: Vec<SvgAttr>,
    },
    GaussianBlur {
        attrs: Vec<SvgAttr>,
    },
    Flood {
        attrs: Vec<SvgAttr>,
    },
    Composite {
        attrs: Vec<SvgAttr>,
    },
    Merge {
        attrs: Vec<SvgAttr>,
        children: Vec<SvgFilterPrimitive>,
    },
    MergeNode {
        attrs: Vec<SvgAttr>,
    },
}

impl SvgFilterPrimitive {
    #[must_use]
    pub fn drop_shadow() -> Self {
        Self::DropShadow { attrs: Vec::new() }
    }

    #[must_use]
    pub fn offset() -> Self {
        Self::Offset { attrs: Vec::new() }
    }

    #[must_use]
    pub fn gaussian_blur() -> Self {
        Self::GaussianBlur { attrs: Vec::new() }
    }

    #[must_use]
    pub fn flood() -> Self {
        Self::Flood { attrs: Vec::new() }
    }

    #[must_use]
    pub fn composite() -> Self {
        Self::Composite { attrs: Vec::new() }
    }

    #[must_use]
    pub fn merge() -> Self {
        Self::Merge {
            attrs: Vec::new(),
            children: Vec::new(),
        }
    }

    #[must_use]
    pub fn merge_node() -> Self {
        Self::MergeNode { attrs: Vec::new() }
    }

    #[must_use]
    pub fn with_attr(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.attrs_mut().push(SvgAttr::new(name, value));
        self
    }

    #[must_use]
    pub fn with_child(mut self, child: SvgFilterPrimitive) -> Self {
        match &mut self {
            Self::Merge { children, .. } => children.push(child),
            _ => debug_assert!(false, "only feMerge accepts filter primitive children"),
        }
        self
    }

    #[must_use]
    pub fn attrs(&self) -> &[SvgAttr] {
        match self {
            Self::DropShadow { attrs }
            | Self::Offset { attrs }
            | Self::GaussianBlur { attrs }
            | Self::Flood { attrs }
            | Self::Composite { attrs }
            | Self::Merge { attrs, .. }
            | Self::MergeNode { attrs } => attrs,
        }
    }

    #[must_use]
    pub fn children(&self) -> &[SvgFilterPrimitive] {
        match self {
            Self::Merge { children, .. } => children,
            _ => &[],
        }
    }

    #[must_use]
    pub const fn tag_name(&self) -> &'static str {
        match self {
            Self::DropShadow { .. } => "feDropShadow",
            Self::Offset { .. } => "feOffset",
            Self::GaussianBlur { .. } => "feGaussianBlur",
            Self::Flood { .. } => "feFlood",
            Self::Composite { .. } => "feComposite",
            Self::Merge { .. } => "feMerge",
            Self::MergeNode { .. } => "feMergeNode",
        }
    }

    fn attrs_mut(&mut self) -> &mut Vec<SvgAttr> {
        match self {
            Self::DropShadow { attrs }
            | Self::Offset { attrs }
            | Self::GaussianBlur { attrs }
            | Self::Flood { attrs }
            | Self::Composite { attrs }
            | Self::Merge { attrs, .. }
            | Self::MergeNode { attrs } => attrs,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgFilterDef {
    pub id: String,
    pub x: Option<String>,
    pub y: Option<String>,
    pub width: Option<String>,
    pub height: Option<String>,
    pub filter_units: Option<String>,
    pub color_interpolation_filters: Option<String>,
    pub attrs: Vec<SvgAttr>,
    pub primitives: Vec<SvgFilterPrimitive>,
}

impl SvgFilterDef {
    #[must_use]
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            x: None,
            y: None,
            width: None,
            height: None,
            filter_units: None,
            color_interpolation_filters: None,
            attrs: Vec::new(),
            primitives: Vec::new(),
        }
    }

    #[must_use]
    pub fn with_region(
        mut self,
        x: impl Into<String>,
        y: impl Into<String>,
        width: impl Into<String>,
        height: impl Into<String>,
    ) -> Self {
        self.x = Some(x.into());
        self.y = Some(y.into());
        self.width = Some(width.into());
        self.height = Some(height.into());
        self
    }

    #[must_use]
    pub fn with_units(mut self, filter_units: impl Into<String>) -> Self {
        self.filter_units = Some(filter_units.into());
        self
    }

    #[must_use]
    pub fn with_color_interpolation(mut self, value: impl Into<String>) -> Self {
        self.color_interpolation_filters = Some(value.into());
        self
    }

    #[must_use]
    pub fn with_primitive(mut self, primitive: SvgFilterPrimitive) -> Self {
        self.primitives.push(primitive);
        self
    }

    #[must_use]
    pub fn with_attr(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.attrs.push(SvgAttr::new(name, value));
        self
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgSymbolDef {
    pub id: String,
    pub view_box: Option<SvgViewBox>,
    pub size: Option<SvgSize>,
    pub attrs: Vec<SvgAttr>,
    pub nodes: Vec<SvgDocumentNode>,
}

impl SvgSymbolDef {
    #[must_use]
    pub fn new(id: impl Into<String>, nodes: Vec<SvgDocumentNode>) -> Self {
        Self {
            id: id.into(),
            view_box: None,
            size: None,
            attrs: Vec::new(),
            nodes,
        }
    }

    #[must_use]
    pub fn with_view_box(mut self, view_box: SvgViewBox) -> Self {
        self.view_box = Some(view_box);
        self
    }

    #[must_use]
    pub fn with_size(mut self, size: SvgSize) -> Self {
        self.size = Some(size);
        self
    }

    #[must_use]
    pub fn with_attr(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.attrs.push(SvgAttr::new(name, value));
        self
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SvgNodeStyle {
    pub id: Option<String>,
    pub classes: Vec<String>,
    pub style: Option<String>,
    pub transform: Option<String>,
    pub attrs: Vec<SvgAttr>,
    pub animations: Vec<SvgAnimation>,
}

impl SvgNodeStyle {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn with_id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    #[must_use]
    pub fn with_class(mut self, class: impl Into<String>) -> Self {
        let class = class.into();
        if !class.trim().is_empty() {
            self.classes.push(class);
        }
        self
    }

    #[must_use]
    pub fn with_style(mut self, style: impl Into<String>) -> Self {
        self.style = Some(style.into());
        self
    }

    #[must_use]
    pub fn with_transform(mut self, transform: impl Into<String>) -> Self {
        self.transform = Some(transform.into());
        self
    }

    #[must_use]
    pub fn with_attr(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        let name = name.into();
        let value = value.into();
        if let Some(existing) = self.attrs.iter_mut().find(|attr| attr.name == name) {
            existing.value = value;
            return self;
        }
        self.attrs.push(SvgAttr::new(name, value));
        self
    }

    #[must_use]
    pub fn with_animation(mut self, animation: SvgAnimation) -> Self {
        self.animations.push(animation);
        self
    }

    #[must_use]
    pub fn class_attr(&self) -> Option<String> {
        if self.classes.is_empty() {
            None
        } else {
            Some(self.classes.join(" "))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::SvgNodeStyle;

    #[test]
    fn svg_node_style_with_attr_replaces_existing_values() {
        let style = SvgNodeStyle::new()
            .with_attr("font-size", "15")
            .with_attr("font-weight", "500")
            .with_attr("font-size", "13")
            .with_attr("font-weight", "700");

        assert_eq!(
            style
                .attrs
                .iter()
                .filter(|attr| attr.name == "font-size")
                .count(),
            1
        );
        assert_eq!(
            style
                .attrs
                .iter()
                .filter(|attr| attr.name == "font-weight")
                .count(),
            1
        );
        assert_eq!(
            style
                .attrs
                .iter()
                .find(|attr| attr.name == "font-size")
                .map(|attr| attr.value.as_str()),
            Some("13")
        );
        assert_eq!(
            style
                .attrs
                .iter()
                .find(|attr| attr.name == "font-weight")
                .map(|attr| attr.value.as_str()),
            Some("700")
        );
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgUseNode {
    pub href: String,
    pub x: Option<f32>,
    pub y: Option<f32>,
    pub width: Option<f32>,
    pub height: Option<f32>,
    pub style: SvgNodeStyle,
}

impl SvgUseNode {
    #[must_use]
    pub fn new(href: impl Into<String>) -> Self {
        Self {
            href: href.into(),
            x: None,
            y: None,
            width: None,
            height: None,
            style: SvgNodeStyle::default(),
        }
    }

    #[must_use]
    pub fn with_position(mut self, x: f32, y: f32) -> Self {
        self.x = Some(x);
        self.y = Some(y);
        self
    }

    #[must_use]
    pub fn with_size(mut self, width: f32, height: f32) -> Self {
        self.width = Some(width);
        self.height = Some(height);
        self
    }

    #[must_use]
    pub fn with_style(mut self, style: SvgNodeStyle) -> Self {
        self.style = style;
        self
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgLinkNode {
    pub href: String,
    pub target: Option<String>,
    pub rel: Option<String>,
    pub title: Option<String>,
    pub download: Option<String>,
    pub style: SvgNodeStyle,
    pub children: Vec<SvgDocumentNode>,
}

impl SvgLinkNode {
    #[must_use]
    pub fn new(href: impl Into<String>, children: Vec<SvgDocumentNode>) -> Self {
        Self {
            href: href.into(),
            target: None,
            rel: None,
            title: None,
            download: None,
            style: SvgNodeStyle::default(),
            children,
        }
    }

    #[must_use]
    pub fn with_target(mut self, target: impl Into<String>) -> Self {
        self.target = Some(target.into());
        self
    }

    #[must_use]
    pub fn with_rel(mut self, rel: impl Into<String>) -> Self {
        self.rel = Some(rel.into());
        self
    }

    #[must_use]
    pub fn with_title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    #[must_use]
    pub fn with_download(mut self, download: impl Into<String>) -> Self {
        self.download = Some(download.into());
        self
    }

    #[must_use]
    pub fn with_style(mut self, style: SvgNodeStyle) -> Self {
        self.style = style;
        self
    }

    #[must_use]
    pub fn with_child(mut self, child: SvgDocumentNode) -> Self {
        self.children.push(child);
        self
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SvgTextAnchor {
    Start,
    Middle,
    End,
}

impl SvgTextAnchor {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::Middle => "middle",
            Self::End => "end",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgTextSpan {
    pub text: String,
    pub dx: Option<f32>,
    pub dy: Option<f32>,
    pub style: SvgNodeStyle,
}

impl SvgTextSpan {
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            dx: None,
            dy: None,
            style: SvgNodeStyle::default(),
        }
    }

    #[must_use]
    pub fn with_offset(mut self, dx: Option<f32>, dy: Option<f32>) -> Self {
        self.dx = dx;
        self.dy = dy;
        self
    }

    #[must_use]
    pub fn with_style(mut self, style: SvgNodeStyle) -> Self {
        self.style = style;
        self
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgTextNode {
    pub x: f32,
    pub y: f32,
    pub text: String,
    pub anchor: Option<SvgTextAnchor>,
    pub spans: Vec<SvgTextSpan>,
    pub style: SvgNodeStyle,
}

impl SvgTextNode {
    #[must_use]
    pub fn new(x: f32, y: f32, text: impl Into<String>) -> Self {
        Self {
            x,
            y,
            text: text.into(),
            anchor: None,
            spans: Vec::new(),
            style: SvgNodeStyle::default(),
        }
    }

    #[must_use]
    pub fn with_anchor(mut self, anchor: SvgTextAnchor) -> Self {
        self.anchor = Some(anchor);
        self
    }

    #[must_use]
    pub fn with_span(mut self, span: SvgTextSpan) -> Self {
        self.spans.push(span);
        self
    }

    #[must_use]
    pub fn with_style(mut self, style: SvgNodeStyle) -> Self {
        self.style = style;
        self
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgGroupNode {
    pub style: SvgNodeStyle,
    pub children: Vec<SvgDocumentNode>,
}

impl SvgGroupNode {
    #[must_use]
    pub fn new(children: Vec<SvgDocumentNode>) -> Self {
        Self {
            style: SvgNodeStyle::default(),
            children,
        }
    }

    #[must_use]
    pub fn with_style(mut self, style: SvgNodeStyle) -> Self {
        self.style = style;
        self
    }

    #[must_use]
    pub fn with_child(mut self, child: SvgDocumentNode) -> Self {
        self.children.push(child);
        self
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum SvgDocumentNode {
    Path(SvgPathArtifact),
    Group(SvgGroupNode),
    Link(SvgLinkNode),
    Use(SvgUseNode),
    Text(SvgTextNode),
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgDocument {
    pub view_box: Option<SvgViewBox>,
    pub size: Option<SvgSize>,
    pub include_xmlns: bool,
    pub attrs: Vec<SvgAttr>,
    pub defs: SvgDefs,
    pub nodes: Vec<SvgDocumentNode>,
}

impl SvgDocument {
    #[must_use]
    pub fn new() -> Self {
        Self {
            view_box: None,
            size: None,
            include_xmlns: true,
            attrs: Vec::new(),
            defs: SvgDefs::default(),
            nodes: Vec::new(),
        }
    }

    #[must_use]
    pub fn with_view_box(mut self, view_box: SvgViewBox) -> Self {
        self.view_box = Some(view_box);
        self
    }

    #[must_use]
    pub fn with_size(mut self, size: SvgSize) -> Self {
        self.size = Some(size);
        self
    }

    #[must_use]
    pub fn with_attr(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.attrs.push(SvgAttr::new(name, value));
        self
    }

    #[must_use]
    pub fn with_node(mut self, node: SvgDocumentNode) -> Self {
        self.nodes.push(node);
        self
    }

    #[must_use]
    pub fn with_defs(mut self, defs: SvgDefs) -> Self {
        self.defs = defs;
        self
    }
}

impl Default for SvgDocument {
    fn default() -> Self {
        Self::new()
    }
}

#[must_use]
pub fn path_set_to_group(paths: &SvgPathSet, style: SvgNodeStyle) -> SvgDocumentNode {
    SvgDocumentNode::Group(SvgGroupNode {
        style,
        children: paths
            .as_slice()
            .iter()
            .cloned()
            .map(SvgDocumentNode::Path)
            .collect(),
    })
}

pub fn symbol_from_nodes(
    id: impl Into<String>,
    nodes: &[SvgDocumentNode],
    view_box: Option<SvgViewBox>,
    size: Option<SvgSize>,
) -> Result<SvgSymbolDef, SvgError> {
    let mut symbol = SvgSymbolDef::new(id, nodes.to_vec());
    if let Some(view_box) = view_box {
        symbol = symbol.with_view_box(view_box);
    }
    if let Some(size) = size {
        symbol = symbol.with_size(size);
    }
    Ok(symbol)
}
