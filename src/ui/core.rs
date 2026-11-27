use crate::SvgTheme;
use crate::{
    SvgAttr, SvgDefs, SvgDocument, SvgDocumentNode, SvgDocumentWriteCfg, SvgError, SvgGroupNode,
    SvgNodeStyle, SvgPoint, SvgSize, SvgTextNode, SvgViewBox, format_num, lower_document,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SvgRect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl SvgRect {
    #[must_use]
    pub const fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    #[must_use]
    pub fn inset(self, insets: SvgInsets) -> Self {
        Self {
            x: self.x + insets.left,
            y: self.y + insets.top,
            width: (self.width - insets.left - insets.right).max(0.0),
            height: (self.height - insets.top - insets.bottom).max(0.0),
        }
    }

    #[must_use]
    pub fn center(self) -> SvgPoint {
        SvgPoint::new(self.x + self.width * 0.5, self.y + self.height * 0.5)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SvgInsets {
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    pub left: f32,
}

impl SvgInsets {
    #[must_use]
    pub const fn all(value: f32) -> Self {
        Self {
            top: value,
            right: value,
            bottom: value,
            left: value,
        }
    }

    #[must_use]
    pub const fn symmetric(horizontal: f32, vertical: f32) -> Self {
        Self {
            top: vertical,
            right: horizontal,
            bottom: vertical,
            left: horizontal,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SvgLayoutDirection {
    Row,
    Column,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SvgAlign {
    Start,
    Center,
    End,
    Stretch,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SvgJustify {
    Start,
    Center,
    End,
    SpaceBetween,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgStackLayout {
    pub frame: SvgRect,
    pub padding: SvgInsets,
    pub direction: SvgLayoutDirection,
    pub gap: f32,
    pub align: SvgAlign,
    pub justify: SvgJustify,
}

impl SvgStackLayout {
    #[must_use]
    pub fn column(frame: SvgRect) -> Self {
        Self {
            frame,
            padding: SvgInsets::all(0.0),
            direction: SvgLayoutDirection::Column,
            gap: 12.0,
            align: SvgAlign::Start,
            justify: SvgJustify::Start,
        }
    }

    #[must_use]
    pub fn row(frame: SvgRect) -> Self {
        Self {
            frame,
            padding: SvgInsets::all(0.0),
            direction: SvgLayoutDirection::Row,
            gap: 12.0,
            align: SvgAlign::Center,
            justify: SvgJustify::Start,
        }
    }

    #[must_use]
    pub fn with_padding(mut self, padding: SvgInsets) -> Self {
        self.padding = padding;
        self
    }

    #[must_use]
    pub fn with_gap(mut self, gap: f32) -> Self {
        self.gap = gap.max(0.0);
        self
    }

    #[must_use]
    pub fn with_align(mut self, align: SvgAlign) -> Self {
        self.align = align;
        self
    }

    #[must_use]
    pub fn with_justify(mut self, justify: SvgJustify) -> Self {
        self.justify = justify;
        self
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgTextMetrics {
    pub font_size: f32,
    pub line_height: f32,
    pub font_family: String,
    pub font_weight: u16,
    pub letter_spacing: f32,
    pub fill: String,
}

impl SvgTextMetrics {
    #[must_use]
    pub fn body(theme: &SvgTheme) -> Self {
        Self {
            font_size: 15.0,
            line_height: 22.0,
            font_family: theme.font_family.clone(),
            font_weight: 500,
            letter_spacing: 0.0,
            fill: theme.tokens.text.clone(),
        }
    }

    #[must_use]
    pub fn heading(theme: &SvgTheme) -> Self {
        Self {
            font_size: 28.0,
            line_height: 34.0,
            font_family: theme.font_family.clone(),
            font_weight: 700,
            letter_spacing: -0.3,
            fill: theme.tokens.text.clone(),
        }
    }

    #[must_use]
    pub fn caption(theme: &SvgTheme) -> Self {
        Self {
            font_size: 12.0,
            line_height: 16.0,
            font_family: theme.font_family.clone(),
            font_weight: 600,
            letter_spacing: 0.2,
            fill: theme.tokens.text_muted.clone(),
        }
    }

    #[must_use]
    pub fn to_style(&self) -> SvgNodeStyle {
        SvgNodeStyle::new()
            .with_attr("font-family", self.font_family.clone())
            .with_attr("font-size", format_num(self.font_size, 2))
            .with_attr("font-weight", self.font_weight.to_string())
            .with_attr("letter-spacing", format_num(self.letter_spacing, 2))
            .with_attr("fill", self.fill.clone())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgComponentChild {
    pub size: SvgSize,
    pub node: SvgDocumentNode,
}

impl SvgComponentChild {
    pub fn new(width: f32, height: f32, node: SvgDocumentNode) -> Result<Self, SvgError> {
        Ok(Self {
            size: SvgSize::new(width, height)?,
            node,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgComponentScene {
    pub size: SvgSize,
    pub view_box: SvgViewBox,
    pub defs: SvgDefs,
    pub nodes: Vec<SvgDocumentNode>,
    pub attrs: Vec<SvgAttr>,
}

impl SvgComponentScene {
    pub fn new(width: f32, height: f32) -> Result<Self, SvgError> {
        Ok(Self {
            size: SvgSize::new(width, height)?,
            view_box: SvgViewBox::new(0.0, 0.0, width, height)?,
            defs: SvgDefs::default(),
            nodes: Vec::new(),
            attrs: Vec::new(),
        })
    }

    #[must_use]
    pub fn with_defs(mut self, defs: SvgDefs) -> Self {
        self.defs = defs;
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

    pub fn to_document(self) -> SvgDocument {
        let mut doc = SvgDocument::new()
            .with_view_box(self.view_box)
            .with_size(self.size)
            .with_defs(self.defs);
        for attr in self.attrs {
            doc = doc.with_attr(attr.name, attr.value);
        }
        for node in self.nodes {
            doc = doc.with_node(node);
        }
        doc
    }

    pub fn to_svg_string(self) -> Result<String, SvgError> {
        Ok(lower_document(&self.to_document(), SvgDocumentWriteCfg::default())?.markup)
    }
}

#[must_use]
pub fn estimate_text_width(text: &str, metrics: &SvgTextMetrics) -> f32 {
    let mut width = 0.0;
    for ch in text.chars() {
        width += match ch {
            'i' | 'l' | '!' | ':' | ';' | '.' | ',' => metrics.font_size * 0.28,
            'm' | 'w' | 'M' | 'W' | '@' => metrics.font_size * 0.95,
            ' ' => metrics.font_size * 0.34,
            _ => metrics.font_size * 0.62,
        };
    }
    width + metrics.letter_spacing * (text.chars().count().saturating_sub(1) as f32)
}

#[must_use]
pub fn wrap_text_lines(text: &str, max_width: f32, metrics: &SvgTextMetrics) -> Vec<String> {
    let normalized = text.split_whitespace().collect::<Vec<_>>();
    if normalized.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::new();
    let mut current = String::new();
    for word in normalized {
        let candidate = if current.is_empty() {
            word.to_string()
        } else {
            format!("{current} {word}")
        };
        if current.is_empty() || estimate_text_width(&candidate, metrics) <= max_width {
            current = candidate;
        } else {
            out.push(current);
            current = word.to_string();
        }
    }
    if !current.is_empty() {
        out.push(current);
    }
    out
}

pub fn text_block(
    x: f32,
    y: f32,
    max_width: f32,
    text: &str,
    metrics: &SvgTextMetrics,
    class: Option<&str>,
) -> SvgDocumentNode {
    let lines = wrap_text_lines(text, max_width, metrics);
    let mut group = SvgGroupNode::new(Vec::new());
    if let Some(class) = class {
        group = group.with_style(SvgNodeStyle::new().with_class(class));
    }
    for (index, line) in lines.iter().enumerate() {
        let text_node = SvgTextNode::new(x, y + index as f32 * metrics.line_height, line.clone())
            .with_style(metrics.to_style());
        group.children.push(SvgDocumentNode::Text(text_node));
    }
    SvgDocumentNode::Group(group)
}

pub fn compose_stack(layout: &SvgStackLayout, children: Vec<SvgComponentChild>) -> SvgDocumentNode {
    let frame = layout.frame.inset(layout.padding);
    let count = children.len();
    let content_main = children
        .iter()
        .map(|child| match layout.direction {
            SvgLayoutDirection::Row => child.size.width,
            SvgLayoutDirection::Column => child.size.height,
        })
        .sum::<f32>();
    let gaps = if count > 1 {
        layout.gap * (count as f32 - 1.0)
    } else {
        0.0
    };
    let available_main = match layout.direction {
        SvgLayoutDirection::Row => frame.width,
        SvgLayoutDirection::Column => frame.height,
    };
    let mut cursor = match layout.justify {
        SvgJustify::Start => 0.0,
        SvgJustify::Center => (available_main - content_main - gaps).max(0.0) * 0.5,
        SvgJustify::End => (available_main - content_main - gaps).max(0.0),
        SvgJustify::SpaceBetween => 0.0,
    };
    let dynamic_gap = if layout.justify == SvgJustify::SpaceBetween && count > 1 {
        ((available_main - content_main).max(0.0)) / (count as f32 - 1.0)
    } else {
        layout.gap
    };

    let mut group = SvgGroupNode::new(Vec::new());
    for child in children {
        let (x, y) = match layout.direction {
            SvgLayoutDirection::Row => {
                let y = align_offset(frame.height, child.size.height, layout.align) + frame.y;
                let x = frame.x + cursor;
                cursor += child.size.width + dynamic_gap;
                (x, y)
            }
            SvgLayoutDirection::Column => {
                let x = align_offset(frame.width, child.size.width, layout.align) + frame.x;
                let y = frame.y + cursor;
                cursor += child.size.height + dynamic_gap;
                (x, y)
            }
        };
        group.children.push(translated_node(child.node, x, y));
    }
    SvgDocumentNode::Group(group)
}

pub(super) fn align_offset(container: f32, child: f32, align: SvgAlign) -> f32 {
    match align {
        SvgAlign::Start | SvgAlign::Stretch => 0.0,
        SvgAlign::Center => (container - child).max(0.0) * 0.5,
        SvgAlign::End => (container - child).max(0.0),
    }
}

pub(super) fn translated_node(node: SvgDocumentNode, x: f32, y: f32) -> SvgDocumentNode {
    SvgDocumentNode::Group(SvgGroupNode::new(vec![node]).with_style(
        SvgNodeStyle::new().with_transform(format!(
            "translate({} {})",
            format_num(x, 3),
            format_num(y, 3)
        )),
    ))
}
