use rs_svg::{
    LoweredSvgArtifact, NormalizedSvgArtifact, SvgArtifact, SvgBounds, SvgMarkup, SvgMorphArtifact,
    SvgMorphName, SvgPathArtifact, SvgPathData, SvgPathId, SvgPathSet, SvgPoint, SvgSize,
    SvgSourceName, SvgViewBox,
};

#[test]
fn svg_contracts_validate_empty_inputs() {
    assert!(SvgSourceName::new("").is_err());
    assert!(SvgMarkup::new("").is_err());
    assert!(SvgPathData::new("").is_err());
    assert!(SvgPathSet::new(vec![]).is_err());
    assert!(SvgSize::new(0.0, 12.0).is_err());
    assert!(SvgViewBox::new(0.0, 0.0, 0.0, 24.0).is_err());
}

#[test]
fn normalized_svg_contract_keeps_source_geometry_and_paths() {
    let source = SvgArtifact::new(
        SvgSourceName::new("icons/check.svg").expect("source should build"),
        SvgMarkup::new("<svg viewBox=\"0 0 24 24\"></svg>").expect("markup should build"),
        Some(SvgViewBox::new(0.0, 0.0, 24.0, 24.0).expect("view box should build")),
        Some(SvgSize::new(24.0, 24.0).expect("size should build")),
    );
    let points = [SvgPoint::new(0.0, 0.0), SvgPoint::new(24.0, 24.0)];
    let bounds = SvgBounds::from_points(&points).expect("bounds should build");
    let paths = SvgPathSet::new(vec![SvgPathArtifact::new(
        Some(SvgPathId::new("outline").expect("id should build")),
        SvgPathData::new("M0 0 L24 24").expect("path should build"),
        false,
    )])
    .expect("path set should build");

    let normalized =
        NormalizedSvgArtifact::new(source.clone(), source.view_box, Some(bounds), paths.clone());
    let lowered =
        LoweredSvgArtifact::new(source.markup.as_str(), source.view_box, Some(bounds), paths);

    assert_eq!(normalized.source.source_name.as_str(), "icons/check.svg");
    assert_eq!(normalized.paths.len(), 1);
    assert_eq!(lowered.markup, "<svg viewBox=\"0 0 24 24\"></svg>");
}

#[test]
fn morph_contract_requires_matching_path_counts() {
    let from = SvgPathSet::new(vec![SvgPathArtifact::new(
        None,
        SvgPathData::new("M0 0 L10 10").expect("path should build"),
        false,
    )])
    .expect("from paths should build");
    let to = SvgPathSet::new(vec![
        SvgPathArtifact::new(
            None,
            SvgPathData::new("M0 0 L10 10").expect("path should build"),
            false,
        ),
        SvgPathArtifact::new(
            None,
            SvgPathData::new("M10 10 L20 20").expect("path should build"),
            false,
        ),
    ])
    .expect("to paths should build");

    assert!(
        SvgMorphArtifact::new(
            Some(SvgMorphName::new("check-to-close").expect("name should build")),
            from,
            to,
            true
        )
        .is_err()
    );
}
