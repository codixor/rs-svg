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
    assert!(image.rgba.iter().any(|channel| *channel != 0));

    let png = render_svg_document_to_png(
        &document,
        SvgDocumentWriteCfg::default(),
        SvgRenderCfg::new().with_scale(1.0),
    )
    .expect("diagram should encode to png");

    assert!(png.starts_with(&[137, 80, 78, 71, 13, 10, 26, 10]));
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
