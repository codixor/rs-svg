use super::badge::SvgBadgePreset;
use super::core::*;
use super::helpers::*;
use crate::{SvgComponentState, SvgSurfaceStyle, SvgTheme};
use crate::{SvgDefs, SvgDocument, SvgDocumentNode, SvgError, SvgTextNode};

#[derive(Clone, Debug, PartialEq)]
pub struct SvgCardPreset {
    pub title: String,
    pub body: String,
    pub theme: SvgTheme,
    pub surface_style: SvgSurfaceStyle,
    pub width: f32,
    pub height: f32,
}

impl Default for SvgCardPreset {
    fn default() -> Self {
        Self {
            title: "Analytics Overview".to_string(),
            body: "Use typed SVG surfaces, text layout, and reusable symbols to ship richly skinned cards.".to_string(),
            theme: SvgTheme::glass(),
            surface_style: SvgSurfaceStyle::Glass,
            width: 340.0,
            height: 220.0,
        }
    }
}

impl SvgCardPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let mut defs = SvgDefs::default();
        defs.linear_gradients.push(surface_gradient(
            "card-fill",
            &self.theme,
            SvgComponentState::Default,
        ));
        defs.filters
            .push(outer_shadow_filter("card-shadow", &self.theme));
        let frame = SvgRect::new(16.0, 16.0, self.width - 32.0, self.height - 32.0);
        let surface = surface_path(
            frame,
            self.theme.corner_radius,
            &self.theme,
            SvgComponentState::Default,
            "url(#card-fill)",
            Some("url(#card-shadow)"),
        )?;
        let heading = SvgDocumentNode::Text(
            SvgTextNode::new(frame.x + 24.0, frame.y + 44.0, self.title.clone()).with_style(
                SvgTextMetrics::heading(&self.theme)
                    .to_style()
                    .with_attr("font-size", "22"),
            ),
        );
        let body = text_block(
            frame.x + 24.0,
            frame.y + 78.0,
            frame.width - 48.0,
            &self.body,
            &SvgTextMetrics::body(&self.theme),
            Some("card-copy"),
        );
        let badge = SvgBadgePreset {
            text: "typed svg".to_string(),
            theme: self.theme.clone(),
            state: SvgComponentState::Selected,
            ..Default::default()
        }
        .to_node()?;
        let badge = translated_node(badge, frame.x + frame.width - 104.0, frame.y + 24.0);
        let scene = SvgComponentScene::new(self.width, self.height)?
            .with_defs(defs)
            .with_node(SvgDocumentNode::Path(surface))
            .with_node(heading)
            .with_node(body)
            .with_node(badge);
        Ok(scene.to_document())
    }
}
