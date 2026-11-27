use std::{fs, path::PathBuf};

use rs_svg::{
    SvgComponentScene, SvgDecorativeBackgroundKind, SvgDecorativeBackgroundPreset,
    SvgDocumentWriteCfg, SvgError, SvgTheme, lower_document,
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

fn theme_for_kind(kind: SvgDecorativeBackgroundKind) -> SvgTheme {
    match kind {
        SvgDecorativeBackgroundKind::Orbs
        | SvgDecorativeBackgroundKind::Waves
        | SvgDecorativeBackgroundKind::Rings
        | SvgDecorativeBackgroundKind::Constellation => SvgTheme::glass(),
        SvgDecorativeBackgroundKind::Aurora | SvgDecorativeBackgroundKind::Beams => {
            SvgTheme::liquid()
        }
        SvgDecorativeBackgroundKind::Mesh | SvgDecorativeBackgroundKind::GridGlow => {
            SvgTheme::flatish()
        }
        SvgDecorativeBackgroundKind::Topography => SvgTheme::neumorphic(),
        SvgDecorativeBackgroundKind::Facets => SvgTheme::skeuomorphic(),
    }
}

fn lower_preset(kind: SvgDecorativeBackgroundKind, animated: bool) -> Result<String, SvgError> {
    let preset = SvgDecorativeBackgroundPreset {
        theme: theme_for_kind(kind),
        width: 960.0,
        height: 420.0,
        animated,
        kind,
    };
    let document = SvgComponentScene::new(preset.width, preset.height)?
        .with_node(preset.to_node()?)
        .to_document();
    Ok(lower_document(&document, SvgDocumentWriteCfg::default())?.markup)
}

#[test]
fn decorative_background_surface_lowers_for_all_complex_kinds() {
    let kinds = [
        SvgDecorativeBackgroundKind::Orbs,
        SvgDecorativeBackgroundKind::Aurora,
        SvgDecorativeBackgroundKind::Waves,
        SvgDecorativeBackgroundKind::Mesh,
        SvgDecorativeBackgroundKind::GridGlow,
        SvgDecorativeBackgroundKind::Rings,
        SvgDecorativeBackgroundKind::Topography,
        SvgDecorativeBackgroundKind::Constellation,
        SvgDecorativeBackgroundKind::Beams,
        SvgDecorativeBackgroundKind::Facets,
    ];

    for kind in kinds {
        let svg = lower_preset(kind, true).expect("decorative background should lower");
        assert!(svg.starts_with("<svg "));
        assert!(svg.contains("<g>"));
        assert!(svg.contains("<path "));
        assert!(svg.contains("animateTransform"));
    }
}

#[test]
fn decorative_background_golden_variants_match() {
    let fixtures = [
        ("decorative/orbs.svg", SvgDecorativeBackgroundKind::Orbs),
        ("decorative/aurora.svg", SvgDecorativeBackgroundKind::Aurora),
        ("decorative/waves.svg", SvgDecorativeBackgroundKind::Waves),
        ("decorative/mesh.svg", SvgDecorativeBackgroundKind::Mesh),
        (
            "decorative/grid_glow.svg",
            SvgDecorativeBackgroundKind::GridGlow,
        ),
        ("decorative/rings.svg", SvgDecorativeBackgroundKind::Rings),
        (
            "decorative/topography.svg",
            SvgDecorativeBackgroundKind::Topography,
        ),
        (
            "decorative/constellation.svg",
            SvgDecorativeBackgroundKind::Constellation,
        ),
        ("decorative/beams.svg", SvgDecorativeBackgroundKind::Beams),
        ("decorative/facets.svg", SvgDecorativeBackgroundKind::Facets),
    ];

    for (path, kind) in fixtures {
        let svg = lower_preset(kind, true).expect("decorative golden should lower");
        assert_golden(path, &svg);
    }
}
