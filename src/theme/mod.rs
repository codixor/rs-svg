use crate::SvgAttr;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SvgComponentState {
    Default,
    Hover,
    Active,
    Focused,
    Selected,
    Disabled,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SvgSurfaceStyle {
    Neumorphic,
    Glass,
    Liquid,
    Flatish,
    Skeuomorphic,
}

/// Style-specific visual defaults (independent of colors).
#[derive(Clone, Debug, PartialEq)]
pub struct SvgSurfaceDefaults {
    pub corner_radius: f32,
    pub shadow_blur: f32,
    pub shadow_offset: f32,
    pub surface_gloss: String,
    pub shadow_light: String,
    pub shadow_dark: String,
}

impl SvgSurfaceStyle {
    /// Return the visual defaults for this surface style.
    ///
    /// These are the style-specific properties (shadows, radii, gloss)
    /// that define each style's visual character, independent of colors.
    #[must_use]
    pub fn defaults(&self) -> SvgSurfaceDefaults {
        match self {
            Self::Neumorphic => SvgSurfaceDefaults {
                corner_radius: 26.0,
                shadow_blur: 18.0,
                shadow_offset: 10.0,
                surface_gloss: "rgba(255,255,255,0.78)".into(),
                shadow_light: "#ffffff".into(),
                shadow_dark: "#a7b5c8".into(),
            },
            Self::Glass => SvgSurfaceDefaults {
                corner_radius: 30.0,
                shadow_blur: 28.0,
                shadow_offset: 14.0,
                surface_gloss: "rgba(255,255,255,0.34)".into(),
                shadow_light: "rgba(255,255,255,0.20)".into(),
                shadow_dark: "rgba(3,10,22,0.74)".into(),
            },
            Self::Liquid => SvgSurfaceDefaults {
                corner_radius: 32.0,
                shadow_blur: 24.0,
                shadow_offset: 12.0,
                surface_gloss: "rgba(255,255,255,0.18)".into(),
                shadow_light: "rgba(112,210,255,0.18)".into(),
                shadow_dark: "rgba(1,0,12,0.78)".into(),
            },
            Self::Flatish => SvgSurfaceDefaults {
                corner_radius: 16.0,
                shadow_blur: 10.0,
                shadow_offset: 4.0,
                surface_gloss: "rgba(255,255,255,0)".into(),
                shadow_light: "rgba(255,255,255,0)".into(),
                shadow_dark: "rgba(15,23,42,0.12)".into(),
            },
            Self::Skeuomorphic => SvgSurfaceDefaults {
                corner_radius: 20.0,
                shadow_blur: 16.0,
                shadow_offset: 8.0,
                surface_gloss: "rgba(255,232,208,0.18)".into(),
                shadow_light: "rgba(255,218,182,0.14)".into(),
                shadow_dark: "rgba(0,0,0,0.58)".into(),
            },
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SvgComponentSize {
    Small,
    Middle,
    Large,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SvgComponentVariant {
    Solid,
    Outlined,
    Dashed,
    Filled,
    Text,
    Link,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SvgComponentTone {
    Default,
    Primary,
    Success,
    Warning,
    Danger,
    Info,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgThemeTokens {
    pub background: String,
    pub background_alt: String,
    pub surface: String,
    pub surface_alt: String,
    pub surface_gloss: String,
    pub text: String,
    pub text_muted: String,
    pub accent: String,
    pub accent_alt: String,
    pub border: String,
    pub border_soft: String,
    pub shadow_light: String,
    pub shadow_dark: String,
    pub success: String,
    pub warning: String,
    pub danger: String,
}

impl SvgThemeTokens {
    #[must_use]
    pub fn attrs_for_root(&self) -> Vec<SvgAttr> {
        vec![
            SvgAttr::new("data-surface", self.surface.clone()),
            SvgAttr::new("data-accent", self.accent.clone()),
            SvgAttr::new("data-text", self.text.clone()),
        ]
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgTheme {
    pub name: String,
    pub surface_style: SvgSurfaceStyle,
    pub tokens: SvgThemeTokens,
    pub corner_radius: f32,
    pub shadow_blur: f32,
    pub shadow_offset: f32,
    pub border_width: f32,
    pub font_family: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgButtonThemeSpec {
    pub radius: f32,
    pub fill_start: String,
    pub fill_end: String,
    pub border: String,
    pub text: String,
    pub label_weight: u16,
    pub shadow_light_opacity: f32,
    pub shadow_dark_opacity: f32,
    pub shadow_blur: f32,
    pub shadow_offset: f32,
    pub use_outer_shadow: bool,
    pub overlay_start: String,
    pub overlay_end: String,
}

impl SvgTheme {
    #[must_use]
    pub fn neumorphic() -> Self {
        Self::from_style(
            "neo-mist",
            SvgSurfaceStyle::Neumorphic,
            SvgThemeTokens {
                background: "#e9eef6".to_string(),
                background_alt: "#d8e0eb".to_string(),
                surface: "#edf2fa".to_string(),
                surface_alt: "#d9e2ee".to_string(),
                surface_gloss: String::new(),
                text: "#1f2a3d".to_string(),
                text_muted: "#5a6980".to_string(),
                accent: "#5b7cff".to_string(),
                accent_alt: "#7da6ff".to_string(),
                border: "rgba(255,255,255,0.84)".to_string(),
                border_soft: "rgba(160,176,198,0.46)".to_string(),
                shadow_light: String::new(),
                shadow_dark: String::new(),
                success: "#31b56c".to_string(),
                warning: "#e9a63b".to_string(),
                danger: "#dd6374".to_string(),
            },
        )
    }

    #[must_use]
    pub fn glass() -> Self {
        Self::from_style(
            "glass-cobalt",
            SvgSurfaceStyle::Glass,
            SvgThemeTokens {
                background: "#06111f".to_string(),
                background_alt: "#0d2039".to_string(),
                surface: "rgba(19,38,70,0.38)".to_string(),
                surface_alt: "rgba(24,54,92,0.24)".to_string(),
                surface_gloss: String::new(),
                text: "#f7fbff".to_string(),
                text_muted: "#bfd3e9".to_string(),
                accent: "#72e7ff".to_string(),
                accent_alt: "#9b8cff".to_string(),
                border: "rgba(213,234,255,0.26)".to_string(),
                border_soft: "rgba(255,255,255,0.12)".to_string(),
                shadow_light: String::new(),
                shadow_dark: String::new(),
                success: "#57f0b0".to_string(),
                warning: "#ffd36b".to_string(),
                danger: "#ff8a8a".to_string(),
            },
        )
    }

    #[must_use]
    pub fn liquid() -> Self {
        Self::from_style(
            "liquid-electric",
            SvgSurfaceStyle::Liquid,
            SvgThemeTokens {
                background: "#040713".to_string(),
                background_alt: "#120824".to_string(),
                surface: "#171136".to_string(),
                surface_alt: "#2d1663".to_string(),
                surface_gloss: String::new(),
                text: "#f7f3ff".to_string(),
                text_muted: "#cdbcf5".to_string(),
                accent: "#8b5bff".to_string(),
                accent_alt: "#22d7ff".to_string(),
                border: "rgba(154,117,255,0.42)".to_string(),
                border_soft: "rgba(255,255,255,0.12)".to_string(),
                shadow_light: String::new(),
                shadow_dark: String::new(),
                success: "#2df0bd".to_string(),
                warning: "#ffc35d".to_string(),
                danger: "#ff6ea8".to_string(),
            },
        )
    }

    #[must_use]
    pub fn flatish() -> Self {
        Self::from_style(
            "flatish-editorial",
            SvgSurfaceStyle::Flatish,
            SvgThemeTokens {
                background: "#f5f7fb".to_string(),
                background_alt: "#ebf0f7".to_string(),
                surface: "#ffffff".to_string(),
                surface_alt: "#eef4fb".to_string(),
                surface_gloss: String::new(),
                text: "#0f172a".to_string(),
                text_muted: "#607089".to_string(),
                accent: "#2563eb".to_string(),
                accent_alt: "#0ea5e9".to_string(),
                border: "#d9e2ef".to_string(),
                border_soft: "#e9f0f8".to_string(),
                shadow_light: String::new(),
                shadow_dark: String::new(),
                success: "#16a34a".to_string(),
                warning: "#d97706".to_string(),
                danger: "#dc2626".to_string(),
            },
        )
    }

    #[must_use]
    pub fn skeuomorphic() -> Self {
        Self::from_style(
            "skeuomorphic-espresso",
            SvgSurfaceStyle::Skeuomorphic,
            SvgThemeTokens {
                background: "#23170f".to_string(),
                background_alt: "#181008".to_string(),
                surface: "#5e3e2e".to_string(),
                surface_alt: "#7b5843".to_string(),
                surface_gloss: String::new(),
                text: "#fff7ee".to_string(),
                text_muted: "#d6c0aa".to_string(),
                accent: "#eda65c".to_string(),
                accent_alt: "#da7555".to_string(),
                border: "rgba(255,234,214,0.18)".to_string(),
                border_soft: "rgba(0,0,0,0.22)".to_string(),
                shadow_light: String::new(),
                shadow_dark: String::new(),
                success: "#58c68a".to_string(),
                warning: "#f5c461".to_string(),
                danger: "#f07474".to_string(),
            },
        )
    }

    #[must_use]
    pub fn surface_fill(&self, state: SvgComponentState) -> String {
        match (self.surface_style, state) {
            (_, SvgComponentState::Disabled) => self.tokens.background_alt.clone(),
            (_, SvgComponentState::Active) => self.tokens.surface_alt.clone(),
            (_, SvgComponentState::Hover) => self.tokens.surface_gloss.clone(),
            (SvgSurfaceStyle::Glass, SvgComponentState::Default) => self.tokens.surface.clone(),
            _ => self.tokens.surface.clone(),
        }
    }

    #[must_use]
    pub fn accent_for_state(&self, state: SvgComponentState) -> String {
        match state {
            SvgComponentState::Active | SvgComponentState::Selected => {
                self.tokens.accent_alt.clone()
            }
            SvgComponentState::Disabled => self.tokens.text_muted.clone(),
            _ => self.tokens.accent.clone(),
        }
    }

    #[must_use]
    pub fn button_theme_spec(
        &self,
        state: SvgComponentState,
        _width: f32,
        height: f32,
    ) -> SvgButtonThemeSpec {
        let inner_height = (height - 28.0).max(18.0);
        let pill_radius = inner_height * 0.5;
        let interactive = !matches!(state, SvgComponentState::Disabled);
        let emphasized = matches!(
            state,
            SvgComponentState::Hover
                | SvgComponentState::Active
                | SvgComponentState::Focused
                | SvgComponentState::Selected
        );

        match self.surface_style {
            SvgSurfaceStyle::Neumorphic => SvgButtonThemeSpec {
                radius: pill_radius.min(self.corner_radius.max(18.0)),
                fill_start: if emphasized {
                    self.tokens.surface_gloss.clone()
                } else {
                    self.tokens.surface.clone()
                },
                fill_end: if matches!(
                    state,
                    SvgComponentState::Active | SvgComponentState::Selected
                ) {
                    self.tokens.surface.clone()
                } else {
                    self.tokens.surface_alt.clone()
                },
                border: if matches!(state, SvgComponentState::Focused) {
                    self.accent_for_state(state)
                } else {
                    self.tokens.border.clone()
                },
                text: if interactive {
                    if emphasized {
                        self.tokens.accent.clone()
                    } else {
                        self.tokens.text.clone()
                    }
                } else {
                    self.tokens.text_muted.clone()
                },
                label_weight: 600,
                shadow_light_opacity: if interactive { 0.72 } else { 0.32 },
                shadow_dark_opacity: if interactive { 0.50 } else { 0.22 },
                shadow_blur: self.shadow_blur,
                shadow_offset: self.shadow_offset,
                use_outer_shadow: true,
                overlay_start: self.tokens.surface_gloss.clone(),
                overlay_end: "rgba(255,255,255,0.0)".to_string(),
            },
            SvgSurfaceStyle::Glass => SvgButtonThemeSpec {
                radius: pill_radius.min(18.0),
                fill_start: if emphasized {
                    self.tokens.surface_gloss.clone()
                } else {
                    self.tokens.surface.clone()
                },
                fill_end: if matches!(
                    state,
                    SvgComponentState::Active | SvgComponentState::Selected
                ) {
                    self.tokens.accent.clone()
                } else {
                    self.tokens.surface_alt.clone()
                },
                border: if emphasized {
                    self.tokens.accent.clone()
                } else {
                    self.tokens.border.clone()
                },
                text: if interactive {
                    self.tokens.text.clone()
                } else {
                    self.tokens.text_muted.clone()
                },
                label_weight: 600,
                shadow_light_opacity: 0.18,
                shadow_dark_opacity: if interactive { 0.38 } else { 0.22 },
                shadow_blur: self.shadow_blur * 0.8,
                shadow_offset: self.shadow_offset * 0.7,
                use_outer_shadow: true,
                overlay_start: "rgba(255,255,255,0.30)".to_string(),
                overlay_end: "rgba(255,255,255,0.02)".to_string(),
            },
            SvgSurfaceStyle::Liquid => SvgButtonThemeSpec {
                radius: pill_radius.min(20.0),
                fill_start: if matches!(
                    state,
                    SvgComponentState::Active | SvgComponentState::Selected
                ) {
                    self.tokens.accent_alt.clone()
                } else {
                    self.tokens.accent.clone()
                },
                fill_end: if matches!(
                    state,
                    SvgComponentState::Active | SvgComponentState::Selected
                ) {
                    self.tokens.accent.clone()
                } else {
                    self.tokens.accent_alt.clone()
                },
                border: if interactive {
                    self.tokens.border.clone()
                } else {
                    self.tokens.border_soft.clone()
                },
                text: if interactive {
                    "#ffffff".to_string()
                } else {
                    self.tokens.text_muted.clone()
                },
                label_weight: 700,
                shadow_light_opacity: 0.14,
                shadow_dark_opacity: if interactive { 0.58 } else { 0.30 },
                shadow_blur: self.shadow_blur * 0.9,
                shadow_offset: self.shadow_offset * 0.8,
                use_outer_shadow: true,
                overlay_start: self.tokens.surface_gloss.clone(),
                overlay_end: "rgba(255,255,255,0.0)".to_string(),
            },
            SvgSurfaceStyle::Flatish => SvgButtonThemeSpec {
                radius: pill_radius.min(self.corner_radius.max(10.0)),
                fill_start: if interactive {
                    if matches!(
                        state,
                        SvgComponentState::Active | SvgComponentState::Selected
                    ) {
                        self.tokens.accent_alt.clone()
                    } else {
                        self.tokens.accent.clone()
                    }
                } else {
                    self.tokens.background_alt.clone()
                },
                fill_end: if interactive {
                    if matches!(
                        state,
                        SvgComponentState::Active | SvgComponentState::Selected
                    ) {
                        self.tokens.accent.clone()
                    } else {
                        self.tokens.accent_alt.clone()
                    }
                } else {
                    self.tokens.background_alt.clone()
                },
                border: if interactive {
                    self.tokens.accent.clone()
                } else {
                    self.tokens.border.clone()
                },
                text: if interactive {
                    "#ffffff".to_string()
                } else {
                    self.tokens.text_muted.clone()
                },
                label_weight: 600,
                shadow_light_opacity: 0.0,
                shadow_dark_opacity: if interactive { 0.18 } else { 0.08 },
                shadow_blur: (self.shadow_blur * 0.7).max(3.0),
                shadow_offset: (self.shadow_offset * 0.8).max(1.0),
                use_outer_shadow: true,
                overlay_start: "rgba(255,255,255,0.18)".to_string(),
                overlay_end: "rgba(255,255,255,0.0)".to_string(),
            },
            SvgSurfaceStyle::Skeuomorphic => SvgButtonThemeSpec {
                radius: pill_radius.min(16.0),
                fill_start: if matches!(
                    state,
                    SvgComponentState::Active | SvgComponentState::Selected
                ) {
                    self.tokens.surface.clone()
                } else {
                    self.tokens.surface_alt.clone()
                },
                fill_end: if matches!(
                    state,
                    SvgComponentState::Active | SvgComponentState::Selected
                ) {
                    self.tokens.background_alt.clone()
                } else {
                    self.tokens.surface.clone()
                },
                border: self.tokens.border.clone(),
                text: if interactive {
                    self.tokens.text.clone()
                } else {
                    self.tokens.text_muted.clone()
                },
                label_weight: 600,
                shadow_light_opacity: 0.20,
                shadow_dark_opacity: if interactive { 0.46 } else { 0.26 },
                shadow_blur: self.shadow_blur * 0.9,
                shadow_offset: self.shadow_offset * 0.8,
                use_outer_shadow: true,
                overlay_start: self.tokens.surface_gloss.clone(),
                overlay_end: "rgba(255,224,188,0.0)".to_string(),
            },
        }
    }

    #[must_use]
    pub fn ant_default() -> Self {
        Self {
            name: "ant-default".to_string(),
            surface_style: SvgSurfaceStyle::Flatish,
            tokens: SvgThemeTokens {
                background: "#f5f5f5".to_string(),
                background_alt: "#fafafa".to_string(),
                surface: "#ffffff".to_string(),
                surface_alt: "#f5f5f5".to_string(),
                surface_gloss: "#ffffff".to_string(),
                text: "rgba(0,0,0,0.88)".to_string(),
                text_muted: "rgba(0,0,0,0.45)".to_string(),
                accent: "#1677ff".to_string(),
                accent_alt: "#4096ff".to_string(),
                border: "#d9d9d9".to_string(),
                border_soft: "#f0f0f0".to_string(),
                shadow_light: "rgba(255,255,255,0.0)".to_string(),
                shadow_dark: "rgba(0,0,0,0.06)".to_string(),
                success: "#52c41a".to_string(),
                warning: "#faad14".to_string(),
                danger: "#ff4d4f".to_string(),
            },
            corner_radius: 8.0,
            shadow_blur: 6.0,
            shadow_offset: 2.0,
            border_width: 1.0,
            font_family: "-apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, 'Helvetica Neue', Arial, 'Noto Sans', sans-serif".to_string(),
        }
    }

    fn from_style(name: &str, surface_style: SvgSurfaceStyle, mut tokens: SvgThemeTokens) -> Self {
        let defaults = surface_style.defaults();
        tokens.surface_gloss.clone_from(&defaults.surface_gloss);
        tokens.shadow_light.clone_from(&defaults.shadow_light);
        tokens.shadow_dark.clone_from(&defaults.shadow_dark);
        Self {
            name: name.to_string(),
            surface_style,
            tokens,
            corner_radius: defaults.corner_radius,
            shadow_blur: defaults.shadow_blur,
            shadow_offset: defaults.shadow_offset,
            border_width: 1.0,
            font_family: "Inter, ui-sans-serif, system-ui".to_string(),
        }
    }

    #[must_use]
    pub fn ant_dark() -> Self {
        Self {
            name: "ant-dark".to_string(),
            surface_style: SvgSurfaceStyle::Flatish,
            tokens: SvgThemeTokens {
                background: "#141414".to_string(),
                background_alt: "#1f1f1f".to_string(),
                surface: "#1f1f1f".to_string(),
                surface_alt: "#262626".to_string(),
                surface_gloss: "#262626".to_string(),
                text: "rgba(255,255,255,0.85)".to_string(),
                text_muted: "rgba(255,255,255,0.45)".to_string(),
                accent: "#1668dc".to_string(),
                accent_alt: "#3c89e8".to_string(),
                border: "#434343".to_string(),
                border_soft: "#303030".to_string(),
                shadow_light: "rgba(255,255,255,0.0)".to_string(),
                shadow_dark: "rgba(0,0,0,0.38)".to_string(),
                success: "#49aa19".to_string(),
                warning: "#d89614".to_string(),
                danger: "#dc4446".to_string(),
            },
            corner_radius: 8.0,
            shadow_blur: 8.0,
            shadow_offset: 2.0,
            border_width: 1.0,
            font_family: "-apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, 'Helvetica Neue', Arial, 'Noto Sans', sans-serif".to_string(),
        }
    }

    #[must_use]
    pub fn control_height(&self, size: SvgComponentSize) -> f32 {
        match size {
            SvgComponentSize::Small => 24.0,
            SvgComponentSize::Middle => 32.0,
            SvgComponentSize::Large => 40.0,
        }
    }

    #[must_use]
    pub fn control_padding_x(&self, size: SvgComponentSize) -> f32 {
        match size {
            SvgComponentSize::Small => 7.0,
            SvgComponentSize::Middle => 15.0,
            SvgComponentSize::Large => 16.0,
        }
    }

    #[must_use]
    pub fn font_size_for_size(&self, size: SvgComponentSize) -> f32 {
        match size {
            SvgComponentSize::Small => 12.0,
            SvgComponentSize::Middle => 14.0,
            SvgComponentSize::Large => 16.0,
        }
    }

    #[must_use]
    pub fn corner_radius_for_size(&self, size: SvgComponentSize) -> f32 {
        match size {
            SvgComponentSize::Small => self.corner_radius.min(6.0),
            SvgComponentSize::Middle => self.corner_radius.min(8.0),
            SvgComponentSize::Large => self.corner_radius.min(10.0),
        }
    }

    #[must_use]
    pub fn tone_base(&self, tone: SvgComponentTone) -> String {
        match tone {
            SvgComponentTone::Default => self.tokens.surface.clone(),
            SvgComponentTone::Primary => self.tokens.accent.clone(),
            SvgComponentTone::Success => self.tokens.success.clone(),
            SvgComponentTone::Warning => self.tokens.warning.clone(),
            SvgComponentTone::Danger => self.tokens.danger.clone(),
            SvgComponentTone::Info => self.tokens.accent_alt.clone(),
        }
    }

    #[must_use]
    pub fn tone_text(
        &self,
        tone: SvgComponentTone,
        variant: SvgComponentVariant,
        state: SvgComponentState,
    ) -> String {
        if state == SvgComponentState::Disabled {
            return self.tokens.text_muted.clone();
        }
        match variant {
            SvgComponentVariant::Solid | SvgComponentVariant::Filled => match tone {
                SvgComponentTone::Default => self.tokens.text.clone(),
                _ => "#ffffff".to_string(),
            },
            SvgComponentVariant::Text
            | SvgComponentVariant::Link
            | SvgComponentVariant::Outlined
            | SvgComponentVariant::Dashed => match tone {
                SvgComponentTone::Default => self.tokens.text.clone(),
                _ => self.tone_base(tone),
            },
        }
    }

    #[must_use]
    pub fn tone_fill(
        &self,
        tone: SvgComponentTone,
        variant: SvgComponentVariant,
        state: SvgComponentState,
    ) -> String {
        if state == SvgComponentState::Disabled {
            return self.tokens.background_alt.clone();
        }
        match variant {
            SvgComponentVariant::Solid => match tone {
                SvgComponentTone::Default => self.tokens.surface.clone(),
                _ => self.tone_base(tone),
            },
            SvgComponentVariant::Filled => match tone {
                SvgComponentTone::Default => self.tokens.background_alt.clone(),
                _ => self.tone_base(tone),
            },
            SvgComponentVariant::Outlined | SvgComponentVariant::Dashed => {
                self.tokens.surface.clone()
            }
            SvgComponentVariant::Text | SvgComponentVariant::Link => "transparent".to_string(),
        }
    }

    #[must_use]
    pub fn tone_border(
        &self,
        tone: SvgComponentTone,
        variant: SvgComponentVariant,
        state: SvgComponentState,
    ) -> String {
        if state == SvgComponentState::Disabled {
            return self.tokens.border.clone();
        }
        match variant {
            SvgComponentVariant::Solid | SvgComponentVariant::Filled => match tone {
                SvgComponentTone::Default => self.tokens.border.clone(),
                _ => self.tone_base(tone),
            },
            SvgComponentVariant::Outlined | SvgComponentVariant::Dashed => match tone {
                SvgComponentTone::Default => self.tokens.border.clone(),
                _ => self.tone_base(tone),
            },
            SvgComponentVariant::Text | SvgComponentVariant::Link => "transparent".to_string(),
        }
    }

    #[must_use]
    pub fn with_accent(mut self, accent: impl Into<String>, accent_alt: impl Into<String>) -> Self {
        self.tokens.accent = accent.into();
        self.tokens.accent_alt = accent_alt.into();
        self
    }

    #[must_use]
    pub fn text_for_state(&self, state: SvgComponentState) -> String {
        match state {
            SvgComponentState::Disabled => self.tokens.text_muted.clone(),
            _ => self.tokens.text.clone(),
        }
    }
}
