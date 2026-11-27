use std::{fs, path::PathBuf};

use rs_svg::{
    SvgButtonLink, SvgDocumentWriteCfg, SvgError, SvgHeroButtonAction, SvgHeroGalleryPreset,
    SvgHeroIllustrationPreset, SvgHeroLinkAction, SvgHeroStyle, lower_document,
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

fn lower_hero(preset: &SvgHeroIllustrationPreset) -> Result<String, SvgError> {
    let document = preset.to_document()?;
    Ok(lower_document(&document, SvgDocumentWriteCfg::default())?.markup)
}

fn lower_gallery(preset: &SvgHeroGalleryPreset) -> Result<String, SvgError> {
    let document = preset.to_document()?;
    Ok(lower_document(&document, SvgDocumentWriteCfg::default())?.markup)
}

#[test]
fn hero_surface_lowers_with_expected_parts() {
    let hero = SvgHeroIllustrationPreset::default();
    let svg = lower_hero(&hero).expect("hero should lower");

    assert!(svg.starts_with("<svg "));
    assert!(svg.contains("Pure SVG UI"));
    assert!(svg.contains("Build components"));
    assert!(svg.contains("hero-orb"));
    assert!(svg.contains("hero-subtitle"));
    assert!(svg.contains("animateTransform"));
}

#[test]
fn hero_default_golden_matches() {
    let hero = SvgHeroIllustrationPreset::default();
    let svg = lower_hero(&hero).expect("default hero should lower");
    assert_golden("hero/default.svg", &svg);
}

#[test]
fn hero_split_panel_golden_matches() {
    let hero = SvgHeroIllustrationPreset::default().with_style(SvgHeroStyle::SplitPanel);
    let svg = lower_hero(&hero).expect("split panel hero should lower");
    assert_golden("hero/split_panel.svg", &svg);
}

#[test]
fn hero_center_stage_golden_matches() {
    let hero = SvgHeroIllustrationPreset::default().with_style(SvgHeroStyle::CenterStage);
    let svg = lower_hero(&hero).expect("center stage hero should lower");
    assert_golden("hero/center_stage.svg", &svg);
}

#[test]
fn hero_editorial_golden_matches() {
    let hero = SvgHeroIllustrationPreset::default().with_style(SvgHeroStyle::Editorial);
    let svg = lower_hero(&hero).expect("editorial hero should lower");
    assert_golden("hero/editorial.svg", &svg);
}

#[test]
fn hero_static_golden_matches() {
    let hero = SvgHeroIllustrationPreset {
        animated: false,
        ..SvgHeroIllustrationPreset::default()
    };
    let svg = lower_hero(&hero).expect("static hero should lower");
    assert_golden("hero/static.svg", &svg);
}

#[test]
fn hero_cta_links_lower_with_anchor_markup() {
    let hero = SvgHeroIllustrationPreset::default()
        .with_primary_action(SvgHeroButtonAction::new("Launch docs").with_link(
            SvgButtonLink::external("https://example.com/docs").with_title("Open the docs"),
        ))
        .with_secondary_action(Some(SvgHeroLinkAction::external(
            "GitHub",
            "https://github.com/codixor/rust-misc",
        )));
    let svg = lower_hero(&hero).expect("linked hero should lower");

    assert!(svg.contains("<a "));
    assert!(svg.contains("href=\"https://example.com/docs\""));
    assert!(svg.contains("target=\"_blank\""));
    assert!(svg.contains("rel=\"noopener noreferrer\""));
    assert!(svg.contains("title=\"Open the docs\""));
    assert!(svg.contains("href=\"https://github.com/codixor/rust-misc\""));
}

#[test]
fn hero_gallery_golden_matches() {
    let gallery = SvgHeroGalleryPreset::default();
    let svg = lower_gallery(&gallery).expect("hero gallery should lower");
    assert_golden("hero/gallery.svg", &svg);
}

#[test]
fn hero_gallery_lists_known_styles() {
    let gallery = SvgHeroGalleryPreset::default();
    let svg = lower_gallery(&gallery).expect("hero gallery should lower");

    assert!(svg.contains("Hero gallery"));
    assert!(svg.contains("Spotlight"));
    assert!(svg.contains("Split panel"));
    assert!(svg.contains("Center stage"));
    assert!(svg.contains("Editorial"));
}
