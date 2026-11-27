use super::core::*;
use super::helpers::*;
use crate::{SvgComponentState, SvgTheme};
use crate::{SvgDocumentNode, SvgError, SvgGroupNode, SvgPathArtifact, SvgTextAnchor, SvgTextNode};

#[derive(Clone, Debug, PartialEq)]
pub struct SvgBadgePreset {
    pub text: String,
    pub theme: SvgTheme,
    pub state: SvgComponentState,
    pub width: f32,
    pub height: f32,
}

impl Default for SvgBadgePreset {
    fn default() -> Self {
        Self {
            text: "New".to_string(),
            theme: SvgTheme::flatish(),
            state: SvgComponentState::Default,
            width: 88.0,
            height: 30.0,
        }
    }
}

impl SvgBadgePreset {
    pub fn to_node(&self) -> Result<SvgDocumentNode, SvgError> {
        let rect = SvgRect::new(0.0, 0.0, self.width, self.height);
        let path = SvgPathArtifact::new(None, rounded_rect_path(rect, self.height * 0.5)?, true)
            .with_attr("fill", self.theme.accent_for_state(self.state))
            .with_attr(
                "opacity",
                if self.state == SvgComponentState::Disabled {
                    "0.45"
                } else {
                    "1"
                },
            );
        let label = SvgTextNode::new(self.width * 0.5, self.height * 0.62, self.text.clone())
            .with_anchor(SvgTextAnchor::Middle)
            .with_style(
                SvgTextMetrics::caption(&self.theme)
                    .to_style()
                    .with_attr("fill", "#ffffff")
                    .with_attr("font-weight", "700"),
            );
        Ok(SvgDocumentNode::Group(SvgGroupNode::new(vec![
            SvgDocumentNode::Path(path),
            SvgDocumentNode::Text(label),
        ])))
    }
}
