use rs_svg::{
    SvgBounds, SvgLowerCfg, SvgMorphArtifact, SvgMorphCfg, SvgMorphEmitMode, SvgMorphName,
    SvgPathArtifact, SvgPathData, SvgPathId, SvgPathSet, SvgPoint, lower_morph_frame,
    lower_path_set, morph_frame,
};

#[test]
fn morph_frame_interpolates_simple_paths_to_midpoint() {
    let from = SvgPathSet::new(vec![SvgPathArtifact::new(
        Some(SvgPathId::new("from").expect("id should build")),
        SvgPathData::new("M0 0 L10 0").expect("path should build"),
        false,
    )])
    .expect("from should build");
    let to = SvgPathSet::new(vec![SvgPathArtifact::new(
        Some(SvgPathId::new("to").expect("id should build")),
        SvgPathData::new("M0 0 L20 0").expect("path should build"),
        false,
    )])
    .expect("to should build");
    let artifact = SvgMorphArtifact::new(
        Some(SvgMorphName::new("line-grow").expect("name should build")),
        from,
        to,
        false,
    )
    .expect("artifact should build");

    let frame = morph_frame(
        &artifact,
        0.5,
        SvgMorphCfg {
            points: 5,
            ..SvgMorphCfg::default()
        },
    )
    .expect("frame should build");

    assert_eq!(
        frame.name.as_ref().map(SvgMorphName::as_str),
        Some("line-grow")
    );
    assert_eq!(frame.paths.len(), 1);
    let bounds = frame.bounds.expect("bounds should be present");
    assert_eq!(
        bounds,
        SvgBounds::from_points(&[SvgPoint::new(0.0, 0.0), SvgPoint::new(15.0, 0.0),])
            .expect("bounds should build")
    );
    assert!(
        frame.paths.as_slice()[0]
            .data
            .as_str()
            .contains("15.000,0.000")
    );
}

#[test]
fn morph_frame_can_emit_cubic_paths() {
    let from = SvgPathSet::new(vec![SvgPathArtifact::new(
        None,
        SvgPathData::new("M0 0 L10 0 L10 10").expect("path should build"),
        false,
    )])
    .expect("from should build");
    let to = SvgPathSet::new(vec![SvgPathArtifact::new(
        None,
        SvgPathData::new("M0 0 L12 0 L12 12").expect("path should build"),
        false,
    )])
    .expect("to should build");
    let artifact = SvgMorphArtifact::new(None, from, to, false).expect("artifact should build");

    let frame = morph_frame(
        &artifact,
        0.5,
        SvgMorphCfg {
            points: 6,
            emit: SvgMorphEmitMode::Cubic,
            ..SvgMorphCfg::default()
        },
    )
    .expect("frame should build");

    assert!(frame.paths.as_slice()[0].data.as_str().contains('C'));
}

#[test]
fn lower_helpers_emit_svg_markup_ready_for_icon_consumers() {
    let paths = SvgPathSet::new(vec![SvgPathArtifact::new(
        Some(SvgPathId::new("glyph").expect("id should build")),
        SvgPathData::new("M0 0 L10 10").expect("path should build"),
        false,
    )])
    .expect("paths should build");
    let lowered = lower_path_set(&paths, SvgLowerCfg::default()).expect("lowered should build");
    assert!(lowered.markup.starts_with("<svg"));
    assert!(
        lowered
            .markup
            .contains("xmlns=\"http://www.w3.org/2000/svg\"")
    );
    assert!(lowered.markup.contains("id=\"glyph\""));
    assert!(lowered.markup.contains("<path"));

    let artifact = SvgMorphArtifact::new(
        None,
        paths.clone(),
        SvgPathSet::new(vec![SvgPathArtifact::new(
            Some(SvgPathId::new("glyph").expect("id should build")),
            SvgPathData::new("M0 0 L20 20").expect("path should build"),
            false,
        )])
        .expect("paths should build"),
        false,
    )
    .expect("artifact should build");
    let frame = morph_frame(
        &artifact,
        0.5,
        SvgMorphCfg {
            points: 4,
            ..SvgMorphCfg::default()
        },
    )
    .expect("frame should build");
    let lowered_frame =
        lower_morph_frame(&frame, SvgLowerCfg::default()).expect("lower should work");
    assert!(lowered_frame.markup.contains("<svg"));
    assert!(lowered_frame.markup.contains("<path"));
}
