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
pub fn minify_svg(markup: &str, cfg: SvgCompressionCfg) -> String {
    let mut out = String::with_capacity(markup.len());
    let bytes = markup.as_bytes();
    let mut i = 0usize;
    let mut quote: Option<u8> = None;

    while i < bytes.len() {
        let byte = bytes[i];

        if let Some(active_quote) = quote {
            out.push(byte as char);
            if byte == active_quote {
                quote = None;
            }
            i += 1;
            continue;
        }

        if matches!(byte, b'"' | b'\'') {
            quote = Some(byte);
            out.push(byte as char);
            i += 1;
            continue;
        }

        if cfg.remove_comments && bytes[i..].starts_with(b"<!--") {
            if let Some(end) = markup[i + 4..].find("-->") {
                i += 4 + end + 3;
                continue;
            }
        }

        if cfg.collapse_intertag_whitespace && byte == b'>' {
            out.push('>');
            i += 1;
            let start = i;
            while i < bytes.len() && (bytes[i] as char).is_ascii_whitespace() {
                i += 1;
            }
            if i < bytes.len() && bytes[i] == b'<' {
                continue;
            }
            if i > start {
                out.push(' ');
            }
            continue;
        }

        out.push(byte as char);
        i += 1;
    }

    out.trim().to_string()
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
