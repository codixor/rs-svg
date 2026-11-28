use rs_svg::{
    SvgCompressionCfg, SvgLowerCfg, SvgMorphArtifact, SvgMorphCfg, SvgPathArtifact, SvgPathData,
    SvgPathSet, SvgPathWriteCfg, SvgPoint, SvgViewBox, flatten_subpaths, lower_path_set,
    minify_svg, morph_frame, parse_path_commands, parse_transform_list,
};

fn path(data: &str) -> SvgPathArtifact {
    SvgPathArtifact::new(None, SvgPathData::new(data).unwrap(), data.ends_with('Z'))
}

#[test]
fn minifying_preserves_utf8_in_text_and_attribute_values() {
    let svg = r#"<svg aria-label="قُرآن é 🟢"><title>بداية l'été</title><!-- خ --><g/></svg>"#;
    let disabled = SvgCompressionCfg::new()
        .with_comments(false)
        .with_intertag_whitespace(false);
    assert_eq!(minify_svg(svg, disabled), svg);
    assert_eq!(
        minify_svg(svg, SvgCompressionCfg::new()),
        svg.replace("<!-- خ -->", "")
    );
}

#[test]
fn minifying_only_removes_structural_indentation() {
    let svg = r#"<svg>
  <g>  <path/>  </g>
  <text>  <tspan>one</tspan> <tspan>two</tspan>  </text>
  <g xml:space="preserve"><g>   <path/>   </g></g>
  <text><![CDATA[  <!-- literal -->  ]]></text>
</svg>"#;
    let result = minify_svg(svg, SvgCompressionCfg::new());
    assert_eq!(
        result,
        r#"<svg><g><path/></g><text>  <tspan>one</tspan> <tspan>two</tspan>  </text><g xml:space="preserve"><g>   <path/>   </g></g><text><![CDATA[  <!-- literal -->  ]]></text></svg>"#
    );
}

#[test]
fn synthesized_view_box_tracks_preserved_and_flattened_transform_lists() {
    let transform = "translate(10 100) scale(2)";
    assert_eq!(
        parse_transform_list(transform)
            .unwrap()
            .to_affine()
            .apply(SvgPoint::new(1.0, 0.0)),
        SvgPoint::new(12.0, 100.0)
    );
    let paths = SvgPathSet::new(vec![path("M1 0 H3 V2 H1 Z").with_transform(transform)]).unwrap();
    let expected = SvgViewBox::new(12.0, 100.0, 4.0, 4.0).unwrap();
    for flatten in [false, true] {
        let artifact = lower_path_set(
            &paths,
            SvgLowerCfg::new().with_flattened_transforms(flatten),
        )
        .unwrap();
        assert_eq!(artifact.view_box, Some(expected));
        let xml = roxmltree::Document::parse(&artifact.markup).unwrap();
        let root = xml.root_element();
        assert_eq!(root.attribute("viewBox"), Some("12 100 4 4"));
        let shape = root.first_element_child().unwrap();
        assert_eq!(
            shape.attribute("transform"),
            (!flatten).then_some(transform)
        );
        let data = SvgPathData::new(shape.attribute("d").unwrap()).unwrap();
        let commands = parse_path_commands(&data).unwrap();
        let bounds = rs_svg::path_bounds(&commands, 1).unwrap();
        assert_eq!(
            bounds.min,
            if flatten {
                SvgPoint::new(12.0, 100.0)
            } else {
                SvgPoint::new(1.0, 0.0)
            }
        );
    }
}

#[test]
fn synthesized_line_viewports_include_strokes_and_remain_positive_after_formatting() {
    for (data, width, height) in [("M1 1 H11", 14.0, 4.0), ("M1 1 V11", 4.0, 14.0)] {
        let paths = SvgPathSet::new(vec![
            path(data).with_style("stroke:black; stroke-width:4px"),
        ])
        .unwrap();
        for precision in [0, 4] {
            let cfg = SvgLowerCfg::new()
                .with_path_write(SvgPathWriteCfg::new().with_precision(precision));
            let artifact = lower_path_set(&paths, cfg).unwrap();
            let xml = roxmltree::Document::parse(&artifact.markup).unwrap();
            let view_box: Vec<f32> = xml
                .root_element()
                .attribute("viewBox")
                .unwrap()
                .split_whitespace()
                .map(|number| number.parse().unwrap())
                .collect();
            assert_eq!(view_box, [-1.0, -1.0, width, height]);
            let unstyled =
                lower_path_set(&SvgPathSet::new(vec![path(data)]).unwrap(), cfg).unwrap();
            let xml = roxmltree::Document::parse(&unstyled.markup).unwrap();
            assert!(
                xml.root_element()
                    .attribute("viewBox")
                    .unwrap()
                    .split_whitespace()
                    .skip(2)
                    .all(|dimension| dimension.parse::<f32>().unwrap() > 0.0)
            );
        }
    }
}

#[test]
fn compound_morph_reserves_both_endpoints_for_every_subpath() {
    let paths = SvgPathSet::new(vec![path("M0 0 H1000 M0 1 H1 M0 2 H1")]).unwrap();
    let morph = SvgMorphArtifact::new(None, paths.clone(), paths, false).unwrap();
    for budget in [1, 6, 9] {
        let frame = morph_frame(
            &morph,
            0.5,
            SvgMorphCfg {
                points: budget,
                ..SvgMorphCfg::default()
            },
        )
        .unwrap();
        let commands = parse_path_commands(&frame.paths.as_slice()[0].data).unwrap();
        let subpaths = flatten_subpaths(&commands, 1);
        assert_eq!(subpaths.len(), 3);
        assert!(subpaths.iter().all(|subpath| subpath.len() >= 2));
        assert_eq!(subpaths.iter().map(Vec::len).sum::<usize>(), budget.max(6));
    }
}

#[cfg(feature = "geo-hooks")]
#[test]
fn boolean_intersection_uses_each_elements_fill_rule_before_combining() {
    use rs_svg::{SvgBooleanCfg, SvgBooleanOp, SvgError, boolean_path_sets};

    let inner = path("M2 2 H8 V8 H2 Z");
    let outer = path("M0 0 H10 V10 H0 Z");
    let same_winding = path("M0 0 H10 V10 H0 Z M2 2 H8 V8 H2 Z");
    let opposite_winding = path("M0 0 H10 V10 H0 Z M2 2 V8 H8 V2 Z");
    let probe = SvgPathSet::new(vec![path("M4 4 H6 V6 H4 Z")]).unwrap();
    for (paths, covers_center) in [
        (vec![inner, outer], true),
        (vec![same_winding.clone()], true),
        (
            vec![same_winding.clone().with_attr("fill-rule", "evenodd")],
            false,
        ),
        (
            vec![
                same_winding
                    .with_attr("fill-rule", "evenodd")
                    .with_style("fill-rule:nonzero !important; fill-rule:evenodd"),
            ],
            true,
        ),
        (vec![opposite_winding], false),
    ] {
        let result = boolean_path_sets(
            &SvgPathSet::new(paths).unwrap(),
            &probe,
            SvgBooleanOp::Intersection,
            SvgBooleanCfg::default(),
        );
        if covers_center {
            let result = result.unwrap();
            assert_eq!(result.len(), 1);
            let commands = parse_path_commands(&result.as_slice()[0].data).unwrap();
            let bounds = rs_svg::path_bounds(&commands, 1).unwrap();
            assert_eq!(bounds.min, SvgPoint::new(4.0, 4.0));
            assert_eq!(bounds.max, SvgPoint::new(6.0, 6.0));
        } else {
            assert!(matches!(result, Err(SvgError::EmptyPathSet)));
        }
    }
}
