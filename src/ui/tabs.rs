use super::core::*;
use super::helpers::*;
use crate::{SvgComponentState, SvgTheme};
use crate::{
    SvgDocument, SvgDocumentNode, SvgError, SvgGroupNode, SvgPathArtifact, SvgTextAnchor,
    SvgTextNode,
};

#[derive(Clone, Debug, PartialEq)]
pub struct SvgTabsPreset {
    pub tabs: Vec<String>,
    pub active_index: usize,
    pub theme: SvgTheme,
    pub width: f32,
    pub height: f32,
}

impl Default for SvgTabsPreset {
    fn default() -> Self {
        Self {
            tabs: vec!["Overview".into(), "Revenue".into(), "Retention".into()],
            active_index: 0,
            theme: SvgTheme::flatish(),
            width: 420.0,
            height: 58.0,
        }
    }
}

impl SvgTabsPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let mut group = SvgGroupNode::new(vec![SvgDocumentNode::Path(
            SvgPathArtifact::new(
                None,
                rounded_rect_path(
                    SvgRect::new(8.0, 8.0, self.width - 16.0, self.height - 16.0),
                    18.0,
                )?,
                true,
            )
            .with_attr("fill", self.theme.tokens.surface.clone())
            .with_attr("stroke", self.theme.tokens.border.clone()),
        )]);
        let slot_w = (self.width - 16.0) / self.tabs.len().max(1) as f32;
        for (index, tab) in self.tabs.iter().enumerate() {
            let x = 8.0 + index as f32 * slot_w;
            if index == self.active_index {
                group.children.push(SvgDocumentNode::Path(
                    SvgPathArtifact::new(
                        None,
                        rounded_rect_path(
                            SvgRect::new(x + 4.0, 12.0, slot_w - 8.0, self.height - 24.0),
                            14.0,
                        )?,
                        true,
                    )
                    .with_attr(
                        "fill",
                        self.theme.accent_for_state(SvgComponentState::Selected),
                    ),
                ));
            }
            group.children.push(SvgDocumentNode::Text(
                SvgTextNode::new(x + slot_w * 0.5, self.height * 0.58, tab.clone())
                    .with_anchor(SvgTextAnchor::Middle)
                    .with_style(
                        SvgTextMetrics::body(&self.theme)
                            .to_style()
                            .with_attr("font-size", "14")
                            .with_attr(
                                "font-weight",
                                if index == self.active_index {
                                    "700"
                                } else {
                                    "600"
                                },
                            )
                            .with_attr(
                                "fill",
                                if index == self.active_index {
                                    "#ffffff".to_string()
                                } else {
                                    self.theme.tokens.text.clone()
                                },
                            ),
                    ),
            ));
        }
        Ok(SvgComponentScene::new(self.width, self.height)?
            .with_node(SvgDocumentNode::Group(group))
            .to_document())
    }
}
