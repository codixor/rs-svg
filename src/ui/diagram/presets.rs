use crate::SvgTheme;

use super::model::{
    SvgDiagramCluster, SvgDiagramEdge, SvgDiagramEdgeKind, SvgDiagramEdgeLabel, SvgDiagramLayout,
    SvgDiagramLayoutDirection, SvgDiagramNodeKind, SvgDiagramPreset, SvgDiagramStyleSheet,
    SvgDiagramTemplate, edge, node,
};

impl Default for SvgDiagramPreset {
    fn default() -> Self {
        Self::sequence(SvgTheme::flatish(), 520.0, 190.0)
    }
}

impl SvgDiagramPreset {
    #[must_use]
    pub fn sequence(theme: SvgTheme, width: f32, height: f32) -> Self {
        Self {
            nodes: vec![
                node(
                    "Fetch",
                    36.0,
                    70.0,
                    108.0,
                    48.0,
                    SvgDiagramNodeKind::StartEnd,
                ),
                node(
                    "Transform",
                    196.0,
                    70.0,
                    120.0,
                    48.0,
                    SvgDiagramNodeKind::Process,
                ),
                node(
                    "Publish",
                    372.0,
                    70.0,
                    112.0,
                    48.0,
                    SvgDiagramNodeKind::StartEnd,
                ),
            ],
            edges: vec![
                edge(0, 1, None, SvgDiagramEdgeKind::Straight),
                edge(1, 2, None, SvgDiagramEdgeKind::Straight),
            ],
            clusters: Vec::new(),
            style_sheet: SvgDiagramStyleSheet::default(),
            layout: SvgDiagramLayout::default(),
            theme,
            width,
            height,
        }
    }

    #[must_use]
    pub fn decision(theme: SvgTheme, width: f32, height: f32) -> Self {
        Self {
            nodes: vec![
                node(
                    "Input",
                    58.0,
                    78.0,
                    110.0,
                    46.0,
                    SvgDiagramNodeKind::StartEnd,
                ),
                node(
                    "Valid?",
                    224.0,
                    66.0,
                    104.0,
                    70.0,
                    SvgDiagramNodeKind::Decision,
                ),
                node(
                    "Approve",
                    392.0,
                    28.0,
                    116.0,
                    46.0,
                    SvgDiagramNodeKind::Process,
                ),
                node(
                    "Retry",
                    392.0,
                    122.0,
                    116.0,
                    46.0,
                    SvgDiagramNodeKind::Process,
                ),
            ],
            edges: vec![
                edge(0, 1, None, SvgDiagramEdgeKind::Straight),
                edge(1, 2, Some("Yes".into()), SvgDiagramEdgeKind::Straight),
                edge(1, 3, Some("No".into()), SvgDiagramEdgeKind::Straight),
            ],
            clusters: Vec::new(),
            style_sheet: SvgDiagramStyleSheet::default(),
            layout: SvgDiagramLayout::default(),
            theme,
            width,
            height,
        }
    }

    #[must_use]
    pub fn loopback(theme: SvgTheme, width: f32, height: f32) -> Self {
        Self {
            nodes: vec![
                node(
                    "Draft",
                    54.0,
                    82.0,
                    110.0,
                    46.0,
                    SvgDiagramNodeKind::StartEnd,
                ),
                node(
                    "Review",
                    224.0,
                    82.0,
                    116.0,
                    46.0,
                    SvgDiagramNodeKind::Process,
                ),
                node(
                    "Ship",
                    404.0,
                    82.0,
                    106.0,
                    46.0,
                    SvgDiagramNodeKind::StartEnd,
                ),
            ],
            edges: vec![
                edge(0, 1, None, SvgDiagramEdgeKind::Straight),
                edge(1, 2, Some("Pass".into()), SvgDiagramEdgeKind::Straight),
                edge(2, 1, Some("Revise".into()), SvgDiagramEdgeKind::Curved),
            ],
            clusters: Vec::new(),
            style_sheet: SvgDiagramStyleSheet::default(),
            layout: SvgDiagramLayout::default(),
            theme,
            width,
            height,
        }
    }

    #[must_use]
    pub fn fork_join(theme: SvgTheme, width: f32, height: f32) -> Self {
        Self {
            nodes: vec![
                node(
                    "Queue",
                    36.0,
                    92.0,
                    110.0,
                    46.0,
                    SvgDiagramNodeKind::StartEnd,
                ),
                node(
                    "Split",
                    188.0,
                    92.0,
                    112.0,
                    46.0,
                    SvgDiagramNodeKind::Decision,
                ),
                node(
                    "Worker A",
                    356.0,
                    28.0,
                    122.0,
                    46.0,
                    SvgDiagramNodeKind::Process,
                ),
                node(
                    "Worker B",
                    356.0,
                    154.0,
                    122.0,
                    46.0,
                    SvgDiagramNodeKind::Process,
                ),
                node(
                    "Join",
                    536.0,
                    92.0,
                    100.0,
                    46.0,
                    SvgDiagramNodeKind::StartEnd,
                ),
            ],
            edges: vec![
                edge(0, 1, None, SvgDiagramEdgeKind::Straight),
                edge(1, 2, None, SvgDiagramEdgeKind::Straight),
                edge(1, 3, None, SvgDiagramEdgeKind::Straight),
                edge(2, 4, None, SvgDiagramEdgeKind::Straight),
                edge(3, 4, None, SvgDiagramEdgeKind::Straight),
            ],
            clusters: Vec::new(),
            style_sheet: SvgDiagramStyleSheet::default(),
            layout: SvgDiagramLayout::default(),
            theme,
            width,
            height,
        }
    }

    #[must_use]
    pub fn clustered_processing(theme: SvgTheme, width: f32, height: f32) -> Self {
        Self {
            nodes: vec![
                node(
                    "Fetch",
                    36.0,
                    80.0,
                    110.0,
                    46.0,
                    SvgDiagramNodeKind::StartEnd,
                ),
                node(
                    "Validate",
                    196.0,
                    80.0,
                    118.0,
                    46.0,
                    SvgDiagramNodeKind::Decision,
                ),
                node(
                    "Normalize",
                    360.0,
                    42.0,
                    134.0,
                    52.0,
                    SvgDiagramNodeKind::Subroutine,
                ),
                node(
                    "Persist",
                    360.0,
                    126.0,
                    126.0,
                    60.0,
                    SvgDiagramNodeKind::Database,
                ),
                node(
                    "Serve",
                    548.0,
                    80.0,
                    112.0,
                    46.0,
                    SvgDiagramNodeKind::StartEnd,
                ),
            ],
            edges: vec![
                SvgDiagramEdge::with_label(
                    edge(0, 1, None, SvgDiagramEdgeKind::Curved),
                    SvgDiagramEdgeLabel::new("ingest"),
                ),
                SvgDiagramEdge::with_label(
                    edge(1, 2, None, SvgDiagramEdgeKind::Curved),
                    SvgDiagramEdgeLabel::new("clean").with_offset(0.0, -2.0),
                ),
                SvgDiagramEdge::with_label(
                    edge(1, 3, None, SvgDiagramEdgeKind::Curved),
                    SvgDiagramEdgeLabel::new("store").with_offset(0.0, 12.0),
                ),
                SvgDiagramEdge::with_label(
                    edge(2, 4, None, SvgDiagramEdgeKind::Curved),
                    SvgDiagramEdgeLabel::new("ready")
                        .with_position(0.62)
                        .with_offset(0.0, -2.0),
                ),
                SvgDiagramEdge::with_label(
                    edge(3, 4, None, SvgDiagramEdgeKind::Curved),
                    SvgDiagramEdgeLabel::new("indexed")
                        .with_position(0.62)
                        .with_offset(0.0, 12.0),
                ),
            ],
            clusters: vec![
                SvgDiagramCluster::new("Processing", vec![1, 2, 3]).with_padding(24.0, 18.0),
            ],
            style_sheet: SvgDiagramStyleSheet::default(),
            layout: SvgDiagramLayout::default(),
            theme,
            width,
            height,
        }
    }

    #[must_use]
    pub fn subgraph_pipeline(theme: SvgTheme, width: f32, height: f32) -> Self {
        Self {
            nodes: vec![
                node(
                    "Collect",
                    30.0,
                    92.0,
                    112.0,
                    46.0,
                    SvgDiagramNodeKind::StartEnd,
                ),
                node(
                    "Parse",
                    188.0,
                    50.0,
                    110.0,
                    50.0,
                    SvgDiagramNodeKind::Process,
                ),
                node(
                    "Queue",
                    188.0,
                    132.0,
                    110.0,
                    50.0,
                    SvgDiagramNodeKind::Hexagon,
                ),
                node(
                    "Transform",
                    364.0,
                    50.0,
                    128.0,
                    52.0,
                    SvgDiagramNodeKind::Subroutine,
                ),
                node(
                    "Publish",
                    364.0,
                    132.0,
                    120.0,
                    52.0,
                    SvgDiagramNodeKind::Parallelogram,
                ),
                node(
                    "Serve",
                    548.0,
                    92.0,
                    112.0,
                    46.0,
                    SvgDiagramNodeKind::DoubleCircle,
                ),
            ],
            edges: vec![
                edge(0, 1, Some("raw".into()), SvgDiagramEdgeKind::Curved),
                edge(0, 2, Some("batch".into()), SvgDiagramEdgeKind::Curved),
                edge(1, 3, Some("typed".into()), SvgDiagramEdgeKind::Curved),
                edge(2, 4, Some("ready".into()), SvgDiagramEdgeKind::Curved),
                edge(3, 5, Some("live".into()), SvgDiagramEdgeKind::Curved),
                edge(4, 5, Some("assets".into()), SvgDiagramEdgeKind::Curved),
            ],
            clusters: vec![
                SvgDiagramCluster::new("Ingest", vec![1, 2]).with_padding(22.0, 18.0),
                SvgDiagramCluster::new("Deliver", vec![3, 4]).with_padding(22.0, 18.0),
            ],
            style_sheet: SvgDiagramStyleSheet::default(),
            layout: SvgDiagramLayout::default(),
            theme,
            width,
            height,
        }
    }

    #[must_use]
    pub fn with_layout(mut self, layout: SvgDiagramLayout) -> Self {
        self.layout = layout;
        self
    }

    #[must_use]
    pub fn with_layout_direction(mut self, direction: SvgDiagramLayoutDirection) -> Self {
        self.layout.direction = direction;
        self
    }

    #[must_use]
    pub fn with_clusters(mut self, clusters: Vec<SvgDiagramCluster>) -> Self {
        self.clusters = clusters;
        self
    }

    #[must_use]
    pub fn with_style_sheet(mut self, style_sheet: SvgDiagramStyleSheet) -> Self {
        self.style_sheet = style_sheet;
        self
    }

    #[must_use]
    pub fn from_template(
        template: SvgDiagramTemplate,
        theme: SvgTheme,
        width: f32,
        height: f32,
    ) -> Self {
        match template {
            SvgDiagramTemplate::Sequence => Self::sequence(theme, width, height),
            SvgDiagramTemplate::Decision => Self::decision(theme, width, height),
            SvgDiagramTemplate::Loop => Self::loopback(theme, width, height),
            SvgDiagramTemplate::ForkJoin => Self::fork_join(theme, width, height),
            SvgDiagramTemplate::ClusteredProcessing => {
                Self::clustered_processing(theme, width, height)
            }
            SvgDiagramTemplate::SubgraphPipeline => Self::subgraph_pipeline(theme, width, height),
        }
    }
}

impl SvgDiagramEdge {
    #[must_use]
    pub fn with_label(mut self, label: SvgDiagramEdgeLabel) -> Self {
        self.label = Some(label);
        self
    }

    #[must_use]
    pub fn with_class(mut self, class_name: impl Into<String>) -> Self {
        self.class_name = Some(class_name.into());
        self
    }
}

impl super::model::SvgDiagramNode {
    #[must_use]
    pub fn with_class(mut self, class_name: impl Into<String>) -> Self {
        self.class_name = Some(class_name.into());
        self
    }
}
