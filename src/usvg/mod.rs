#![cfg(feature = "usvg-adapter")]

use crate::{ParsedSvgArtifact, SvgArtifact, SvgError, SvgMarkup, SvgParseCfg, parse_svg};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SvgUsvgWriteCfg {
    pub coordinates_precision: u8,
    pub transforms_precision: u8,
    pub preserve_text: bool,
}

impl SvgUsvgWriteCfg {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            coordinates_precision: 6,
            transforms_precision: 6,
            preserve_text: false,
        }
    }
}

impl Default for SvgUsvgWriteCfg {
    fn default() -> Self {
        Self::new()
    }
}

pub fn parse_svg_with_usvg(
    source: SvgArtifact,
    parse_cfg: SvgParseCfg,
    write_cfg: SvgUsvgWriteCfg,
) -> Result<ParsedSvgArtifact, SvgError> {
    let options = usvg::Options {
        image_href_resolver: usvg::ImageHrefResolver {
            resolve_string: Box::new(|_, _| None),
            ..Default::default()
        },
        ..Default::default()
    };
    let tree =
        usvg::Tree::from_str(source.markup.as_str(), &options).map_err(|_| SvgError::Interop)?;
    let markup = tree.to_string(&usvg::WriteOptions {
        coordinates_precision: write_cfg.coordinates_precision,
        transforms_precision: write_cfg.transforms_precision,
        preserve_text: write_cfg.preserve_text,
        ..usvg::WriteOptions::default()
    });

    parse_svg(
        SvgArtifact::new(
            source.source_name,
            SvgMarkup::new(markup).map_err(|_| SvgError::Interop)?,
            source.view_box,
            source.size,
        ),
        parse_cfg,
    )
}
