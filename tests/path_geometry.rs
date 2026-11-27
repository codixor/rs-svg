use rs_svg::{
    SvgBounds, SvgPathCommand, SvgPathData, SvgPoint, SvgScaleMode, SvgViewBox,
    compute_normalize_transform, flatten_path, flatten_subpaths, parse_path_commands, path_bounds,
    saturate_unit,
};

fn assert_close(left: f32, right: f32) {
    assert!((left - right).abs() < f32::EPSILON);
}

fn assert_point_close(left: SvgPoint, right: SvgPoint) {
    assert_close(left.x, right.x);
    assert_close(left.y, right.y);
}

#[test]
fn geometry_helpers_compute_bounds_center_and_transform() {
    let bounds = SvgBounds::from_points(&[SvgPoint::new(0.0, 0.0), SvgPoint::new(20.0, 10.0)])
        .expect("bounds should build");
    assert_close(bounds.width(), 20.0);
    assert_close(bounds.height(), 10.0);
    assert_point_close(bounds.center(), SvgPoint::new(10.0, 5.0));
    assert_point_close(
        SvgPoint::new(0.0, 0.0).lerp(SvgPoint::new(10.0, 10.0), 0.5),
        SvgPoint::new(5.0, 5.0),
    );
    assert_close(saturate_unit(2.0), 1.0);

    let transform = compute_normalize_transform(
        bounds,
        SvgViewBox::new(0.0, 0.0, 100.0, 100.0).expect("view box should build"),
        10.0,
        SvgScaleMode::Uniform,
    );
    let normalized_center = transform.apply(bounds.center());
    assert_eq!(normalized_center, SvgPoint::new(50.0, 50.0));
}

#[test]
fn parse_and_flatten_path_commands_support_absolute_and_relative_curves() {
    let data =
        SvgPathData::new("M0 0 l10 0 q5 5 10 0 c5 -5 10 -5 15 0 z").expect("path should build");
    let commands = parse_path_commands(&data).expect("commands should parse");

    assert!(matches!(commands.first(), Some(SvgPathCommand::MoveTo(_))));
    assert!(matches!(commands.last(), Some(SvgPathCommand::ClosePath)));

    let flat = flatten_path(&commands, 4);
    assert!(flat.len() > commands.len());
    let subs = flatten_subpaths(&commands, 4);
    assert_eq!(subs.len(), 1);
    assert!(subs[0].len() >= flat.len().saturating_sub(1));
}

#[test]
fn path_bounds_follow_flattened_geometry() {
    let data = SvgPathData::new("M2 3 L8 3 L8 9 L2 9 Z").expect("path should build");
    let commands = parse_path_commands(&data).expect("commands should parse");
    let bounds = path_bounds(&commands, 1).expect("bounds should exist");

    assert_eq!(bounds.min, SvgPoint::new(2.0, 3.0));
    assert_eq!(bounds.max, SvgPoint::new(8.0, 9.0));
}

#[test]
fn path_commands_require_operands_and_close_has_no_implicit_repeat() {
    for input in ["M0 0 L", "M0 0 Z 1"] {
        let path = rs_svg::SvgPathData::new(input).unwrap();
        assert!(rs_svg::parse_path_commands(&path).is_err());
    }
}
