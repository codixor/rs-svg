use rs_svg::{
    SvgArtifact, SvgMarkup, SvgNormalizeCfg, SvgParseCfg, SvgPathData, SvgPathId, SvgPathSet,
    SvgSourceName, SvgViewBox, normalize_svg, parse_svg,
};

fn assert_close(left: f32, right: f32) {
    assert!((left - right).abs() < f32::EPSILON);
}

#[test]
fn parse_svg_extracts_view_box_and_paths_from_markup() {
    let source = SvgArtifact::new(
        SvgSourceName::new("icons/check.svg").expect("source should build"),
        SvgMarkup::new(
            r#"<svg viewBox="0 0 16 16" width="16" height="16"><path id="outline" d="M1 1 L15 15 Z"/></svg>"#,
        )
        .expect("markup should build"),
        None,
        None,
    );

    let parsed = parse_svg(source, SvgParseCfg::default()).expect("svg should parse");
    assert_eq!(parsed.paths.len(), 1);
    assert_eq!(
        parsed.paths.as_slice()[0]
            .id
            .as_ref()
            .map(SvgPathId::as_str),
        Some("outline")
    );
    assert_eq!(parsed.paths.as_slice()[0].data.as_str(), "M1 1 L15 15 Z");
    assert_eq!(
        parsed.resolved_view_box,
        Some(SvgViewBox::new(0.0, 0.0, 16.0, 16.0).expect("view box should build"))
    );
    assert_close(parsed.resolved_size.expect("size should parse").width, 16.0);
}

#[test]
fn normalize_svg_synthesizes_bounds_from_view_box() {
    let source = SvgArtifact::new(
        SvgSourceName::new("icons/check.svg").expect("source should build"),
        SvgMarkup::new(r#"<svg viewBox="0 0 32 32"><path d="M0 0 L32 32"/></svg>"#)
            .expect("markup should build"),
        None,
        None,
    );

    let parsed = parse_svg(source, SvgParseCfg::default()).expect("svg should parse");
    let normalized = normalize_svg(parsed, SvgNormalizeCfg::new());

    assert_eq!(
        normalized.normalized_view_box,
        Some(SvgViewBox::new(0.0, 0.0, 32.0, 32.0).expect("view box should build"))
    );
    assert_close(normalized.bounds.expect("bounds should exist").max.x, 32.0);
}

#[test]
fn parse_svg_rejects_pathless_markup_by_default() {
    let source = SvgArtifact::new(
        SvgSourceName::new("icons/empty.svg").expect("source should build"),
        SvgMarkup::new(r#"<svg viewBox="0 0 16 16"></svg>"#).expect("markup should build"),
        None,
        None,
    );

    assert!(parse_svg(source, SvgParseCfg::default()).is_err());
    assert!(SvgPathSet::new(vec![]).is_err());
    assert!(SvgPathData::new("").is_err());
}
