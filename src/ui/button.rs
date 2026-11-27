use super::core::*;
use super::helpers::*;
use crate::{
    SvgAnimation, SvgAnimationRepeat, SvgDefs, SvgDocument, SvgDocumentNode, SvgError,
    SvgGroupNode, SvgLinkNode, SvgNodeStyle, SvgTextAnchor, SvgTextNode,
};
use crate::{SvgComponentState, SvgTheme};

#[derive(Clone, Debug, PartialEq)]
pub struct SvgButtonLink {
    pub href: String,
    pub target: Option<String>,
    pub rel: Option<String>,
    pub title: Option<String>,
}

impl SvgButtonLink {
    #[must_use]
    pub fn new(href: impl Into<String>) -> Self {
        Self {
            href: href.into(),
            target: None,
            rel: None,
            title: None,
        }
    }

    #[must_use]
    pub fn external(href: impl Into<String>) -> Self {
        Self::new(href)
            .with_target("_blank")
            .with_rel("noopener noreferrer")
    }

    #[must_use]
    pub fn with_target(mut self, target: impl Into<String>) -> Self {
        self.target = Some(target.into());
        self
    }

    #[must_use]
    pub fn with_rel(mut self, rel: impl Into<String>) -> Self {
        self.rel = Some(rel.into());
        self
    }

    #[must_use]
    pub fn with_title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgButtonPreset {
    pub label: String,
    pub theme: SvgTheme,
    pub state: SvgComponentState,
    pub width: f32,
    pub height: f32,
    pub animated: bool,
    pub link: Option<SvgButtonLink>,
}

impl Default for SvgButtonPreset {
    fn default() -> Self {
        Self {
            label: "Continue".to_string(),
            theme: SvgTheme::neumorphic(),
            state: SvgComponentState::Default,
            width: 220.0,
            height: 68.0,
            animated: false,
            link: None,
        }
    }
}

impl SvgButtonPreset {
    #[must_use]
    pub fn with_link(mut self, link: SvgButtonLink) -> Self {
        self.link = Some(link);
        self
    }

    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let mut defs = SvgDefs::default();
        defs.linear_gradients.push(button_surface_gradient(
            "button-fill",
            &self.theme,
            self.state,
            self.width,
            self.height,
        ));
        defs.linear_gradients.push(button_overlay_gradient(
            "button-overlay",
            &self.theme,
            self.state,
            self.width,
            self.height,
        ));
        defs.filters.push(button_outer_shadow_filter(
            "button-shadow",
            &self.theme,
            self.state,
            self.width,
            self.height,
        ));
        let rect = SvgRect::new(14.0, 14.0, self.width - 28.0, self.height - 28.0);
        let surface = button_surface_path(
            rect,
            &self.theme,
            self.state,
            "url(#button-fill)",
            Some("url(#button-shadow)"),
        )?;
        let overlay = button_overlay_path(rect, &self.theme, self.state)?;
        let button_spec = self
            .theme
            .button_theme_spec(self.state, self.width, self.height);
        let label = SvgTextNode::new(self.width * 0.5, self.height * 0.56, self.label.clone())
            .with_anchor(SvgTextAnchor::Middle)
            .with_style(
                SvgTextMetrics::body(&self.theme)
                    .to_style()
                    .with_attr("font-size", "16")
                    .with_attr("font-weight", button_spec.label_weight.to_string())
                    .with_attr("fill", button_spec.text),
            );
        let mut group = SvgGroupNode::new(vec![
            SvgDocumentNode::Path(surface),
            SvgDocumentNode::Path(overlay),
            SvgDocumentNode::Text(label),
        ]);
        if self.animated {
            group = group.with_style(
                SvgNodeStyle::new().with_animation(
                    SvgAnimation::transform("translate", "2.4s")
                        .with_values(["0 0", "0 -1.5", "0 0"])
                        .with_repeat(SvgAnimationRepeat::Indefinite)
                        .with_calc_mode("spline")
                        .with_key_times(vec![0.0, 0.5, 1.0])
                        .with_key_splines(["0.4 0 0.2 1", "0.4 0 0.2 1"]),
                ),
            );
        }
        let node = if let Some(link) = &self.link {
            let mut link_node =
                SvgLinkNode::new(link.href.clone(), vec![SvgDocumentNode::Group(group)])
                    .with_style(
                        SvgNodeStyle::new()
                            .with_attr("data-button-link", "true")
                            .with_attr("cursor", "pointer"),
                    );
            if let Some(target) = &link.target {
                link_node = link_node.with_target(target.clone());
            }
            if let Some(rel) = &link.rel {
                link_node = link_node.with_rel(rel.clone());
            }
            if let Some(title) = &link.title {
                link_node = link_node.with_title(title.clone());
            }
            SvgDocumentNode::Link(link_node)
        } else {
            SvgDocumentNode::Group(group)
        };
        let mut scene = SvgComponentScene::new(self.width, self.height)?
            .with_defs(defs)
            .with_node(node);
        for attr in self.theme.tokens.attrs_for_root() {
            scene = scene.with_attr(attr.name, attr.value);
        }
        Ok(scene.to_document())
    }
}
