mod document;

use std::io::Write;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use flate2::Compression;
use flate2::write::GzEncoder;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SvgCompressionCfg {
    pub remove_comments: bool,
    pub collapse_intertag_whitespace: bool,
}

impl SvgCompressionCfg {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            remove_comments: true,
            collapse_intertag_whitespace: true,
        }
    }

    #[must_use]
    pub const fn with_comments(mut self, remove_comments: bool) -> Self {
        self.remove_comments = remove_comments;
        self
    }

    #[must_use]
    pub const fn with_intertag_whitespace(mut self, collapse_intertag_whitespace: bool) -> Self {
        self.collapse_intertag_whitespace = collapse_intertag_whitespace;
        self
    }
}

impl Default for SvgCompressionCfg {
    fn default() -> Self {
        Self::new()
    }
}

#[must_use]
/// Removes XML comments and structural indentation according to `cfg`. If the
/// input cannot be parsed as a standalone XML document, returns it unchanged.
pub fn minify_svg(markup: &str, cfg: SvgCompressionCfg) -> String {
    if !cfg.remove_comments && !cfg.collapse_intertag_whitespace {
        return markup.to_owned();
    }
    let trimmed = markup.trim_matches([' ', '\n', '\r', '\t']);
    let Ok(document) = roxmltree::Document::parse(trimmed) else {
        return markup.to_owned();
    };
    let mut out = String::with_capacity(trimmed.len());
    let mut copied = 0;
    let mut preserve_until = 0;
    for node in document.descendants().skip(1) {
        let span = node.range();
        if cfg.collapse_intertag_whitespace && node.is_element() && span.start >= preserve_until {
            // Only discard indentation inside known SVG containers. Mixed text, foreign
            // content, and descendants of xml:space="preserve" keep their original bytes.
            let tag = node.tag_name();
            if !matches!(tag.namespace(), None | Some("http://www.w3.org/2000/svg"))
                || !matches!(
                    tag.name(),
                    "svg"
                        | "g"
                        | "defs"
                        | "symbol"
                        | "marker"
                        | "mask"
                        | "clipPath"
                        | "pattern"
                        | "linearGradient"
                        | "radialGradient"
                        | "filter"
                        | "switch"
                )
                || node.attribute((roxmltree::NS_XML_URI, "space")) == Some("preserve")
            {
                preserve_until = span.end;
            }
        }
        let indentation = cfg.collapse_intertag_whitespace
            && node.is_text()
            && span.start >= preserve_until
            && trimmed[span.clone()]
                .bytes()
                .all(|b| b.is_ascii_whitespace());
        if indentation || (cfg.remove_comments && node.is_comment()) {
            out.push_str(&trimmed[copied..span.start]);
            copied = span.end;
        }
    }
    out.push_str(&trimmed[copied..]);
    out
}

#[must_use]
pub fn svg_base64(markup: &str) -> String {
    encode_bytes_base64(markup.as_bytes())
}

#[must_use]
pub fn svg_data_uri_base64(markup: &str) -> String {
    let encoded = svg_base64(markup);
    format!("data:image/svg+xml;base64,{encoded}")
}

pub fn svgz_bytes(markup: &str) -> std::io::Result<Vec<u8>> {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::best());
    encoder.write_all(markup.as_bytes())?;
    encoder.finish()
}

pub fn svgz_base64(markup: &str) -> std::io::Result<String> {
    Ok(encode_bytes_base64(&svgz_bytes(markup)?))
}

pub fn svgz_data_uri_base64(markup: &str) -> std::io::Result<String> {
    Ok(format!(
        "data:image/svg+xml;base64,{}",
        svgz_base64(markup)?
    ))
}

pub(crate) use document::write_document;
pub use document::{LoweredSvgDocumentArtifact, SvgDocumentWriteCfg, lower_document};

fn encode_bytes_base64(bytes: &[u8]) -> String {
    let output_len = bytes.len().div_ceil(3) * 4;
    let mut output = vec![0_u8; output_len];
    let Ok(written) = STANDARD.encode_slice(bytes, &mut output) else {
        return String::new();
    };
    output.truncate(written);
    output.into_iter().map(char::from).collect()
}
