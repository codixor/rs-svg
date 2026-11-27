use crate::{SvgError, SvgSize, SvgViewBox};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SvgSourceName(String);

impl SvgSourceName {
    pub fn new(value: impl AsRef<str>) -> Result<Self, SvgError> {
        let value = value.as_ref().trim();
        if value.is_empty() {
            Err(SvgError::EmptySourceName)
        } else {
            Ok(Self(value.to_string()))
        }
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SvgMarkup(String);

impl SvgMarkup {
    pub fn new(value: impl AsRef<str>) -> Result<Self, SvgError> {
        let value = value.as_ref().trim();
        if value.is_empty() {
            Err(SvgError::EmptyMarkup)
        } else {
            Ok(Self(value.to_string()))
        }
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgArtifact {
    pub source_name: SvgSourceName,
    pub markup: SvgMarkup,
    pub view_box: Option<SvgViewBox>,
    pub size: Option<SvgSize>,
}

impl SvgArtifact {
    #[must_use]
    pub fn new(
        source_name: SvgSourceName,
        markup: SvgMarkup,
        view_box: Option<SvgViewBox>,
        size: Option<SvgSize>,
    ) -> Self {
        Self {
            source_name,
            markup,
            view_box,
            size,
        }
    }
}
