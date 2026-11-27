use thiserror::Error;

#[derive(Clone, Debug, Error, Eq, PartialEq)]
pub enum SvgError {
    #[error("svg source name must not be empty")]
    EmptySourceName,
    #[error("svg markup must not be empty")]
    EmptyMarkup,
    #[error("svg root element is missing")]
    MissingSvgRoot,
    #[error("svg path data must not be empty")]
    EmptyPathData,
    #[error("svg path set must not be empty")]
    EmptyPathSet,
    #[error("svg path syntax is invalid near byte {0}")]
    InvalidPathSyntax(usize),
    #[error("svg path number parse failed near byte {0}")]
    InvalidPathNumber(usize),
    #[error("svg transform syntax is invalid near byte {0}")]
    InvalidTransformSyntax(usize),
    #[error("svg attribute `{0}` is invalid")]
    InvalidAttribute(&'static str),
    #[error("svg size must be finite and greater than zero")]
    InvalidSize,
    #[error("svg view box must be finite and greater than zero")]
    InvalidViewBox,
    #[error("svg morph source and target path counts must match: {from} != {to}")]
    MorphPathCountMismatch { from: usize, to: usize },
    #[error("svg morph path at index {0} has insufficient geometry")]
    MorphInsufficientGeometry(usize),
    #[error("svg preset is invalid: {0}")]
    InvalidPreset(&'static str),
    #[error("svg rendering failed: {0}")]
    Render(&'static str),
    #[error("mermaid syntax is invalid: {0}")]
    InvalidMermaid(&'static str),
    #[error("mermaid syntax is unsupported: {0}")]
    UnsupportedMermaid(&'static str),
    #[error("optional svg interop failed")]
    Interop,
}
