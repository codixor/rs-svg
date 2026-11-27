use super::core::*;
use super::helpers::*;
use crate::SvgTheme;
use crate::{
    SvgAnimation, SvgAnimationRepeat, SvgDocument, SvgDocumentNode, SvgError, SvgGroupNode,
    SvgNodeStyle, SvgPathArtifact, SvgTextAnchor, SvgTextNode, format_num,
};

#[derive(Clone, Debug, PartialEq)]
pub struct SvgProgressBarPreset {
    pub value: f32,
    pub max: f32,
    pub theme: SvgTheme,
    pub width: f32,
    pub height: f32,
    pub animated: bool,
}

impl Default for SvgProgressBarPreset {
    fn default() -> Self {
        Self {
            value: 72.0,
            max: 100.0,
            theme: SvgTheme::liquid(),
            width: 320.0,
            height: 46.0,
            animated: true,
        }
    }
}

impl SvgProgressBarPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let ratio = if self.max <= 0.0 {
            0.0
        } else {
            (self.value / self.max).clamp(0.0, 1.0)
        };
        let track_rect = SvgRect::new(10.0, 14.0, self.width - 20.0, self.height - 28.0);
        let fill_rect = SvgRect::new(
            track_rect.x,
            track_rect.y,
            track_rect.width * ratio,
            track_rect.height,
        );
        let track = SvgPathArtifact::new(
            None,
            rounded_rect_path(track_rect, track_rect.height * 0.5)?,
            true,
        )
        .with_attr("fill", self.theme.tokens.surface_alt.clone())
        .with_attr("stroke", self.theme.tokens.border.clone());
        let fill = SvgPathArtifact::new(
            None,
            rounded_rect_path(fill_rect, fill_rect.height * 0.5)?,
            true,
        )
        .with_attr("fill", self.theme.tokens.accent.clone());
        let mut fill_group = SvgGroupNode::new(vec![SvgDocumentNode::Path(fill)]);
        if self.animated {
            fill_group = fill_group.with_style(
                SvgNodeStyle::new().with_animation(
                    SvgAnimation::new("opacity", "1.6s")
                        .with_values(["0.78", "1", "0.78"])
                        .with_repeat(SvgAnimationRepeat::Indefinite),
                ),
            );
        }
        let label = SvgTextNode::new(
            self.width - 12.0,
            12.0,
            format!("{}%", format_num(ratio * 100.0, 0)),
        )
        .with_anchor(SvgTextAnchor::End)
        .with_style(SvgTextMetrics::caption(&self.theme).to_style());
        Ok(SvgComponentScene::new(self.width, self.height)?
            .with_node(SvgDocumentNode::Text(label))
            .with_node(SvgDocumentNode::Path(track))
            .with_node(SvgDocumentNode::Group(fill_group))
            .to_document())
    }
}
