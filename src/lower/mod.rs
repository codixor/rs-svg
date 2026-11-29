use crate::export::{SvgCompressionCfg, minify_svg};
use crate::ops::SvgPathWriteCfg;
use crate::{
    SvgAffine, SvgBounds, SvgDocument, SvgDocumentNode, SvgDocumentWriteCfg, SvgError,
    SvgMorphFrame, SvgPathSet, SvgSize, SvgViewBox, parse_path_commands, parse_transform_list,
    path_bounds, rewrite_path_data, transform_commands,
};

#[derive(Clone, Debug, PartialEq)]
pub struct LoweredSvgArtifact {
    pub markup: String,
    pub view_box: Option<SvgViewBox>,
    pub bounds: Option<SvgBounds>,
    pub paths: SvgPathSet,
}

impl LoweredSvgArtifact {
    #[must_use]
    pub fn new(
        markup: impl Into<String>,
        view_box: Option<SvgViewBox>,
        bounds: Option<SvgBounds>,
        paths: SvgPathSet,
    ) -> Self {
        Self {
            markup: markup.into(),
            view_box,
            bounds,
            paths,
        }
    }

    #[must_use]
    pub fn minified_markup(&self) -> String {
        minify_svg(&self.markup, SvgCompressionCfg::default())
    }

    #[must_use]
    pub fn base64(&self) -> String {
        crate::svg_base64(&self.markup)
    }

    #[must_use]
    pub fn data_uri_base64(&self) -> String {
        crate::svg_data_uri_base64(&self.markup)
    }

    pub fn svgz_base64(&self) -> std::io::Result<String> {
        crate::svgz_base64(&self.markup)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SvgLowerCfg {
    pub view_box: Option<SvgViewBox>,
    pub size: Option<SvgSize>,
    pub synthesize_view_box: bool,
    pub include_xmlns: bool,
    pub rewrite_path_data: bool,
    pub flatten_transforms: bool,
    pub path_write: SvgPathWriteCfg,
    pub minify: bool,
}

impl SvgLowerCfg {
    #[must_use]
    pub fn new() -> Self {
        Self {
            view_box: None,
            size: None,
            synthesize_view_box: true,
            include_xmlns: true,
            rewrite_path_data: false,
            flatten_transforms: false,
            path_write: SvgPathWriteCfg::new(),
            minify: false,
        }
    }

    #[must_use]
    pub fn with_view_box(mut self, view_box: SvgViewBox) -> Self {
        self.view_box = Some(view_box);
        self
    }

    #[must_use]
    pub fn with_size(mut self, size: SvgSize) -> Self {
        self.size = Some(size);
        self
    }

    #[must_use]
    pub fn with_synthesized_view_box(mut self, synthesize_view_box: bool) -> Self {
        self.synthesize_view_box = synthesize_view_box;
        self
    }

    #[must_use]
    pub fn with_xmlns(mut self, include_xmlns: bool) -> Self {
        self.include_xmlns = include_xmlns;
        self
    }

    #[must_use]
    pub fn with_rewritten_path_data(mut self, rewrite_path_data: bool) -> Self {
        self.rewrite_path_data = rewrite_path_data;
        self
    }

    #[must_use]
    pub fn with_flattened_transforms(mut self, flatten_transforms: bool) -> Self {
        self.flatten_transforms = flatten_transforms;
        self
    }

    #[must_use]
    pub fn with_path_write(mut self, path_write: SvgPathWriteCfg) -> Self {
        self.path_write = path_write;
        self
    }

    #[must_use]
    pub fn with_minify(mut self, minify: bool) -> Self {
        self.minify = minify;
        self
    }
}

impl Default for SvgLowerCfg {
    fn default() -> Self {
        Self::new()
    }
}

pub fn lower_path_set_document(
    paths: &SvgPathSet,
    cfg: SvgLowerCfg,
) -> Result<SvgDocument, SvgError> {
    let bounds = bounds_for_path_set(paths, cfg)?;
    lower_path_set_document_inner(paths, bounds, cfg)
}

pub fn lower_morph_frame_document(
    frame: &SvgMorphFrame,
    cfg: SvgLowerCfg,
) -> Result<SvgDocument, SvgError> {
    let bounds = bounds_for_frame(frame, cfg)?;
    lower_path_set_document_inner(&frame.paths, bounds, cfg)
}

pub fn lower_path_set(
    paths: &SvgPathSet,
    cfg: SvgLowerCfg,
) -> Result<LoweredSvgArtifact, SvgError> {
    let bounds = bounds_for_path_set(paths, cfg)?;
    lower_path_set_inner(paths, bounds, cfg)
}

pub fn lower_morph_frame(
    frame: &SvgMorphFrame,
    cfg: SvgLowerCfg,
) -> Result<LoweredSvgArtifact, SvgError> {
    let bounds = bounds_for_frame(frame, cfg)?;
    lower_path_set_inner(&frame.paths, bounds, cfg)
}

fn lower_path_set_inner(
    paths: &SvgPathSet,
    bounds: Option<SvgBounds>,
    cfg: SvgLowerCfg,
) -> Result<LoweredSvgArtifact, SvgError> {
    let document = lower_path_set_document_inner(paths, bounds, cfg)?;
    let view_box = document.view_box;
    let mut markup =
        crate::export::write_document(&document, document_write_cfg(cfg), false)?.markup;

    if cfg.minify {
        markup = minify_svg(&markup, SvgCompressionCfg::default());
    }

    Ok(LoweredSvgArtifact::new(
        markup,
        view_box,
        bounds,
        paths.clone(),
    ))
}

fn lower_path_set_document_inner(
    paths: &SvgPathSet,
    bounds: Option<SvgBounds>,
    cfg: SvgLowerCfg,
) -> Result<SvgDocument, SvgError> {
    let view_box = cfg.view_box.or_else(|| {
        cfg.synthesize_view_box
            .then_some(bounds)
            .flatten()
            .and_then(|bounds| view_box_from_bounds(bounds, cfg.path_write.precision))
    });
    let rewritten_paths = rewrite_paths_for_lowering(paths, cfg)?;
    let mut document = SvgDocument::new();
    document.include_xmlns = cfg.include_xmlns;
    if let Some(view_box) = view_box {
        document = document.with_view_box(view_box);
    }
    if let Some(size) = cfg.size {
        document = document.with_size(size);
    }
    for path in rewritten_paths.as_slice() {
        document = document.with_node(SvgDocumentNode::Path(path.clone()));
    }
    Ok(document)
}

fn rewrite_paths_for_lowering(
    paths: &SvgPathSet,
    cfg: SvgLowerCfg,
) -> Result<SvgPathSet, SvgError> {
    let mut rewritten = Vec::with_capacity(paths.len());
    for path in paths.as_slice() {
        let mut next = path.clone();
        let mut data = next.data.clone();
        if cfg.flatten_transforms
            && let Some(raw) = next.meta.transform.as_deref()
        {
            let affine = parse_transform_list(raw)?.to_affine();
            data = crate::transform_path_data(&data, affine, cfg.path_write)?;
            next.meta.transform = None;
        }
        if cfg.rewrite_path_data || cfg.flatten_transforms {
            data = rewrite_path_data(&data, cfg.path_write)?;
        }
        next.data = data;
        rewritten.push(next);
    }
    SvgPathSet::new(rewritten)
}

fn document_write_cfg(cfg: SvgLowerCfg) -> SvgDocumentWriteCfg {
    SvgDocumentWriteCfg::new()
        .with_path_write(cfg.path_write)
        .with_flattened_transforms(false)
        .with_minify(false)
}

fn bounds_for_path_set(
    paths: &SvgPathSet,
    cfg: SvgLowerCfg,
) -> Result<Option<SvgBounds>, SvgError> {
    let mut all_points = Vec::new();
    for path in paths.as_slice() {
        let mut commands = parse_path_commands(&path.data)?;
        let affine = path.meta.parsed_transform()?.map(|list| list.to_affine());
        if let Some(transform) = affine {
            commands = transform_commands(&commands, transform);
        }
        let Some(mut bounds) = path_bounds(&commands, 16) else {
            continue;
        };
        if path
            .meta
            .presentation_value("stroke")
            .is_some_and(|paint| paint != "none")
        {
            let width = path
                .meta
                .presentation_value("stroke-width")
                .and_then(|width| crate::parse::resolve_length(width, "stroke-width", None).ok())
                .filter(|width| width.is_finite() && *width >= 0.0)
                .unwrap_or(1.0);
            let stroke_transform = if cfg.flatten_transforms
                || path.meta.presentation_value("vector-effect") == Some("non-scaling-stroke")
            {
                SvgAffine::identity()
            } else {
                affine.unwrap_or_else(SvgAffine::identity)
            };
            let dx = 0.5 * width * stroke_transform.a.hypot(stroke_transform.c);
            let dy = 0.5 * width * stroke_transform.b.hypot(stroke_transform.d);
            bounds.min.x -= dx;
            bounds.max.x += dx;
            bounds.min.y -= dy;
            bounds.max.y += dy;
        }
        all_points.push(bounds.min);
        all_points.push(bounds.max);
    }
    Ok(SvgBounds::from_points(&all_points))
}

fn bounds_for_frame(
    frame: &SvgMorphFrame,
    cfg: SvgLowerCfg,
) -> Result<Option<SvgBounds>, SvgError> {
    if cfg.flatten_transforms
        || frame.bounds.is_none()
        || frame.paths.as_slice().iter().any(|path| {
            path.meta.transform.is_some() || path.meta.presentation_value("stroke").is_some()
        })
    {
        bounds_for_path_set(&frame.paths, cfg)
    } else {
        Ok(frame.bounds)
    }
}

fn view_box_from_bounds(bounds: SvgBounds, precision: usize) -> Option<SvgViewBox> {
    // Even at precision zero, both dimensions must serialize to a positive number.
    let quantum = 10.0_f32.powi(-(precision.min(38) as i32));
    let width = bounds.width().max(quantum);
    let height = bounds.height().max(quantum);
    SvgViewBox::new(
        bounds.min.x - (width - bounds.width()) * 0.5,
        bounds.min.y - (height - bounds.height()) * 0.5,
        width,
        height,
    )
    .ok()
}
