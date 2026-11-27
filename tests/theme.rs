use std::{fs, path::PathBuf};

use rs_svg::{
    SvgCardPreset, SvgDashboardWidgetPreset, SvgDiagramPreset, SvgDocumentWriteCfg, SvgError,
    SvgHeroIllustrationPreset, SvgTheme, lower_document,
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

fn lower_document_markup(document: &rs_svg::SvgDocument) -> Result<String, SvgError> {
    Ok(lower_document(document, SvgDocumentWriteCfg::default())?.markup)
}

fn assert_close(left: f32, right: f32) {
    assert!((left - right).abs() < f32::EPSILON);
}

#[test]
fn theme_presets_match_surface_defaults() {
    let themes = [
        SvgTheme::neumorphic(),
        SvgTheme::glass(),
        SvgTheme::liquid(),
        SvgTheme::flatish(),
        SvgTheme::skeuomorphic(),
    ];

    for theme in themes {
        let defaults = theme.surface_style.defaults();
        assert_close(theme.corner_radius, defaults.corner_radius);
        assert_close(theme.shadow_blur, defaults.shadow_blur);
        assert_close(theme.shadow_offset, defaults.shadow_offset);
        assert_eq!(theme.tokens.surface_gloss, defaults.surface_gloss);
        assert_eq!(theme.tokens.shadow_light, defaults.shadow_light);
        assert_eq!(theme.tokens.shadow_dark, defaults.shadow_dark);
    }
}

#[test]
fn theme_real_surface_goldens_match() {
    let dashboard = SvgDashboardWidgetPreset {
        theme: SvgTheme::neumorphic(),
        title: "Pipeline".into(),
        value: "84.2%".into(),
        delta: "+5.2%".into(),
        ..Default::default()
    }
    .to_document()
    .expect("neumorphic dashboard should render");
    let dashboard_markup =
        lower_document_markup(&dashboard).expect("neumorphic dashboard should lower");
    assert_golden("theme/dashboard_neumorphic.svg", &dashboard_markup);

    let glass_card = SvgCardPreset {
        theme: SvgTheme::glass(),
        title: "Glass Analytics".into(),
        body: "Layered gradients, edge gloss, and blur-friendly surfaces stay readable under the cobalt glass palette.".into(),
        ..Default::default()
    }
    .to_document()
    .expect("glass card should render");
    let glass_card_markup = lower_document_markup(&glass_card).expect("glass card should lower");
    assert_golden("theme/card_glass.svg", &glass_card_markup);

    let liquid_hero = SvgHeroIllustrationPreset {
        theme: SvgTheme::liquid(),
        title: "Liquid Motion".into(),
        subtitle: "Electric gradients, glowing orb geometry, and animated CTA surfaces should read clearly in the liquid theme.".into(),
        animated: false,
        ..Default::default()
    }
    .to_document()
    .expect("liquid hero should render");
    let liquid_hero_markup = lower_document_markup(&liquid_hero).expect("liquid hero should lower");
    assert_golden("theme/hero_liquid.svg", &liquid_hero_markup);

    let flatish_diagram = SvgDiagramPreset::subgraph_pipeline(SvgTheme::flatish(), 760.0, 280.0)
        .to_document()
        .expect("flatish diagram should render");
    let flatish_diagram_markup =
        lower_document_markup(&flatish_diagram).expect("flatish diagram should lower");
    assert_golden("theme/diagram_flatish.svg", &flatish_diagram_markup);

    let skeuo_card = SvgCardPreset {
        theme: SvgTheme::skeuomorphic(),
        title: "Ops Ledger".into(),
        body: "Warm material contrast, amber accents, and deeper drop shadows should hold together on the skeuomorphic surface.".into(),
        ..Default::default()
    }
    .to_document()
    .expect("skeuomorphic card should render");
    let skeuo_card_markup =
        lower_document_markup(&skeuo_card).expect("skeuomorphic card should lower");
    assert_golden("theme/card_skeuomorphic.svg", &skeuo_card_markup);
}
