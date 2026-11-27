use crate::{SvgButtonLink, SvgComponentState, SvgTheme};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SvgHeroStyle {
    Spotlight,
    SplitPanel,
    CenterStage,
    Editorial,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgHeroButtonAction {
    pub label: String,
    pub state: SvgComponentState,
    pub width: f32,
    pub height: f32,
    pub link: Option<SvgButtonLink>,
}

impl SvgHeroButtonAction {
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            state: SvgComponentState::Default,
            width: 248.0,
            height: 82.0,
            link: None,
        }
    }

    #[must_use]
    pub fn with_state(mut self, state: SvgComponentState) -> Self {
        self.state = state;
        self
    }

    #[must_use]
    pub fn with_size(mut self, width: f32, height: f32) -> Self {
        self.width = width.max(96.0);
        self.height = height.max(40.0);
        self
    }

    #[must_use]
    pub fn with_link(mut self, link: SvgButtonLink) -> Self {
        self.link = Some(link);
        self
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgHeroLinkAction {
    pub label: String,
    pub href: String,
    pub target: Option<String>,
    pub rel: Option<String>,
}

impl SvgHeroLinkAction {
    #[must_use]
    pub fn new(label: impl Into<String>, href: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            href: href.into(),
            target: None,
            rel: None,
        }
    }

    #[must_use]
    pub fn external(label: impl Into<String>, href: impl Into<String>) -> Self {
        Self::new(label, href)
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
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgHeroIllustrationPreset {
    pub title: String,
    pub subtitle: String,
    pub eyebrow: Option<String>,
    pub theme: SvgTheme,
    pub width: f32,
    pub height: f32,
    pub animated: bool,
    pub style: SvgHeroStyle,
    pub primary_action: SvgHeroButtonAction,
    pub secondary_action: Option<SvgHeroLinkAction>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgHeroGalleryPreset {
    pub title: String,
    pub subtitle: String,
    pub theme: SvgTheme,
    pub width: f32,
    pub height: f32,
}

impl Default for SvgHeroIllustrationPreset {
    fn default() -> Self {
        Self {
            title: "Pure SVG UI".to_string(),
            subtitle: "Compose themed surfaces, typed text, layout helpers, symbols, and motion as one scalable scene.".to_string(),
            eyebrow: Some("Typed SVG component system".to_string()),
            theme: SvgTheme::liquid(),
            width: 960.0,
            height: 420.0,
            animated: true,
            style: SvgHeroStyle::Spotlight,
            primary_action: SvgHeroButtonAction::new("Build components"),
            secondary_action: Some(SvgHeroLinkAction::new("Read the guide", "/guide")),
        }
    }
}

impl Default for SvgHeroGalleryPreset {
    fn default() -> Self {
        Self {
            title: "Hero gallery".to_string(),
            subtitle: "Compare the core landing-surface compositions in one preview board before you commit to a direction.".to_string(),
            theme: SvgTheme::glass(),
            width: 1180.0,
            height: 840.0,
        }
    }
}

impl SvgHeroIllustrationPreset {
    #[must_use]
    pub fn with_style(mut self, style: SvgHeroStyle) -> Self {
        self.style = style;
        self
    }

    #[must_use]
    pub fn with_primary_action(mut self, primary_action: SvgHeroButtonAction) -> Self {
        self.primary_action = primary_action;
        self
    }

    #[must_use]
    pub fn with_secondary_action(mut self, secondary_action: Option<SvgHeroLinkAction>) -> Self {
        self.secondary_action = secondary_action;
        self
    }
}

impl SvgHeroGalleryPreset {
    #[must_use]
    pub fn with_title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    #[must_use]
    pub fn with_subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = subtitle.into();
        self
    }

    #[must_use]
    pub fn with_theme(mut self, theme: SvgTheme) -> Self {
        self.theme = theme;
        self
    }

    #[must_use]
    pub fn with_size(mut self, width: f32, height: f32) -> Self {
        self.width = width.max(720.0);
        self.height = height.max(540.0);
        self
    }
}
