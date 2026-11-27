use crate::{SvgPoint, SvgTheme};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SvgDiagramNodeKind {
    StartEnd,
    Process,
    Decision,
    Hexagon,
    Subroutine,
    Database,
    Circle,
    DoubleCircle,
    Parallelogram,
    Trapezoid,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgDiagramNode {
    pub label: String,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub kind: SvgDiagramNodeKind,
    pub class_name: Option<String>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SvgDiagramEdgeKind {
    Straight,
    Elbow,
    Curved,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgDiagramEdge {
    pub from: usize,
    pub to: usize,
    pub label: Option<SvgDiagramEdgeLabel>,
    pub kind: SvgDiagramEdgeKind,
    pub class_name: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgDiagramEdgeLabel {
    pub text: String,
    pub position: f32,
    pub dx: f32,
    pub dy: f32,
}

impl SvgDiagramEdgeLabel {
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            position: 0.5,
            dx: 0.0,
            dy: 0.0,
        }
    }

    #[must_use]
    pub fn with_position(mut self, position: f32) -> Self {
        self.position = position.clamp(0.0, 1.0);
        self
    }

    #[must_use]
    pub fn with_offset(mut self, dx: f32, dy: f32) -> Self {
        self.dx = dx;
        self.dy = dy;
        self
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgDiagramCluster {
    pub label: String,
    pub nodes: Vec<usize>,
    pub padding_x: f32,
    pub padding_y: f32,
    pub radius: f32,
    pub class_name: Option<String>,
}

impl SvgDiagramCluster {
    #[must_use]
    pub fn new(label: impl Into<String>, nodes: Vec<usize>) -> Self {
        Self {
            label: label.into(),
            nodes,
            padding_x: 18.0,
            padding_y: 16.0,
            radius: 18.0,
            class_name: None,
        }
    }

    #[must_use]
    pub fn with_padding(mut self, padding_x: f32, padding_y: f32) -> Self {
        self.padding_x = padding_x.max(0.0);
        self.padding_y = padding_y.max(0.0);
        self
    }

    #[must_use]
    pub fn with_radius(mut self, radius: f32) -> Self {
        self.radius = radius.max(0.0);
        self
    }

    #[must_use]
    pub fn with_class(mut self, class_name: impl Into<String>) -> Self {
        self.class_name = Some(class_name.into());
        self
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SvgDiagramStyleSheet {
    pub node_classes: Vec<SvgDiagramNodeClass>,
    pub edge_classes: Vec<SvgDiagramEdgeClass>,
    pub cluster_classes: Vec<SvgDiagramClusterClass>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgDiagramNodeClass {
    pub name: String,
    pub style: SvgDiagramNodeStyle,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SvgDiagramNodeStyle {
    pub fill: Option<String>,
    pub fill_opacity: Option<f32>,
    pub stroke: Option<String>,
    pub stroke_width: Option<f32>,
    pub stroke_dasharray: Option<String>,
    pub text_fill: Option<String>,
    pub text_weight: Option<u16>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgDiagramEdgeClass {
    pub name: String,
    pub style: SvgDiagramEdgeStyle,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SvgDiagramEdgeStyle {
    pub stroke: Option<String>,
    pub stroke_width: Option<f32>,
    pub stroke_dasharray: Option<String>,
    pub label_fill: Option<String>,
    pub label_weight: Option<u16>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgDiagramClusterClass {
    pub name: String,
    pub style: SvgDiagramClusterStyle,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SvgDiagramClusterStyle {
    pub fill: Option<String>,
    pub fill_opacity: Option<f32>,
    pub stroke: Option<String>,
    pub stroke_width: Option<f32>,
    pub stroke_dasharray: Option<String>,
    pub label_fill: Option<String>,
    pub label_weight: Option<u16>,
}

impl SvgDiagramNodeClass {
    #[must_use]
    pub fn new(name: impl Into<String>, style: SvgDiagramNodeStyle) -> Self {
        Self {
            name: name.into(),
            style,
        }
    }
}

impl SvgDiagramEdgeClass {
    #[must_use]
    pub fn new(name: impl Into<String>, style: SvgDiagramEdgeStyle) -> Self {
        Self {
            name: name.into(),
            style,
        }
    }
}

impl SvgDiagramClusterClass {
    #[must_use]
    pub fn new(name: impl Into<String>, style: SvgDiagramClusterStyle) -> Self {
        Self {
            name: name.into(),
            style,
        }
    }
}

impl SvgDiagramStyleSheet {
    #[must_use]
    pub fn with_node_class(mut self, class: SvgDiagramNodeClass) -> Self {
        self.node_classes.push(class);
        self
    }

    #[must_use]
    pub fn with_edge_class(mut self, class: SvgDiagramEdgeClass) -> Self {
        self.edge_classes.push(class);
        self
    }

    #[must_use]
    pub fn with_cluster_class(mut self, class: SvgDiagramClusterClass) -> Self {
        self.cluster_classes.push(class);
        self
    }
}

impl SvgDiagramNodeStyle {
    #[must_use]
    pub fn with_fill(mut self, fill: impl Into<String>) -> Self {
        self.fill = Some(fill.into());
        self
    }

    #[must_use]
    pub fn with_fill_opacity(mut self, fill_opacity: f32) -> Self {
        self.fill_opacity = Some(fill_opacity.clamp(0.0, 1.0));
        self
    }

    #[must_use]
    pub fn with_stroke(mut self, stroke: impl Into<String>) -> Self {
        self.stroke = Some(stroke.into());
        self
    }

    #[must_use]
    pub fn with_stroke_width(mut self, stroke_width: f32) -> Self {
        self.stroke_width = Some(stroke_width.max(0.0));
        self
    }

    #[must_use]
    pub fn with_stroke_dasharray(mut self, stroke_dasharray: impl Into<String>) -> Self {
        self.stroke_dasharray = Some(stroke_dasharray.into());
        self
    }

    #[must_use]
    pub fn with_text_fill(mut self, text_fill: impl Into<String>) -> Self {
        self.text_fill = Some(text_fill.into());
        self
    }

    #[must_use]
    pub fn with_text_weight(mut self, text_weight: u16) -> Self {
        self.text_weight = Some(text_weight);
        self
    }
}

impl SvgDiagramEdgeStyle {
    #[must_use]
    pub fn with_stroke(mut self, stroke: impl Into<String>) -> Self {
        self.stroke = Some(stroke.into());
        self
    }

    #[must_use]
    pub fn with_stroke_width(mut self, stroke_width: f32) -> Self {
        self.stroke_width = Some(stroke_width.max(0.0));
        self
    }

    #[must_use]
    pub fn with_stroke_dasharray(mut self, stroke_dasharray: impl Into<String>) -> Self {
        self.stroke_dasharray = Some(stroke_dasharray.into());
        self
    }

    #[must_use]
    pub fn with_label_fill(mut self, label_fill: impl Into<String>) -> Self {
        self.label_fill = Some(label_fill.into());
        self
    }

    #[must_use]
    pub fn with_label_weight(mut self, label_weight: u16) -> Self {
        self.label_weight = Some(label_weight);
        self
    }
}

impl SvgDiagramClusterStyle {
    #[must_use]
    pub fn with_fill(mut self, fill: impl Into<String>) -> Self {
        self.fill = Some(fill.into());
        self
    }

    #[must_use]
    pub fn with_fill_opacity(mut self, fill_opacity: f32) -> Self {
        self.fill_opacity = Some(fill_opacity.clamp(0.0, 1.0));
        self
    }

    #[must_use]
    pub fn with_stroke(mut self, stroke: impl Into<String>) -> Self {
        self.stroke = Some(stroke.into());
        self
    }

    #[must_use]
    pub fn with_stroke_width(mut self, stroke_width: f32) -> Self {
        self.stroke_width = Some(stroke_width.max(0.0));
        self
    }

    #[must_use]
    pub fn with_stroke_dasharray(mut self, stroke_dasharray: impl Into<String>) -> Self {
        self.stroke_dasharray = Some(stroke_dasharray.into());
        self
    }

    #[must_use]
    pub fn with_label_fill(mut self, label_fill: impl Into<String>) -> Self {
        self.label_fill = Some(label_fill.into());
        self
    }

    #[must_use]
    pub fn with_label_weight(mut self, label_weight: u16) -> Self {
        self.label_weight = Some(label_weight);
        self
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SvgDiagramTemplate {
    Sequence,
    Decision,
    Loop,
    ForkJoin,
    ClusteredProcessing,
    SubgraphPipeline,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SvgDiagramLayoutDirection {
    #[default]
    LeftToRight,
    TopToBottom,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SvgDiagramLayout {
    pub auto: bool,
    pub direction: SvgDiagramLayoutDirection,
    pub rank_gap: f32,
    pub node_gap: f32,
    pub padding_x: f32,
    pub padding_y: f32,
}

impl Default for SvgDiagramLayout {
    fn default() -> Self {
        Self {
            auto: true,
            direction: SvgDiagramLayoutDirection::LeftToRight,
            rank_gap: 56.0,
            node_gap: 28.0,
            padding_x: 36.0,
            padding_y: 28.0,
        }
    }
}

impl SvgDiagramLayout {
    #[must_use]
    pub fn manual() -> Self {
        Self {
            auto: false,
            ..Self::default()
        }
    }

    #[must_use]
    pub fn with_direction(mut self, direction: SvgDiagramLayoutDirection) -> Self {
        self.direction = direction;
        self
    }

    #[must_use]
    pub fn with_rank_gap(mut self, rank_gap: f32) -> Self {
        self.rank_gap = rank_gap;
        self
    }

    #[must_use]
    pub fn with_node_gap(mut self, node_gap: f32) -> Self {
        self.node_gap = node_gap;
        self
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgDiagramPreset {
    pub nodes: Vec<SvgDiagramNode>,
    pub edges: Vec<SvgDiagramEdge>,
    pub clusters: Vec<SvgDiagramCluster>,
    pub style_sheet: SvgDiagramStyleSheet,
    pub layout: SvgDiagramLayout,
    pub theme: SvgTheme,
    pub width: f32,
    pub height: f32,
}

pub(super) fn node(
    label: &str,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    kind: SvgDiagramNodeKind,
) -> SvgDiagramNode {
    SvgDiagramNode {
        label: label.into(),
        x,
        y,
        width,
        height,
        kind,
        class_name: None,
    }
}

pub(super) fn edge(
    from: usize,
    to: usize,
    label: Option<String>,
    kind: SvgDiagramEdgeKind,
) -> SvgDiagramEdge {
    SvgDiagramEdge {
        from,
        to,
        label: label.map(SvgDiagramEdgeLabel::new),
        kind,
        class_name: None,
    }
}

pub(super) fn node_center(node: &SvgDiagramNode) -> SvgPoint {
    SvgPoint::new(node.x + node.width * 0.5, node.y + node.height * 0.5)
}
