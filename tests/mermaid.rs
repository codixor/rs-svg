use indoc::indoc;
use rs_svg::{
    SvgDiagramLayoutDirection, SvgDiagramNodeKind, SvgMermaidParserCfg, parse_mermaid_flowchart,
};

#[test]
fn mermaid_flowchart_subset_parses_nodes_edges_and_direction() {
    let preset = parse_mermaid_flowchart(
        indoc! {"
            flowchart TD
            A([Fetch]) -->|ingest| B{Validate?}
            B --> C[Store]
        "},
        SvgMermaidParserCfg::default(),
    )
    .expect("mermaid flowchart should parse");

    assert_eq!(
        preset.layout.direction,
        SvgDiagramLayoutDirection::TopToBottom
    );
    assert_eq!(preset.nodes.len(), 3);
    assert_eq!(preset.edges.len(), 2);
    assert_eq!(preset.nodes[0].kind, SvgDiagramNodeKind::StartEnd);
    assert_eq!(preset.nodes[1].kind, SvgDiagramNodeKind::Decision);
    assert_eq!(
        preset.edges[0]
            .label
            .as_ref()
            .map(|label| label.text.as_str()),
        Some("ingest")
    );
}

#[test]
fn mermaid_parser_maps_subgraphs_classes_and_link_styles() {
    let preset = parse_mermaid_flowchart(
        indoc! {"
            flowchart LR
            subgraph ingest[Ingest]
              A[Collect]
              B[[Parse]]
            end
            B --> C[/Publish/]
            classDef warm fill:#EDF7FF,stroke:#90CDF4,color:#1A4A7A,stroke-width:2px;
            class ingest,A,B warm
            linkStyle 0 stroke:#9F7AEA,color:#6B46C1,stroke-width:2px,stroke-dasharray:8 5;
        "},
        SvgMermaidParserCfg::default(),
    )
    .expect("styled mermaid flowchart should parse");

    assert_eq!(preset.clusters.len(), 1);
    assert_eq!(preset.clusters[0].label, "Ingest");
    assert_eq!(preset.clusters[0].class_name.as_deref(), Some("warm"));
    assert_eq!(preset.nodes[0].class_name.as_deref(), Some("warm"));
    assert_eq!(preset.nodes[1].class_name.as_deref(), Some("warm"));
    assert_eq!(preset.nodes[1].kind, SvgDiagramNodeKind::Subroutine);
    assert_eq!(preset.nodes[2].kind, SvgDiagramNodeKind::Parallelogram);
    assert_eq!(preset.style_sheet.node_classes[0].name, "warm");
    assert_eq!(preset.style_sheet.cluster_classes[0].name, "warm");
    assert_eq!(
        preset.edges[0].class_name.as_deref(),
        Some("mermaid_link_style_0")
    );
    assert_eq!(
        preset.style_sheet.edge_classes[0]
            .style
            .stroke_dasharray
            .as_deref(),
        Some("8 5")
    );
}
