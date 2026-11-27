use std::{fs, path::PathBuf};

use rs_svg::{
    SvgDiagramClusterClass, SvgDiagramClusterStyle, SvgDiagramEdgeClass, SvgDiagramEdgeStyle,
    SvgDiagramLayout, SvgDiagramLayoutDirection, SvgDiagramNode, SvgDiagramNodeClass,
    SvgDiagramNodeKind, SvgDiagramNodeStyle, SvgDiagramPreset, SvgDiagramStyleSheet,
    SvgDocumentWriteCfg, SvgTheme, lower_document,
};

fn approx_eq(left: f32, right: f32) -> bool {
    (left - right).abs() <= 0.01
}

fn golden_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("golden")
        .join(name)
}

fn assert_golden(name: &str, actual: &str) {
    let path = golden_path(name);
    if std::env::var_os("UPDATE_GOLDENS").is_some() {
        fs::create_dir_all(path.parent().expect("golden parent should exist"))
            .expect("golden directory should build");
        fs::write(&path, actual).expect("golden should write");
    }
    let expected = fs::read_to_string(&path).expect("golden should exist");
    assert_eq!(actual, expected, "golden mismatch for {name}");
}

fn render_markup(preset: &SvgDiagramPreset) -> String {
    lower_document(
        &preset.to_document().expect("diagram should render"),
        SvgDocumentWriteCfg::default(),
    )
    .expect("diagram should lower")
    .markup
}

#[test]
fn sequence_auto_layout_orders_nodes_left_to_right() {
    let preset = SvgDiagramPreset::default();
    let nodes = preset
        .layouted_nodes()
        .expect("diagram layout should build");

    assert_eq!(nodes.len(), 3);
    assert!(nodes[0].x < nodes[1].x);
    assert!(nodes[1].x < nodes[2].x);
    assert!(approx_eq(nodes[0].y, nodes[1].y));
    assert!(approx_eq(nodes[1].y, nodes[2].y));
}

#[test]
fn top_to_bottom_layout_stacks_nodes_vertically() {
    let preset = SvgDiagramPreset::sequence(SvgTheme::flatish(), 520.0, 260.0)
        .with_layout_direction(SvgDiagramLayoutDirection::TopToBottom);
    let nodes = preset
        .layouted_nodes()
        .expect("diagram layout should build");

    assert_eq!(nodes.len(), 3);
    assert!(nodes[0].y < nodes[1].y);
    assert!(nodes[1].y < nodes[2].y);
}

#[test]
fn fork_join_auto_layout_keeps_parallel_workers_in_the_same_rank() {
    let preset = SvgDiagramPreset::fork_join(SvgTheme::flatish(), 720.0, 260.0);
    let nodes = preset
        .layouted_nodes()
        .expect("diagram layout should build");

    assert_eq!(nodes.len(), 5);
    assert!(approx_eq(nodes[2].x, nodes[3].x));
    assert!(nodes[1].x < nodes[2].x);
    assert!(nodes[2].x < nodes[4].x);
    assert!(nodes[2].y < nodes[3].y);
}

#[test]
fn auto_layout_diagram_document_includes_labels_and_surface_metadata() {
    let preset = SvgDiagramPreset::loopback(SvgTheme::flatish(), 640.0, 220.0);
    let document = preset.to_document().expect("diagram should render");
    let lowered =
        lower_document(&document, SvgDocumentWriteCfg::default()).expect("diagram should lower");

    assert!(lowered.markup.starts_with("<svg "));
    assert!(lowered.markup.contains("data-svg-surface=\"diagram\""));
    assert!(lowered.markup.contains("Draft"));
    assert!(lowered.markup.contains("Revise"));
}

#[test]
fn extended_shape_catalog_golden_matches() {
    let preset = SvgDiagramPreset {
        nodes: vec![
            SvgDiagramNode {
                label: "Router".into(),
                x: 28.0,
                y: 26.0,
                width: 124.0,
                height: 54.0,
                kind: SvgDiagramNodeKind::Process,
                class_name: None,
            },
            SvgDiagramNode {
                label: "Gateway".into(),
                x: 180.0,
                y: 26.0,
                width: 132.0,
                height: 54.0,
                kind: SvgDiagramNodeKind::Hexagon,
                class_name: None,
            },
            SvgDiagramNode {
                label: "Worker".into(),
                x: 340.0,
                y: 26.0,
                width: 142.0,
                height: 54.0,
                kind: SvgDiagramNodeKind::Subroutine,
                class_name: None,
            },
            SvgDiagramNode {
                label: "Store".into(),
                x: 512.0,
                y: 20.0,
                width: 132.0,
                height: 66.0,
                kind: SvgDiagramNodeKind::Database,
                class_name: None,
            },
            SvgDiagramNode {
                label: "OK".into(),
                x: 72.0,
                y: 122.0,
                width: 88.0,
                height: 88.0,
                kind: SvgDiagramNodeKind::Circle,
                class_name: None,
            },
            SvgDiagramNode {
                label: "Done".into(),
                x: 228.0,
                y: 122.0,
                width: 88.0,
                height: 88.0,
                kind: SvgDiagramNodeKind::DoubleCircle,
                class_name: None,
            },
            SvgDiagramNode {
                label: "Input".into(),
                x: 370.0,
                y: 134.0,
                width: 148.0,
                height: 64.0,
                kind: SvgDiagramNodeKind::Parallelogram,
                class_name: None,
            },
            SvgDiagramNode {
                label: "Manual".into(),
                x: 540.0,
                y: 132.0,
                width: 116.0,
                height: 68.0,
                kind: SvgDiagramNodeKind::Trapezoid,
                class_name: None,
            },
        ],
        edges: Vec::new(),
        clusters: Vec::new(),
        style_sheet: SvgDiagramStyleSheet::default(),
        layout: SvgDiagramLayout::manual(),
        theme: SvgTheme::flatish(),
        width: 700.0,
        height: 240.0,
    };

    let markup = render_markup(&preset);

    assert!(markup.contains("Gateway"));
    assert!(markup.contains("Store"));
    assert!(markup.contains("Done"));
    assert!(markup.contains("Manual"));
    assert_golden("diagram/shape_catalog.svg", &markup);
}

#[test]
fn clustered_processing_preset_golden_matches() {
    let preset = SvgDiagramPreset::clustered_processing(SvgTheme::flatish(), 760.0, 260.0);
    let markup = render_markup(&preset);

    assert!(markup.contains("Processing"));
    assert!(markup.contains("indexed"));
    assert_golden("diagram/clustered_flow.svg", &markup);
}

#[test]
fn subgraph_pipeline_preset_golden_matches() {
    let preset = SvgDiagramPreset::subgraph_pipeline(SvgTheme::flatish(), 760.0, 280.0);
    let markup = render_markup(&preset);

    assert!(markup.contains("Ingest"));
    assert!(markup.contains("Deliver"));
    assert!(markup.contains("assets"));
    assert_golden("diagram/subgraph_pipeline.svg", &markup);
}

#[test]
fn typed_style_classes_golden_matches() {
    let style_sheet = SvgDiagramStyleSheet::default()
        .with_node_class(SvgDiagramNodeClass::new(
            "entry",
            SvgDiagramNodeStyle::default()
                .with_fill("#DCEEFF")
                .with_fill_opacity(0.94)
                .with_stroke("#2B6CB0")
                .with_stroke_width(2.6)
                .with_text_fill("#12345B")
                .with_text_weight(800),
        ))
        .with_node_class(SvgDiagramNodeClass::new(
            "compute",
            SvgDiagramNodeStyle::default()
                .with_fill("#E8FFF3")
                .with_stroke("#1F8F5F")
                .with_stroke_width(2.4)
                .with_text_fill("#114030"),
        ))
        .with_node_class(SvgDiagramNodeClass::new(
            "publish",
            SvgDiagramNodeStyle::default()
                .with_fill("#FFF1D8")
                .with_stroke("#B7791F")
                .with_stroke_width(2.4)
                .with_text_fill("#5F370E"),
        ))
        .with_edge_class(SvgDiagramEdgeClass::new(
            "signal",
            SvgDiagramEdgeStyle::default()
                .with_stroke("#2B6CB0")
                .with_stroke_width(2.6)
                .with_label_fill("#1E4E8C")
                .with_label_weight(800),
        ))
        .with_edge_class(SvgDiagramEdgeClass::new(
            "handoff",
            SvgDiagramEdgeStyle::default()
                .with_stroke("#9F7AEA")
                .with_stroke_width(2.4)
                .with_stroke_dasharray("8 5")
                .with_label_fill("#6B46C1"),
        ))
        .with_cluster_class(SvgDiagramClusterClass::new(
            "ingest",
            SvgDiagramClusterStyle::default()
                .with_fill("#EDF7FF")
                .with_fill_opacity(0.86)
                .with_stroke("#90CDF4")
                .with_stroke_width(1.8)
                .with_stroke_dasharray("10 6")
                .with_label_fill("#1A4A7A")
                .with_label_weight(900),
        ))
        .with_cluster_class(SvgDiagramClusterClass::new(
            "deliver",
            SvgDiagramClusterStyle::default()
                .with_fill("#FFF7E6")
                .with_fill_opacity(0.88)
                .with_stroke("#F6AD55")
                .with_stroke_width(1.8)
                .with_stroke_dasharray("6 4")
                .with_label_fill("#8C4B12"),
        ));

    let mut preset = SvgDiagramPreset::subgraph_pipeline(SvgTheme::flatish(), 760.0, 280.0)
        .with_style_sheet(style_sheet);
    preset.nodes[0] = preset.nodes[0].clone().with_class("entry");
    preset.nodes[1] = preset.nodes[1].clone().with_class("compute");
    preset.nodes[3] = preset.nodes[3].clone().with_class("compute");
    preset.nodes[4] = preset.nodes[4].clone().with_class("publish");
    preset.nodes[5] = preset.nodes[5].clone().with_class("publish");
    preset.edges[0] = preset.edges[0].clone().with_class("signal");
    preset.edges[1] = preset.edges[1].clone().with_class("signal");
    preset.edges[2] = preset.edges[2].clone().with_class("handoff");
    preset.edges[3] = preset.edges[3].clone().with_class("handoff");
    preset.edges[4] = preset.edges[4].clone().with_class("signal");
    preset.edges[5] = preset.edges[5].clone().with_class("signal");
    preset.clusters[0] = preset.clusters[0].clone().with_class("ingest");
    preset.clusters[1] = preset.clusters[1].clone().with_class("deliver");

    let markup = render_markup(&preset);

    assert!(markup.contains("#2B6CB0"));
    assert!(markup.contains("#FFF7E6"));
    assert!(markup.contains("stroke-dasharray=\"8 5\""));
    assert_golden("diagram/styled_classes.svg", &markup);
}
