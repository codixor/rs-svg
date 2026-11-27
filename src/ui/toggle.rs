use super::core::*;
use super::helpers::*;
use crate::{
    SvgAnimation, SvgDocument, SvgDocumentNode, SvgError, SvgGroupNode, SvgNodeStyle,
    SvgPathArtifact, SvgPoint, format_num,
};
use crate::{SvgComponentState, SvgTheme};

#[derive(Clone, Debug, PartialEq)]
pub struct SvgTogglePreset {
    pub on: bool,
    pub theme: SvgTheme,
    pub state: SvgComponentState,
    pub width: f32,
    pub height: f32,
    pub animated: bool,
}

impl Default for SvgTogglePreset {
    fn default() -> Self {
        Self {
            on: true,
            theme: SvgTheme::glass(),
            state: SvgComponentState::Default,
            width: 92.0,
            height: 52.0,
            animated: true,
        }
    }
}

impl SvgTogglePreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let track_fill = if self.on {
            self.theme.accent_for_state(SvgComponentState::Selected)
        } else {
            self.theme.tokens.surface_alt.clone()
        };
        let track = SvgPathArtifact::new(
            None,
            rounded_rect_path(
                SvgRect::new(10.0, 10.0, self.width - 20.0, self.height - 20.0),
                (self.height - 20.0) * 0.5,
            )?,
            true,
        )
        .with_attr("fill", track_fill)
        .with_attr("stroke", self.theme.tokens.border.clone())
        .with_attr("stroke-width", "1");
        let knob_x = if self.on { self.width - 34.0 } else { 34.0 };
        let mut knob_group = SvgGroupNode::new(vec![SvgDocumentNode::Path(
            SvgPathArtifact::new(
                None,
                circle_path(SvgPoint::new(knob_x, self.height * 0.5), 14.0)?,
                true,
            )
            .with_attr("fill", "#ffffff")
            .with_attr("stroke", "rgba(0,0,0,0.08)")
            .with_attr("stroke-width", "1"),
        )]);
        if self.animated {
            let from = if self.on {
                format!("{} 0", format_num(-16.0, 2))
            } else {
                format!("{} 0", format_num(16.0, 2))
            };
            knob_group = knob_group.with_style(
                SvgNodeStyle::new().with_animation(
                    SvgAnimation::transform("translate", "220ms")
                        .with_from(from)
                        .with_to("0 0")
                        .with_fill("freeze"),
                ),
            );
        }
        let scene = SvgComponentScene::new(self.width, self.height)?
            .with_node(SvgDocumentNode::Path(track))
            .with_node(SvgDocumentNode::Group(knob_group));
        Ok(scene.to_document())
    }
}
