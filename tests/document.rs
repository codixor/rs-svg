use std::{fs, path::PathBuf};

use rs_svg::{
    SvgDefs, SvgDocument, SvgDocumentNode, SvgDocumentWriteCfg, SvgFilterDef, SvgFilterPrimitive,
    SvgGradientStop, SvgGroupNode, SvgLinearGradientDef, SvgLowerCfg, SvgNodeStyle,
    SvgPathArtifact, SvgPathData, SvgPathSet, SvgRadialGradientDef, SvgTextNode, SvgUseNode,
    SvgViewBox, lower_document, lower_path_set_document, symbol_from_nodes,
};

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

#[test]
#[allow(clippy::too_many_lines)]
fn lower_document_with_typed_filters_and_symbols_matches_the_production_golden() {
    let symbol = symbol_from_nodes(
        "chip-symbol",
        &[SvgDocumentNode::Group(
            SvgGroupNode::new(vec![
                SvgDocumentNode::Path(
                    SvgPathArtifact::new(
                        None,
                        SvgPathData::new("M2 12 L12 2 L22 12 L12 22 Z")
                            .expect("path data should build"),
                        true,
                    )
                    .with_attr("fill", "currentColor"),
                ),
                SvgDocumentNode::Text(
                    SvgTextNode::new(12.0, 14.5, "A")
                        .with_style(SvgNodeStyle::new().with_attr("text-anchor", "middle")),
                ),
            ])
            .with_style(SvgNodeStyle::new().with_attr("opacity", "0.95")),
        )],
        Some(SvgViewBox::new(0.0, 0.0, 24.0, 24.0).expect("view box should build")),
        None,
    )
    .expect("symbol should build");

    let defs = SvgDefs {
        linear_gradients: vec![
            SvgLinearGradientDef::new("surface-fill")
                .with_coords("0%", "0%", "100%", "100%")
                .with_stop(SvgGradientStop::new("0%", "#ffffff"))
                .with_stop(SvgGradientStop::new("100%", "#dbeafe").with_opacity(0.92)),
        ],
        radial_gradients: vec![
            SvgRadialGradientDef::new("surface-halo")
                .with_center("50%", "50%", "60%")
                .with_stop(SvgGradientStop::new("0%", "#60a5fa").with_opacity(0.85))
                .with_stop(SvgGradientStop::new("100%", "#1d4ed8").with_opacity(0.18)),
        ],
        filters: vec![
            SvgFilterDef::new("surface-shadow")
                .with_region("-20%", "-20%", "140%", "140%")
                .with_primitive(
                    SvgFilterPrimitive::offset()
                        .with_attr("dx", "0")
                        .with_attr("dy", "4")
                        .with_attr("in", "SourceAlpha")
                        .with_attr("result", "offset"),
                )
                .with_primitive(
                    SvgFilterPrimitive::gaussian_blur()
                        .with_attr("in", "offset")
                        .with_attr("stdDeviation", "8")
                        .with_attr("result", "blur"),
                )
                .with_primitive(
                    SvgFilterPrimitive::flood()
                        .with_attr("flood-color", "#0f172a")
                        .with_attr("flood-opacity", "0.22")
                        .with_attr("result", "shadow"),
                )
                .with_primitive(
                    SvgFilterPrimitive::composite()
                        .with_attr("in", "shadow")
                        .with_attr("in2", "blur")
                        .with_attr("operator", "in")
                        .with_attr("result", "shadow"),
                )
                .with_primitive(
                    SvgFilterPrimitive::merge()
                        .with_child(SvgFilterPrimitive::merge_node().with_attr("in", "shadow"))
                        .with_child(
                            SvgFilterPrimitive::merge_node().with_attr("in", "SourceGraphic"),
                        ),
                ),
        ],
        symbols: vec![symbol],
    };

    let document = SvgDocument::new()
        .with_view_box(SvgViewBox::new(0.0, 0.0, 320.0, 180.0).expect("view box should build"))
        .with_defs(defs)
        .with_node(
            SvgDocumentNode::Path(
                SvgPathArtifact::new(
                    None,
                    SvgPathData::new("M12 20 H308 V164 H12 Z").expect("path data should build"),
                    true,
                )
                .with_attr("fill", "url(#surface-fill)")
                .with_attr("filter", "url(#surface-shadow)"),
            ),
        )
        .with_node(
            SvgDocumentNode::Path(
                SvgPathArtifact::new(
                    None,
                    SvgPathData::new("M56 34 C92 16 160 12 240 34 C286 46 300 72 286 110 C266 150 118 160 72 126 C42 104 30 62 56 34 Z")
                        .expect("path data should build"),
                    true,
                )
                .with_attr("fill", "url(#surface-halo)")
                .with_attr("opacity", "0.55"),
            ),
        )
        .with_node(
            SvgDocumentNode::Use(
                SvgUseNode::new("#chip-symbol")
                    .with_position(38.0, 36.0)
                    .with_size(28.0, 28.0)
                    .with_style(SvgNodeStyle::new().with_attr("fill", "#1d4ed8")),
            ),
        )
        .with_node(
            SvgDocumentNode::Text(
                SvgTextNode::new(78.0, 56.0, "Typed defs").with_style(
                    SvgNodeStyle::new()
                        .with_attr("fill", "#0f172a")
                        .with_attr("font-size", "20")
                        .with_attr("font-weight", "700"),
                ),
            ),
        );

    let lowered =
        lower_document(&document, SvgDocumentWriteCfg::default()).expect("document should lower");
    assert_golden("document_surface.svg", &lowered.markup);
}

#[test]
fn lower_path_set_document_keeps_the_core_typed_before_serialization() {
    let paths = SvgPathSet::new(vec![
        SvgPathArtifact::new(
            None,
            SvgPathData::new("M8 8 H56 V56 H8 Z").expect("path data should build"),
            true,
        )
        .with_attr("fill", "#0f172a"),
        SvgPathArtifact::new(
            None,
            SvgPathData::new("M20 20 L44 44").expect("path data should build"),
            false,
        )
        .with_attr("stroke", "#60a5fa")
        .with_attr("stroke-width", "4")
        .with_attr("stroke-linecap", "round"),
    ])
    .expect("path set should build");

    let document = lower_path_set_document(
        &paths,
        SvgLowerCfg::new()
            .with_xmlns(true)
            .with_view_box(SvgViewBox::new(0.0, 0.0, 64.0, 64.0).expect("view box should build")),
    )
    .expect("typed lower should build");

    assert_eq!(document.nodes.len(), 2);
    let lowered =
        lower_document(&document, SvgDocumentWriteCfg::default()).expect("document should lower");
    assert_golden("lower_path_set_document.svg", &lowered.markup);
}
