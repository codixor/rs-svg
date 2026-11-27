use super::core::*;
use super::helpers::*;
use crate::{SvgComponentState, SvgTheme};
use crate::{SvgDocumentNode, SvgError, SvgGroupNode, SvgPathArtifact, SvgTextAnchor, SvgTextNode};

#[derive(Clone, Debug, PartialEq)]
pub struct SvgChipPreset {
    pub text: String,
    pub theme: SvgTheme,
    pub state: SvgComponentState,
    pub selected: bool,
    pub width: f32,
    pub height: f32,
}

impl Default for SvgChipPreset {
    fn default() -> Self {
        Self {
            text: "Filters".to_string(),
            theme: SvgTheme::flatish(),
            state: SvgComponentState::Default,
            selected: false,
            width: 120.0,
            height: 36.0,
        }
    }
}

impl SvgChipPreset {
    pub fn to_node(&self) -> Result<SvgDocumentNode, SvgError> {
        let bg = if self.selected {
            self.theme.accent_for_state(SvgComponentState::Selected)
        } else {
            self.theme.surface_fill(self.state)
        };
        let fg = if self.selected {
            "#ffffff".to_string()
        } else {
            self.theme.text_for_state(self.state)
        };
        let surface = SvgPathArtifact::new(
            None,
            rounded_rect_path(
                SvgRect::new(0.0, 0.0, self.width, self.height),
                self.height * 0.5,
            )?,
            true,
        )
        .with_attr("fill", bg)
        .with_attr("stroke", self.theme.tokens.border.clone())
        .with_attr("stroke-width", "1");
        let text = SvgTextNode::new(self.width * 0.5, self.height * 0.6, self.text.clone())
            .with_anchor(SvgTextAnchor::Middle)
            .with_style(
                SvgTextMetrics::body(&self.theme)
                    .to_style()
                    .with_attr("font-size", "13")
                    .with_attr("font-weight", "600")
                    .with_attr("fill", fg),
            );
        Ok(SvgDocumentNode::Group(SvgGroupNode::new(vec![
            SvgDocumentNode::Path(surface),
            SvgDocumentNode::Text(text),
        ])))
    }
}
