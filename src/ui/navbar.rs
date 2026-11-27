use super::core::*;
use crate::{SvgComponentState, SvgTheme};
use crate::{SvgDocument, SvgDocumentNode, SvgError, SvgTextAnchor, SvgTextNode};

#[derive(Clone, Debug, PartialEq)]
pub struct SvgNavbarPreset {
    pub brand: String,
    pub items: Vec<String>,
    pub active_index: usize,
    pub theme: SvgTheme,
    pub width: f32,
    pub height: f32,
}

impl Default for SvgNavbarPreset {
    fn default() -> Self {
        Self {
            brand: "Codixor".to_string(),
            items: vec![
                "Product".into(),
                "Solutions".into(),
                "Docs".into(),
                "Pricing".into(),
            ],
            active_index: 2,
            theme: SvgTheme::flatish(),
            width: 960.0,
            height: 86.0,
        }
    }
}

impl SvgNavbarPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let mut children = Vec::new();
        children.push(SvgComponentChild::new(
            160.0,
            self.height,
            SvgDocumentNode::Text(
                SvgTextNode::new(0.0, self.height * 0.58, self.brand.clone()).with_style(
                    SvgTextMetrics::heading(&self.theme)
                        .to_style()
                        .with_attr("font-size", "24"),
                ),
            ),
        )?);
        let nav_w = 100.0;
        for (index, item) in self.items.iter().enumerate() {
            let fill = if index == self.active_index {
                self.theme.accent_for_state(SvgComponentState::Selected)
            } else {
                self.theme.tokens.text.clone()
            };
            children.push(SvgComponentChild::new(
                nav_w,
                self.height,
                SvgDocumentNode::Text(
                    SvgTextNode::new(nav_w * 0.5, self.height * 0.58, item.clone())
                        .with_anchor(SvgTextAnchor::Middle)
                        .with_style(
                            SvgTextMetrics::body(&self.theme)
                                .to_style()
                                .with_attr(
                                    "font-weight",
                                    if index == self.active_index {
                                        "700"
                                    } else {
                                        "600"
                                    },
                                )
                                .with_attr("fill", fill),
                        ),
                ),
            )?);
        }
        let layout = SvgStackLayout::row(SvgRect::new(24.0, 0.0, self.width - 48.0, self.height))
            .with_gap(8.0)
            .with_align(SvgAlign::Center);
        Ok(SvgComponentScene::new(self.width, self.height)?
            .with_node(compose_stack(&layout, children))
            .to_document())
    }
}
