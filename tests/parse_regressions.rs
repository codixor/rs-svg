use rs_svg::{
    ParsedSvgArtifact, SvgArtifact, SvgDocument, SvgDocumentNode, SvgDocumentWriteCfg, SvgError,
    SvgLowerCfg, SvgMarkup, SvgParseCfg, SvgPathArtifact, SvgPathCommand, SvgPathData, SvgPathId,
    SvgPathSet, SvgPoint, SvgSize, SvgSourceName, lower_document, lower_path_set,
    parse_path_commands, parse_svg, parse_transform_list,
};

fn parse(markup: &str, config: SvgParseCfg) -> Result<ParsedSvgArtifact, SvgError> {
    let source = SvgArtifact::new(
        SvgSourceName::new("figure.svg")?,
        SvgMarkup::new(markup)?,
        None,
        None,
    );
    parse_svg(source, config)
}

#[test]
fn paint_order_and_xml_boundaries_survive_extraction() {
    let svg = r#"<s:svg xmlns:s="http://www.w3.org/2000/svg" xmlns:other="urn:other">
      <!-- <path d="M0 0 L1 1"/> --><s:defs><s:path d="M0 0 L2 2"/></s:defs>
      <s:rect id="background" width="4" height="5"/>
      <s:g><s:path data-label="right > left" id="line" d="M0 0 L2 2"/></s:g>
      <other:circle r="1"/><g xmlns=""><path id="foreign" d="M7 7"/></g>
      <path id="unqualified" d="M3 3"/><s:circle id="foreground" r="1"/>
    </s:svg>"#;
    let parsed = parse(svg, SvgParseCfg::default()).unwrap();
    let ids: Vec<_> = parsed
        .paths
        .as_slice()
        .iter()
        .filter_map(|p| p.id.as_ref().map(SvgPathId::as_str))
        .collect();
    assert_eq!(ids, ["background", "line", "foreground"]);
    let paths_only = parse(svg, SvgParseCfg::default().with_basic_shapes(false)).unwrap();
    assert_eq!(paths_only.paths.len(), 1);
    assert!(parse("<svg><path d='M0 0'/></g>", SvgParseCfg::default()).is_err());
}

#[test]
fn comma_separated_transforms_preserve_svg_composition_through_lowering() {
    let transform = "translate(10 0), scale(2)";
    let svg = format!(r#"<svg><path d="M1 1 H3 V3 Z" transform="{transform}"/></svg>"#);
    assert_eq!(
        parse_transform_list(transform)
            .unwrap()
            .to_affine()
            .apply(SvgPoint::new(1.0, 1.0)),
        SvgPoint::new(12.0, 2.0)
    );
    for flatten in [false, true] {
        let parsed = parse(
            &svg,
            SvgParseCfg::default().with_flattened_transforms(flatten),
        )
        .unwrap();
        let lowered = lower_path_set(&parsed.paths, SvgLowerCfg::default()).unwrap();
        let xml = roxmltree::Document::parse(&lowered.markup).unwrap();
        let root = xml.root_element();
        assert_eq!(root.attribute("viewBox"), Some("12 2 4 4"));
        assert_eq!(
            root.first_element_child().unwrap().attribute("transform"),
            (!flatten).then_some(transform)
        );
    }
    for malformed in [",scale(2)", "scale(2),", "scale(2),,scale(2)"] {
        assert!(parse_transform_list(malformed).is_err());
    }
}

#[test]
fn stroke_properties_survive_group_extraction_and_size_the_lowered_viewport() {
    let svg = r#"<svg stroke="red" stroke-width="20"><g style="stroke-width:4 !important">
      <g stroke="blue"><path d="M0 0 H10" style="stroke:inherit; fill:none"/></g>
      <path d="M0 10 H10" stroke-width="8" style="stroke-width:2"/>
      <path d="M0 20 H10" stroke="initial"/>
    </g></svg>"#;
    let parsed = parse(svg, SvgParseCfg::default()).unwrap();
    let lowered = lower_path_set(&parsed.paths, SvgLowerCfg::default()).unwrap();
    let xml = roxmltree::Document::parse(&lowered.markup).unwrap();
    let root = xml.root_element();
    assert_eq!(root.attribute("viewBox"), Some("-2 -2 14 22"));
    let paths: Vec<_> = root
        .children()
        .filter(roxmltree::Node::is_element)
        .collect();
    assert_eq!(paths[0].attribute("stroke"), Some("blue"));
    assert_eq!(paths[0].attribute("stroke-width"), Some("4"));
    assert!(paths[0].attribute("style").unwrap().contains("fill:none"));
    assert_eq!(paths[1].attribute("stroke"), Some("red"));
    assert_eq!(paths[1].attribute("style"), Some("stroke-width:2"));
    assert_eq!(paths[2].attribute("stroke"), None);
}

#[cfg(feature = "geo-hooks")]
#[test]
fn boolean_geometry_respects_inherited_and_overridden_fill_rules() {
    use rs_svg::{SvgBooleanCfg, SvgBooleanOp, boolean_path_sets};

    let probe = parse(
        "<svg><rect x='4' y='4' width='2' height='2'/></svg>",
        SvgParseCfg::default(),
    )
    .unwrap();
    for (local, covers_center) in [
        ("", false),
        ("style='fill-rule:unset'", false),
        ("fill-rule='nonzero'", true),
        ("fill-rule='evenodd' style='fill-rule:nonzero'", true),
    ] {
        let svg = format!(
            r#"<svg fill-rule="nonzero"><g fill-rule="nonzero" style="fill-rule:evenodd !important"><g><path {local} d="M0 0H10V10H0Z M2 2H8V8H2Z"/></g></g></svg>"#
        );
        let shape = parse(&svg, SvgParseCfg::default()).unwrap();
        let clipped = boolean_path_sets(
            &shape.paths,
            &probe.paths,
            SvgBooleanOp::Intersection,
            SvgBooleanCfg::default(),
        );
        if covers_center {
            assert_eq!(clipped.unwrap().len(), 1);
        } else {
            assert!(matches!(clipped, Err(SvgError::EmptyPathSet)));
        }
    }
}

#[test]
fn nested_transforms_match_in_preserved_and_flattened_paths() {
    let svg = r#"<svg><g transform="translate(10 4)"><g transform="scale(2)">
       <path transform="translate(3 0)" d="M1 1 L2 2"/></g></g>
       <path id="sibling" d="M0 0 L1 1"/></svg>"#;
    let parsed = parse(svg, SvgParseCfg::default()).unwrap();
    let transform = parsed.paths.as_slice()[0]
        .meta
        .transform
        .as_deref()
        .unwrap();
    assert_eq!(
        parse_transform_list(transform)
            .unwrap()
            .to_affine()
            .apply(SvgPoint::new(1.0, 1.0)),
        SvgPoint::new(18.0, 6.0)
    );
    assert!(parsed.paths.as_slice()[1].meta.transform.is_none());
    let flat = parse(svg, SvgParseCfg::default().with_flattened_transforms(true)).unwrap();
    assert!(flat.paths.as_slice()[0].meta.transform.is_none());
    assert_eq!(
        parse_path_commands(&flat.paths.as_slice()[0].data).unwrap()[0],
        SvgPathCommand::MoveTo(SvgPoint::new(18.0, 6.0))
    );
}

#[test]
fn extraction_decodes_xml_attributes_once_and_preserves_qualified_names() {
    let svg = r#"<svg xmlns:note="urn:note"><path aria-label="A &amp; B &#x3e; C" note:value="a&amp;b" d="M0 0 L1 1"/></svg>"#;
    let parsed = parse(svg, SvgParseCfg::default()).unwrap();
    let lowered = lower_path_set(&parsed.paths, SvgLowerCfg::default()).unwrap();
    let xml = roxmltree::Document::parse(&lowered.markup).unwrap();
    let path = xml.root_element().first_element_child().unwrap();
    assert_eq!(path.attribute("aria-label"), Some("A & B > C"));
    assert_eq!(path.attribute(("urn:note", "value")), Some("a&b"));
}

#[test]
fn absolute_lengths_resolve_and_percentages_use_the_correct_viewport_axes() {
    let svg = r#"<svg width="1in" height="25.4mm" viewBox="0 0 200 100">
      <line x1="50%" y1="50%" x2="1pc" y2="72pt"/>
      <svg x="10%" y="10%" width="50%" height="50%" viewBox="0 0 10 5"><path d="M1 1 L2 2"/></svg></svg>"#;
    let doc = parse(svg, SvgParseCfg::default().with_flattened_transforms(true)).unwrap();
    assert_eq!(doc.resolved_size, Some(SvgSize::new(96.0, 96.0).unwrap()));
    assert_eq!(
        parse_path_commands(&doc.paths.as_slice()[0].data).unwrap(),
        [
            SvgPathCommand::MoveTo(SvgPoint::new(100.0, 50.0)),
            SvgPathCommand::LineTo(SvgPoint::new(16.0, 96.0))
        ]
    );
    assert_eq!(
        parse_path_commands(&doc.paths.as_slice()[1].data).unwrap()[0],
        SvgPathCommand::MoveTo(SvgPoint::new(30.0, 20.0))
    );
    for length in ["50%", "7unknown", "1em"] {
        let markup = format!(r#"<svg width="{length}" height="50"><path d="M0 0 L1 1"/></svg>"#);
        assert!(parse(&markup, SvgParseCfg::default()).is_err());
    }
}

#[test]
fn authored_arc_and_shorthand_paths_can_be_exported_and_transformed() {
    let raw = "M16 12 H304 A16 16 0 0 1 320 28 V172 A16 16 0 0 1 304 188 H16 A16 16 0 0 1 0 172 V28 A16 16 0 0 1 16 12 Z";
    let path = SvgPathArtifact::new(None, SvgPathData::new(raw).unwrap(), true);
    let document = SvgDocument::new().with_node(SvgDocumentNode::Path(path.clone()));
    assert!(
        lower_document(&document, SvgDocumentWriteCfg::new())
            .unwrap()
            .markup
            .contains("<path")
    );
    let set = SvgPathSet::new(vec![path]).unwrap();
    let output =
        lower_path_set(&set, SvgLowerCfg::default().with_rewritten_path_data(false)).unwrap();
    assert!(output.markup.contains(raw));
    let rewritten =
        lower_path_set(&set, SvgLowerCfg::default().with_rewritten_path_data(true)).unwrap();
    let xml = roxmltree::Document::parse(&rewritten.markup).unwrap();
    let data = xml
        .root_element()
        .first_element_child()
        .unwrap()
        .attribute("d")
        .unwrap();
    assert!(data.contains('C') && !data.contains('A'));
    let d = SvgPathData::new("M0 0 q1 2 2 0 t2 0 c1 2 2 2 3 0 s2 -2 3 0 a2 2 0 0 1 4 0").unwrap();
    let commands = parse_path_commands(&d).unwrap();
    assert_eq!(
        commands[2],
        SvgPathCommand::QuadraticTo {
            control: SvgPoint::new(3.0, -2.0),
            point: SvgPoint::new(4.0, 0.0)
        }
    );
    assert_eq!(
        commands[4],
        SvgPathCommand::CubicTo {
            c1: SvgPoint::new(8.0, -2.0),
            c2: SvgPoint::new(9.0, -2.0),
            point: SvgPoint::new(10.0, 0.0)
        }
    );
    assert!(
        matches!(commands.last(),Some(SvgPathCommand::CubicTo { point,.. }) if *point==SvgPoint::new(14.0,0.0))
    );
}

#[test]
fn explicit_zero_radius_keeps_square_corners() {
    let data = |attrs: &str| {
        let svg = format!(r#"<svg><rect width="40" height="20" {attrs}/></svg>"#);
        parse(&svg, SvgParseCfg::default())
            .unwrap()
            .paths
            .as_slice()[0]
            .data
            .clone()
    };
    for (a, b) in [("rx", "ry"), ("ry", "rx")] {
        let one = format!("{a}='6'");
        assert_ne!(data(&one), data(""));
        assert_eq!(data(&format!("{one} {b}='0'")), data(""));
        assert_eq!(data(&format!("{one} {b}='auto'")), data(&one));
    }
}

#[test]
fn flattening_preserves_scaled_strokes_dashes_and_viewport() {
    for (scale, effect, expected) in [
        ("3", "", "-3 -3 36 6"),
        ("3 2", "", "-3 -2 36 4"),
        ("3", "vector-effect='non-scaling-stroke'", "-1 -1 32 2"),
    ] {
        let svg = format!(
            "<svg><g stroke='red' transform='scale({scale})'><path style='stroke-width:2' stroke-dasharray='4 2' {effect} d='M0 0 H10'/></g></svg>"
        );
        for flatten in [false, true] {
            let doc = parse(
                &svg,
                SvgParseCfg::default().with_flattened_transforms(flatten),
            )
            .unwrap();
            let lower = lower_path_set(
                &doc.paths,
                SvgLowerCfg::new().with_flattened_transforms(true),
            )
            .unwrap();
            let xml = roxmltree::Document::parse(&lower.markup).unwrap();
            let root = xml.root_element();
            let path = root.first_element_child().unwrap();
            assert!(path.attribute("transform").is_some());
            assert_eq!(path.attribute("stroke-dasharray"), Some("4 2"));
            assert_eq!(root.attribute("viewBox"), Some(expected));
        }
    }
}
