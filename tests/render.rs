#![cfg(feature = "render")]

use rs_svg::{
    SvgDiagramPreset, SvgDocumentWriteCfg, SvgRenderCfg, SvgRenderColor, SvgTheme,
    render_svg_document, render_svg_document_to_png,
};

#[test]
fn render_feature_rasterizes_diagram_documents() {
    let document = SvgDiagramPreset::sequence(SvgTheme::flatish(), 520.0, 190.0)
        .to_document()
        .expect("diagram document should render");

    let image = render_svg_document(
        &document,
        SvgDocumentWriteCfg::default(),
        SvgRenderCfg::new()
            .with_scale(2.0)
            .with_background(SvgRenderColor::rgba(255, 255, 255, 255)),
    )
    .expect("diagram should rasterize");

    assert_eq!(image.width, 1040);
    assert_eq!(image.height, 380);
    assert!(
        image
            .rgba
            .as_chunks::<4>()
            .0
            .iter()
            .any(|pixel| pixel[..3] != [255; 3])
    );

    let png = render_svg_document_to_png(
        &document,
        SvgDocumentWriteCfg::default(),
        SvgRenderCfg::new().with_scale(1.0),
    )
    .expect("diagram should encode to png");

    assert!(png.starts_with(&[137, 80, 78, 71, 13, 10, 26, 10]));
}

#[test]
fn text_only_svg_draws_glyphs_using_supplied_font_and_intrinsic_size() {
    use rs_svg::{
        SvgArtifact, SvgFontDatabase, SvgMarkup, SvgSourceName, render_svg_artifact_with_fonts,
    };
    use std::sync::Arc;

    // Original single-glyph test font. Its X is a 500 × 700 unit rectangle.
    let mut fonts = SvgFontDatabase::new();
    fonts.load_font_data(include_bytes!("fixtures/text-test.ttf").to_vec());
    let svg = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="18"><text x="2" y="15" font-family="RS SVG Test" font-size="16">X</text></svg>"#;
    let source = SvgArtifact::new(
        SvgSourceName::new("text").unwrap(),
        SvgMarkup::new(svg).unwrap(),
        None,
        None,
    );
    let image = render_svg_artifact_with_fonts(
        &source,
        SvgRenderCfg::new().with_scale(2.0),
        Arc::new(fonts),
    )
    .unwrap();
    assert_eq!((image.width, image.height), (48, 36));
    let center = (15 * 48 + 10) * 4;
    assert_eq!(&image.rgba[center..center + 4], &[0, 0, 0, 255]);
    assert_eq!(&image.rgba[..4], &[0, 0, 0, 0]);
}

#[test]
fn raster_budget_is_enforced_before_allocating_pixels() {
    let doc = SvgDiagramPreset::sequence(SvgTheme::flatish(), 520.0, 190.0)
        .to_document()
        .unwrap();
    let err = render_svg_document(
        &doc,
        SvgDocumentWriteCfg::default(),
        SvgRenderCfg::new().with_scale(50.0),
    )
    .unwrap_err();
    assert!(matches!(
        err,
        rs_svg::SvgError::Render("raster exceeds 16 megapixels")
    ));
}

#[test]
#[cfg(feature = "parallel")]
fn batch_rasterization_keeps_pixels_and_parse_errors_in_place() {
    use rs_svg::{
        SvgArtifact, SvgMarkup, SvgSourceName, render_svg_artifact, render_svg_artifacts,
    };
    let items: Vec<_> = [
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="3" height="5"><rect width="3" height="5" fill="blue"/></svg>"#,
        "<invalid",
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="7" height="1"/>"#,
    ].into_iter().cycle().take(17).map(|svg| SvgArtifact::new(
        SvgSourceName::new("batch.svg").expect("name"),
        SvgMarkup::new(svg).expect("nonempty"), None, None
    )).collect();
    let cfg = SvgRenderCfg::new().with_scale(2.0);
    let results: Vec<_> = items.iter().map(|x| render_svg_artifact(x, cfg)).collect();
    assert!(results[0].is_ok() && results[1].is_err() && results[2].is_ok());
    for n in [0, 1, 3, 4, 17] {
        assert_eq!(render_svg_artifacts(&items[..n], cfg), results[..n]);
    }
}

#[test]
fn rendering_preserves_premultiplied_translucent_and_opaque_pixels() {
    use rs_svg::{SvgArtifact, SvgMarkup, SvgSourceName, render_svg_artifact};
    let source=SvgArtifact::new(SvgSourceName::new("alpha.svg").unwrap(),
        SvgMarkup::new(r#"<svg xmlns="http://www.w3.org/2000/svg" width="3" height="1"><rect width="1" height="1" fill="red" fill-opacity=".5"/><rect x="1" width="1" height="1" fill="blue"/></svg>"#).unwrap(),None,None);
    let image = render_svg_artifact(&source, SvgRenderCfg::new()).unwrap();
    assert_eq!(image.rgba, [128, 0, 0, 128, 0, 0, 255, 255, 0, 0, 0, 0]);
    #[cfg(feature = "parallel")]
    for output in rs_svg::render_svg_artifacts(&vec![source; 4], SvgRenderCfg::new()) {
        assert_eq!(output.unwrap(), image);
    }
}
