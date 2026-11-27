use crate::{ParsedSvgArtifact, SvgArtifact, SvgBounds, SvgPathSet, SvgPoint, SvgSize, SvgViewBox};

#[derive(Clone, Debug, PartialEq)]
pub struct NormalizedSvgArtifact {
    pub source: SvgArtifact,
    pub normalized_view_box: Option<SvgViewBox>,
    pub bounds: Option<SvgBounds>,
    pub paths: SvgPathSet,
}

impl NormalizedSvgArtifact {
    #[must_use]
    pub fn new(
        source: SvgArtifact,
        normalized_view_box: Option<SvgViewBox>,
        bounds: Option<SvgBounds>,
        paths: SvgPathSet,
    ) -> Self {
        Self {
            source,
            normalized_view_box,
            bounds,
            paths,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SvgNormalizeCfg {
    pub target_view_box: Option<SvgViewBox>,
    pub target_size: Option<SvgSize>,
    pub synthesize_bounds: bool,
}

impl SvgNormalizeCfg {
    #[must_use]
    pub fn new() -> Self {
        Self {
            target_view_box: None,
            target_size: None,
            synthesize_bounds: true,
        }
    }

    #[must_use]
    pub fn with_target_view_box(mut self, target_view_box: SvgViewBox) -> Self {
        self.target_view_box = Some(target_view_box);
        self
    }

    #[must_use]
    pub fn with_target_size(mut self, target_size: SvgSize) -> Self {
        self.target_size = Some(target_size);
        self
    }

    #[must_use]
    pub fn with_synthesized_bounds(mut self, synthesize_bounds: bool) -> Self {
        self.synthesize_bounds = synthesize_bounds;
        self
    }
}

impl Default for SvgNormalizeCfg {
    fn default() -> Self {
        Self::new()
    }
}

pub fn normalize_svg(parsed: ParsedSvgArtifact, cfg: SvgNormalizeCfg) -> NormalizedSvgArtifact {
    let normalized_view_box = cfg
        .target_view_box
        .or(parsed.resolved_view_box)
        .or_else(|| view_box_from_size(parsed.resolved_size));
    let bounds = if cfg.synthesize_bounds {
        normalized_view_box.map(bounds_from_view_box)
    } else {
        None
    };

    let source = SvgArtifact::new(
        parsed.source.source_name.clone(),
        parsed.source.markup.clone(),
        normalized_view_box.or(parsed.source.view_box),
        cfg.target_size
            .or(parsed.resolved_size)
            .or(parsed.source.size),
    );

    NormalizedSvgArtifact::new(source, normalized_view_box, bounds, parsed.paths)
}

fn view_box_from_size(size: Option<SvgSize>) -> Option<SvgViewBox> {
    let size = size?;
    SvgViewBox::new(0.0, 0.0, size.width, size.height).ok()
}

fn bounds_from_view_box(view_box: SvgViewBox) -> SvgBounds {
    SvgBounds {
        min: SvgPoint::new(view_box.x, view_box.y),
        max: SvgPoint::new(view_box.x + view_box.width, view_box.y + view_box.height),
    }
}
