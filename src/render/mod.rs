#![cfg(feature = "render")]

use std::sync::{Arc, OnceLock};

pub use resvg::usvg::fontdb::Database as SvgFontDatabase;

use crate::{
    SvgArtifact, SvgDocument, SvgDocumentWriteCfg, SvgError, SvgMarkup, SvgSourceName,
    lower_document,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SvgRenderColor {
    pub red: u8,
    pub green: u8,
    pub blue: u8,
    pub alpha: u8,
}

impl SvgRenderColor {
    #[must_use]
    pub const fn rgba(red: u8, green: u8, blue: u8, alpha: u8) -> Self {
        Self {
            red,
            green,
            blue,
            alpha,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SvgRenderCfg {
    pub scale: f32,
    pub background: Option<SvgRenderColor>,
}

impl SvgRenderCfg {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            scale: 1.0,
            background: None,
        }
    }

    #[must_use]
    pub fn with_scale(mut self, scale: f32) -> Self {
        self.scale = scale;
        self
    }

    #[must_use]
    pub const fn with_background(mut self, background: SvgRenderColor) -> Self {
        self.background = Some(background);
        self
    }
}

impl Default for SvgRenderCfg {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SvgRenderedImage {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

/// Rasterize independent artifacts in input order. Each item retains its own
/// result, including failures. The returned vector owns every RGBA buffer,
/// so callers should chunk large collections according to their memory budget.
#[cfg(feature = "parallel")]
#[must_use]
pub fn render_svg_artifacts(
    sources: &[SvgArtifact],
    cfg: SvgRenderCfg,
) -> Vec<Result<SvgRenderedImage, SvgError>> {
    use rayon::prelude::*;
    let render = |source: &SvgArtifact| render_svg_artifact(source, cfg);
    if sources.len() < 4 {
        sources.iter().map(render).collect()
    } else {
        sources.par_iter().map(render).collect()
    }
}

pub fn render_svg_artifact(
    source: &SvgArtifact,
    cfg: SvgRenderCfg,
) -> Result<SvgRenderedImage, SvgError> {
    render_svg_artifact_with_fonts(source, cfg, system_fonts())
}

/// Rasterizes using exactly the supplied fonts. Callers can load bundled font
/// bytes with [`SvgFontDatabase::load_font_data`] on hosts without system fonts.
pub fn render_svg_artifact_with_fonts(
    source: &SvgArtifact,
    cfg: SvgRenderCfg,
    fonts: Arc<SvgFontDatabase>,
) -> Result<SvgRenderedImage, SvgError> {
    let (pixmap, width, height) = render_pixmap(source, cfg, fonts)?;
    Ok(SvgRenderedImage {
        width,
        height,
        rgba: pixmap.data().to_vec(),
    })
}

pub fn render_svg_artifact_to_png(
    source: &SvgArtifact,
    cfg: SvgRenderCfg,
) -> Result<Vec<u8>, SvgError> {
    let (pixmap, _, _) = render_pixmap(source, cfg, system_fonts())?;
    pixmap
        .encode_png()
        .map_err(|_| SvgError::Render("png encode"))
}

pub fn render_svg_document(
    document: &SvgDocument,
    write_cfg: SvgDocumentWriteCfg,
    cfg: SvgRenderCfg,
) -> Result<SvgRenderedImage, SvgError> {
    render_svg_artifact(&artifact_from_document(document, write_cfg)?, cfg)
}

pub fn render_svg_document_to_png(
    document: &SvgDocument,
    write_cfg: SvgDocumentWriteCfg,
    cfg: SvgRenderCfg,
) -> Result<Vec<u8>, SvgError> {
    render_svg_artifact_to_png(&artifact_from_document(document, write_cfg)?, cfg)
}

fn system_fonts() -> Arc<SvgFontDatabase> {
    static FONTS: OnceLock<Arc<SvgFontDatabase>> = OnceLock::new();
    Arc::clone(FONTS.get_or_init(|| {
        let mut db = SvgFontDatabase::new();
        db.load_system_fonts();
        Arc::new(db)
    }))
}

fn render_pixmap(
    source: &SvgArtifact,
    cfg: SvgRenderCfg,
    fonts: Arc<SvgFontDatabase>,
) -> Result<(resvg::tiny_skia::Pixmap, u32, u32), SvgError> {
    let scale = validate_scale(cfg.scale)?;
    let explicit_size = source
        .size
        .map(|size| (size.width, size.height))
        .or_else(|| source.view_box.map(|vb| (vb.width, vb.height)))
        .map(|(w, h)| raster_size(w, h, scale))
        .transpose()?;
    let options = resvg::usvg::Options {
        fontdb: fonts,
        image_href_resolver: resvg::usvg::ImageHrefResolver {
            resolve_string: Box::new(|_, _| None),
            ..Default::default()
        },
        ..Default::default()
    };
    let tree = resvg::usvg::Tree::from_str(source.markup.as_str(), &options)
        .map_err(|_| SvgError::Render("resvg parse"))?;
    let (width, height) = match explicit_size {
        Some(size) => size,
        None => raster_size(tree.size().width(), tree.size().height(), scale)?,
    };
    let mut pixmap = resvg::tiny_skia::Pixmap::new(width, height)
        .ok_or(SvgError::Render("pixmap allocation"))?;
    if let Some(background) = cfg.background {
        pixmap.fill(resvg::tiny_skia::Color::from_rgba8(
            background.red,
            background.green,
            background.blue,
            background.alpha,
        ));
    }

    resvg::render(
        &tree,
        resvg::tiny_skia::Transform::from_scale(scale, scale),
        &mut pixmap.as_mut(),
    );
    Ok((pixmap, width, height))
}

fn artifact_from_document(
    document: &SvgDocument,
    write_cfg: SvgDocumentWriteCfg,
) -> Result<SvgArtifact, SvgError> {
    let lowered = lower_document(document, write_cfg)?;
    Ok(SvgArtifact::new(
        SvgSourceName::new("svg-document")?,
        SvgMarkup::new(lowered.markup)?,
        lowered.view_box,
        lowered.size,
    ))
}

fn raster_size(base_width: f32, base_height: f32, scale: f32) -> Result<(u32, u32), SvgError> {
    let width = scaled_dimension(base_width, scale)?;
    let height = scaled_dimension(base_height, scale)?;
    if u64::from(width) * u64::from(height) > 16_777_216 {
        return Err(SvgError::Render("raster exceeds 16 megapixels"));
    }
    Ok((width, height))
}

fn validate_scale(scale: f32) -> Result<f32, SvgError> {
    if scale.is_finite() && scale > 0.0 {
        Ok(scale)
    } else {
        Err(SvgError::Render("invalid render scale"))
    }
}

fn scaled_dimension(value: f32, scale: f32) -> Result<u32, SvgError> {
    let scaled = (value * scale).round();
    if !scaled.is_finite() || scaled < 1.0 || scaled > u32::MAX as f32 {
        return Err(SvgError::Render("invalid pixel size"));
    }
    Ok(scaled as u32)
}
