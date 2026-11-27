use super::data_display::SvgAntCardPreset;
use crate::ui::core::*;
use crate::ui::helpers::*;
use crate::ui::navbar::SvgNavbarPreset;
use crate::{SvgComponentSize, SvgComponentState, SvgComponentTone, SvgComponentVariant, SvgTheme};
use crate::{
    SvgDefs, SvgDocument, SvgDocumentNode, SvgError, SvgPathArtifact, SvgPathCommand,
    SvgPathWriteCfg, SvgPoint, SvgTextAnchor, SvgTextNode, format_num, serialize_path_commands,
};

#[derive(Clone, Debug, PartialEq)]
pub struct SvgAntButtonPreset {
    pub label: String,
    pub theme: SvgTheme,
    pub tone: SvgComponentTone,
    pub variant: SvgComponentVariant,
    pub size: SvgComponentSize,
    pub state: SvgComponentState,
    pub block: bool,
    pub width: f32,
}

impl Default for SvgAntButtonPreset {
    fn default() -> Self {
        let theme = SvgTheme::ant_default();
        Self {
            label: "Primary Action".to_string(),
            theme,
            tone: SvgComponentTone::Primary,
            variant: SvgComponentVariant::Solid,
            size: SvgComponentSize::Middle,
            state: SvgComponentState::Default,
            block: false,
            width: 180.0,
        }
    }
}

impl SvgAntButtonPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let height = self.theme.control_height(self.size);
        let width = if self.block {
            self.width.max(240.0)
        } else {
            self.width.max(
                estimate_text_width(&self.label, &SvgTextMetrics::body(&self.theme))
                    + self.theme.control_padding_x(self.size) * 2.0,
            )
        };
        let rect = SvgRect::new(0.0, 0.0, width, height);
        let fill = self.theme.tone_fill(self.tone, self.variant, self.state);
        let border = self.theme.tone_border(self.tone, self.variant, self.state);
        let text = self.theme.tone_text(self.tone, self.variant, self.state);
        let mut surface = SvgPathArtifact::new(
            None,
            rounded_rect_path(rect, self.theme.corner_radius_for_size(self.size))?,
            true,
        )
        .with_attr("fill", fill)
        .with_attr("stroke", border)
        .with_attr(
            "stroke-width",
            if matches!(
                self.variant,
                SvgComponentVariant::Text | SvgComponentVariant::Link
            ) {
                "0"
            } else if self.variant == SvgComponentVariant::Dashed {
                "1"
            } else {
                "1"
            },
        );
        if self.variant == SvgComponentVariant::Dashed {
            surface = surface.with_attr("stroke-dasharray", "4 3");
        }
        let label = SvgTextNode::new(width * 0.5, height * 0.62, self.label.clone())
            .with_anchor(SvgTextAnchor::Middle)
            .with_style(
                SvgTextMetrics::body(&self.theme)
                    .to_style()
                    .with_attr(
                        "font-size",
                        format_num(self.theme.font_size_for_size(self.size), 2),
                    )
                    .with_attr("font-weight", "600")
                    .with_attr("fill", text),
            );
        Ok(SvgComponentScene::new(width, height)?
            .with_node(SvgDocumentNode::Path(surface))
            .with_node(SvgDocumentNode::Text(label))
            .to_document())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgAntTypographyPreset {
    pub title: String,
    pub body: String,
    pub theme: SvgTheme,
    pub tone: SvgComponentTone,
    pub width: f32,
}

impl Default for SvgAntTypographyPreset {
    fn default() -> Self {
        Self {
            title: "Enterprise Typography".to_string(),
            body: "Typography presets help SVG UI scenes express titles, descriptions, and muted secondary copy in a way that stays consistent with the theme tokens.".to_string(),
            theme: SvgTheme::ant_default(),
            tone: SvgComponentTone::Default,
            width: 360.0,
        }
    }
}

impl SvgAntTypographyPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let mut title_metrics = SvgTextMetrics::heading(&self.theme);
        title_metrics.font_size = 28.0;
        title_metrics.fill = self.theme.tone_base(self.tone);
        let body_metrics = SvgTextMetrics::body(&self.theme);
        let lines = wrap_text_lines(&self.body, self.width - 8.0, &body_metrics);
        let height =
            22.0 + title_metrics.line_height + lines.len() as f32 * body_metrics.line_height;
        Ok(SvgComponentScene::new(self.width, height)?
            .with_node(SvgDocumentNode::Text(
                SvgTextNode::new(0.0, 28.0, self.title.clone())
                    .with_style(title_metrics.to_style()),
            ))
            .with_node(text_block(
                0.0,
                56.0,
                self.width - 8.0,
                &self.body,
                &body_metrics,
                Some("ant-typography-body"),
            ))
            .to_document())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgAntDividerPreset {
    pub theme: SvgTheme,
    pub width: f32,
    pub label: Option<String>,
    pub dashed: bool,
}

impl Default for SvgAntDividerPreset {
    fn default() -> Self {
        Self {
            theme: SvgTheme::ant_default(),
            width: 320.0,
            label: Some("Section".to_string()),
            dashed: false,
        }
    }
}

impl SvgAntDividerPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let mut scene = SvgComponentScene::new(self.width, 28.0)?;
        let mut left_end = self.width;
        let mut right_start = 0.0;
        if let Some(label) = &self.label {
            let metrics = SvgTextMetrics::caption(&self.theme);
            let label_w = estimate_text_width(label, &metrics) + 20.0;
            left_end = (self.width - label_w) * 0.5;
            right_start = self.width - left_end;
            scene = scene.with_node(SvgDocumentNode::Text(
                SvgTextNode::new(self.width * 0.5, 16.0, label.clone())
                    .with_anchor(SvgTextAnchor::Middle)
                    .with_style(
                        metrics
                            .to_style()
                            .with_attr("fill", self.theme.tokens.text_muted.clone()),
                    ),
            ));
        }
        let mut left = SvgPathArtifact::new(
            None,
            serialize_path_commands(
                &[
                    SvgPathCommand::MoveTo(SvgPoint::new(0.0, 14.0)),
                    SvgPathCommand::LineTo(SvgPoint::new(left_end.max(0.0), 14.0)),
                ],
                SvgPathWriteCfg::default(),
            )?,
            false,
        )
        .with_attr("fill", "none")
        .with_attr("stroke", self.theme.tokens.border.clone())
        .with_attr("stroke-width", "1");
        let mut right = SvgPathArtifact::new(
            None,
            serialize_path_commands(
                &[
                    SvgPathCommand::MoveTo(SvgPoint::new(right_start.min(self.width), 14.0)),
                    SvgPathCommand::LineTo(SvgPoint::new(self.width, 14.0)),
                ],
                SvgPathWriteCfg::default(),
            )?,
            false,
        )
        .with_attr("fill", "none")
        .with_attr("stroke", self.theme.tokens.border.clone())
        .with_attr("stroke-width", "1");
        if self.dashed {
            left = left.with_attr("stroke-dasharray", "4 4");
            right = right.with_attr("stroke-dasharray", "4 4");
        }
        Ok(scene
            .with_node(SvgDocumentNode::Path(left))
            .with_node(SvgDocumentNode::Path(right))
            .to_document())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgAntTagPreset {
    pub label: String,
    pub theme: SvgTheme,
    pub tone: SvgComponentTone,
    pub variant: SvgComponentVariant,
    pub size: SvgComponentSize,
}

impl Default for SvgAntTagPreset {
    fn default() -> Self {
        Self {
            label: "Processing".to_string(),
            theme: SvgTheme::ant_default(),
            tone: SvgComponentTone::Primary,
            variant: SvgComponentVariant::Filled,
            size: SvgComponentSize::Middle,
        }
    }
}

impl SvgAntTagPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let mut metrics = SvgTextMetrics::caption(&self.theme);
        metrics.font_size = self.theme.font_size_for_size(self.size) - 1.0;
        let height = self.theme.control_height(self.size) - 8.0;
        let width = estimate_text_width(&self.label, &metrics)
            + self.theme.control_padding_x(self.size) * 1.7;
        let surface = SvgPathArtifact::new(
            None,
            rounded_rect_path(
                SvgRect::new(0.0, 0.0, width, height),
                self.theme.corner_radius_for_size(self.size) * 0.75,
            )?,
            true,
        )
        .with_attr(
            "fill",
            self.theme
                .tone_fill(self.tone, self.variant, SvgComponentState::Default),
        )
        .with_attr(
            "stroke",
            self.theme
                .tone_border(self.tone, self.variant, SvgComponentState::Default),
        )
        .with_attr("stroke-width", "1");
        Ok(SvgComponentScene::new(width, height)?
            .with_node(SvgDocumentNode::Path(surface))
            .with_node(SvgDocumentNode::Text(
                SvgTextNode::new(width * 0.5, height * 0.62, self.label.clone())
                    .with_anchor(SvgTextAnchor::Middle)
                    .with_style(
                        metrics
                            .to_style()
                            .with_attr("font-weight", "600")
                            .with_attr(
                                "fill",
                                self.theme.tone_text(
                                    self.tone,
                                    self.variant,
                                    SvgComponentState::Default,
                                ),
                            ),
                    ),
            ))
            .to_document())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgAntFloatButtonPreset {
    pub theme: SvgTheme,
    pub tone: SvgComponentTone,
    pub variant: SvgComponentVariant,
    pub state: SvgComponentState,
    pub diameter: f32,
    pub icon: String,
}

impl Default for SvgAntFloatButtonPreset {
    fn default() -> Self {
        Self {
            theme: SvgTheme::ant_default(),
            tone: SvgComponentTone::Primary,
            variant: SvgComponentVariant::Solid,
            state: SvgComponentState::Default,
            diameter: 56.0,
            icon: "+".to_string(),
        }
    }
}

impl SvgAntFloatButtonPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let center = self.diameter * 0.5;
        let mut defs = SvgDefs::default();
        defs.filters
            .push(outer_shadow_filter("float-shadow", &self.theme));
        let button = SvgPathArtifact::new(
            None,
            circle_path(SvgPoint::new(center, center), center - 1.0)?,
            true,
        )
        .with_attr(
            "fill",
            self.theme.tone_fill(self.tone, self.variant, self.state),
        )
        .with_attr(
            "stroke",
            self.theme.tone_border(self.tone, self.variant, self.state),
        )
        .with_attr("filter", "url(#float-shadow)");
        let label = SvgTextNode::new(center, center + 6.0, self.icon.clone())
            .with_anchor(SvgTextAnchor::Middle)
            .with_style(
                SvgTextMetrics::heading(&self.theme)
                    .to_style()
                    .with_attr("font-size", format_num((self.diameter * 0.42).max(16.0), 2))
                    .with_attr("font-weight", "700")
                    .with_attr(
                        "fill",
                        self.theme.tone_text(self.tone, self.variant, self.state),
                    ),
            );
        Ok(SvgComponentScene::new(self.diameter, self.diameter)?
            .with_defs(defs)
            .with_node(SvgDocumentNode::Path(button))
            .with_node(SvgDocumentNode::Text(label))
            .to_document())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgAntAffixPreset {
    pub label: String,
    pub theme: SvgTheme,
    pub tone: SvgComponentTone,
    pub width: f32,
    pub height: f32,
}

impl Default for SvgAntAffixPreset {
    fn default() -> Self {
        Self {
            label: "Affixed actions".to_string(),
            theme: SvgTheme::ant_default(),
            tone: SvgComponentTone::Primary,
            width: 220.0,
            height: 64.0,
        }
    }
}

impl SvgAntAffixPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let chip = SvgPathArtifact::new(
            None,
            rounded_rect_path(SvgRect::new(0.0, 0.0, self.width, self.height), 32.0)?,
            true,
        )
        .with_attr("fill", self.theme.tokens.surface.clone())
        .with_attr("stroke", self.theme.tokens.border.clone());
        let pin = SvgPathArtifact::new(
            None,
            rounded_rect_path(SvgRect::new(18.0, 18.0, 28.0, 28.0), 8.0)?,
            true,
        )
        .with_attr(
            "fill",
            self.theme.tone_fill(
                self.tone,
                SvgComponentVariant::Filled,
                SvgComponentState::Default,
            ),
        );
        Ok(SvgComponentScene::new(self.width, self.height)?
            .with_node(SvgDocumentNode::Path(chip))
            .with_node(SvgDocumentNode::Path(pin))
            .with_node(SvgDocumentNode::Text(
                SvgTextNode::new(32.0, 36.0, "\u{2316}")
                    .with_anchor(SvgTextAnchor::Middle)
                    .with_style(SvgTextMetrics::body(&self.theme).to_style().with_attr(
                        "fill",
                        self.theme.tone_text(
                            self.tone,
                            SvgComponentVariant::Filled,
                            SvgComponentState::Default,
                        ),
                    )),
            ))
            .with_node(SvgDocumentNode::Text(
                SvgTextNode::new(58.0, 38.0, self.label.clone()).with_style(
                    SvgTextMetrics::body(&self.theme)
                        .to_style()
                        .with_attr("font-weight", "600"),
                ),
            ))
            .to_document())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgAntAppPreset {
    pub title: String,
    pub theme: SvgTheme,
    pub width: f32,
    pub height: f32,
}

impl Default for SvgAntAppPreset {
    fn default() -> Self {
        Self {
            title: "Control Center".into(),
            theme: SvgTheme::ant_default(),
            width: 460.0,
            height: 280.0,
        }
    }
}

impl SvgAntAppPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let navbar = SvgNavbarPreset {
            brand: self.title.clone(),
            theme: self.theme.clone(),
            width: self.width - 24.0,
            height: 64.0,
            ..Default::default()
        }
        .to_document()?;
        let card = SvgAntCardPreset {
            theme: self.theme.clone(),
            width: 200.0,
            height: 150.0,
            ..Default::default()
        }
        .to_document()?;
        let button = SvgAntButtonPreset {
            theme: self.theme.clone(),
            width: 126.0,
            ..Default::default()
        }
        .to_document()?;
        let mut scene =
            SvgComponentScene::new(self.width, self.height)?.with_node(SvgDocumentNode::Path(
                SvgPathArtifact::new(
                    None,
                    rounded_rect_path(SvgRect::new(0.0, 0.0, self.width, self.height), 18.0)?,
                    true,
                )
                .with_attr("fill", self.theme.tokens.background.clone())
                .with_attr("stroke", self.theme.tokens.border.clone()),
            ));
        for node in navbar.nodes {
            scene = scene.with_node(translated_node(node, 12.0, 12.0));
        }
        for node in card.nodes.clone() {
            scene = scene.with_node(translated_node(node, 18.0, 90.0));
        }
        for node in card.nodes {
            scene = scene.with_node(translated_node(node, 232.0, 90.0));
        }
        for node in button.nodes {
            scene = scene.with_node(translated_node(
                node,
                self.width - 150.0,
                self.height - 62.0,
            ));
        }
        Ok(scene.to_document())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgAntConfigProviderPreset {
    pub direction: String,
    pub locale: String,
    pub theme: SvgTheme,
    pub width: f32,
    pub height: f32,
}

impl Default for SvgAntConfigProviderPreset {
    fn default() -> Self {
        Self {
            direction: "ltr".into(),
            locale: "en-US".into(),
            theme: SvgTheme::ant_default(),
            width: 320.0,
            height: 180.0,
        }
    }
}

impl SvgAntConfigProviderPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let rows = vec![
            format!("direction = {}", self.direction),
            format!("locale = {}", self.locale),
            format!("accent = {}", self.theme.tokens.accent),
            format!("radius = {}", format_num(self.theme.corner_radius, 1)),
        ];
        let mut scene = SvgComponentScene::new(self.width, self.height)?;
        scene = scene.with_node(SvgDocumentNode::Path(
            SvgPathArtifact::new(
                None,
                rounded_rect_path(SvgRect::new(0.0, 0.0, self.width, self.height), 14.0)?,
                true,
            )
            .with_attr("fill", self.theme.tokens.surface.clone())
            .with_attr("stroke", self.theme.tokens.border.clone()),
        ));
        scene = scene.with_node(SvgDocumentNode::Text(
            SvgTextNode::new(16.0, 28.0, "ConfigProvider".to_string()).with_style(
                SvgTextMetrics::body(&self.theme)
                    .to_style()
                    .with_attr("font-weight", "700"),
            ),
        ));
        for (idx, row) in rows.iter().enumerate() {
            let y = 56.0 + idx as f32 * 26.0;
            scene = scene.with_node(SvgDocumentNode::Path(
                SvgPathArtifact::new(
                    None,
                    rounded_rect_path(SvgRect::new(14.0, y - 16.0, self.width - 28.0, 22.0), 8.0)?,
                    true,
                )
                .with_attr("fill", self.theme.tokens.background_alt.clone()),
            ));
            scene = scene.with_node(SvgDocumentNode::Text(
                SvgTextNode::new(22.0, y, row.clone())
                    .with_style(SvgTextMetrics::caption(&self.theme).to_style()),
            ));
        }
        Ok(scene.to_document())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgAntUtilPreset {
    pub labels: Vec<String>,
    pub theme: SvgTheme,
    pub width: f32,
    pub height: f32,
}

impl Default for SvgAntUtilPreset {
    fn default() -> Self {
        Self {
            labels: vec![
                "theme.useToken".into(),
                "App.useApp".into(),
                "style hooks".into(),
            ],
            theme: SvgTheme::ant_default(),
            width: 300.0,
            height: 140.0,
        }
    }
}

impl SvgAntUtilPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let mut scene = SvgComponentScene::new(self.width, self.height)?;
        scene = scene.with_node(SvgDocumentNode::Path(
            SvgPathArtifact::new(
                None,
                rounded_rect_path(SvgRect::new(0.0, 0.0, self.width, self.height), 14.0)?,
                true,
            )
            .with_attr("fill", self.theme.tokens.surface.clone())
            .with_attr("stroke", self.theme.tokens.border.clone()),
        ));
        for (idx, label) in self.labels.iter().enumerate() {
            let y = 30.0 + idx as f32 * 34.0;
            scene = scene.with_node(SvgDocumentNode::Path(
                SvgPathArtifact::new(
                    None,
                    rounded_rect_path(SvgRect::new(14.0, y - 14.0, self.width - 28.0, 24.0), 8.0)?,
                    true,
                )
                .with_attr(
                    "fill",
                    if idx == 0 {
                        self.theme.tone_fill(
                            SvgComponentTone::Primary,
                            SvgComponentVariant::Filled,
                            SvgComponentState::Default,
                        )
                    } else {
                        self.theme.tokens.background_alt.clone()
                    },
                ),
            ));
            scene = scene.with_node(SvgDocumentNode::Text(
                SvgTextNode::new(24.0, y + 1.0, label.clone()).with_style(
                    SvgTextMetrics::caption(&self.theme).to_style().with_attr(
                        "fill",
                        if idx == 0 {
                            self.theme.tone_text(
                                SvgComponentTone::Primary,
                                SvgComponentVariant::Filled,
                                SvgComponentState::Default,
                            )
                        } else {
                            self.theme.tokens.text.clone()
                        },
                    ),
                ),
            ));
        }
        Ok(scene.to_document())
    }
}
