use super::core::*;
use super::helpers::*;
use crate::{SvgComponentState, SvgTheme};
use crate::{SvgDocument, SvgDocumentNode, SvgError, SvgPathArtifact, SvgTextNode};

#[derive(Clone, Debug, PartialEq)]
pub struct SvgInputShellPreset {
    pub placeholder: String,
    pub theme: SvgTheme,
    pub state: SvgComponentState,
    pub width: f32,
    pub height: f32,
}

impl Default for SvgInputShellPreset {
    fn default() -> Self {
        Self {
            placeholder: "Search dashboards".to_string(),
            theme: SvgTheme::flatish(),
            state: SvgComponentState::Focused,
            width: 320.0,
            height: 56.0,
        }
    }
}

impl SvgInputShellPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let border = if self.state == SvgComponentState::Focused {
            self.theme.accent_for_state(self.state)
        } else {
            self.theme.tokens.border.clone()
        };
        let surface = SvgPathArtifact::new(
            None,
            rounded_rect_path(
                SvgRect::new(8.0, 8.0, self.width - 16.0, self.height - 16.0),
                18.0,
            )?,
            true,
        )
        .with_attr("fill", self.theme.tokens.surface.clone())
        .with_attr("stroke", border)
        .with_attr(
            "stroke-width",
            if self.state == SvgComponentState::Focused {
                "2"
            } else {
                "1"
            },
        );
        let text = SvgTextNode::new(26.0, self.height * 0.6, self.placeholder.clone()).with_style(
            SvgTextMetrics::body(&self.theme)
                .to_style()
                .with_attr("fill", self.theme.tokens.text_muted.clone()),
        );
        Ok(SvgComponentScene::new(self.width, self.height)?
            .with_node(SvgDocumentNode::Path(surface))
            .with_node(SvgDocumentNode::Text(text))
            .to_document())
    }
}
