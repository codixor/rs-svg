use crate::ui::core::*;
use crate::ui::helpers::*;
use crate::{
    SvgAnimation, SvgAnimationRepeat, SvgDefs, SvgDocument, SvgDocumentNode, SvgError,
    SvgGroupNode, SvgNodeStyle, SvgPathArtifact, SvgPathCommand, SvgPathWriteCfg, SvgPoint,
    SvgTextAnchor, SvgTextNode, format_num, serialize_path_commands,
};
use crate::{SvgComponentSize, SvgComponentState, SvgComponentTone, SvgComponentVariant, SvgTheme};

#[derive(Clone, Debug, PartialEq)]
pub struct SvgAntAlertPreset {
    pub message: String,
    pub description: Option<String>,
    pub theme: SvgTheme,
    pub tone: SvgComponentTone,
    pub width: f32,
}

impl Default for SvgAntAlertPreset {
    fn default() -> Self {
        Self {
            message: "Deployment completed".to_string(),
            description: Some(
                "Everything is healthy and your SVG design system is ready.".to_string(),
            ),
            theme: SvgTheme::ant_default(),
            tone: SvgComponentTone::Success,
            width: 380.0,
        }
    }
}

impl SvgAntAlertPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let metrics = SvgTextMetrics::body(&self.theme);
        let body_lines = self
            .description
            .as_deref()
            .map_or_default(|text| wrap_text_lines(text, self.width - 76.0, &metrics));
        let height = 52.0 + body_lines.len() as f32 * metrics.line_height;
        let rect = SvgRect::new(0.0, 0.0, self.width, height);
        let tone = self.theme.tone_base(self.tone);
        let bg = if self.theme.name.contains("dark") {
            self.theme.tokens.surface.clone()
        } else {
            self.theme.tokens.background_alt.clone()
        };
        let surface = SvgPathArtifact::new(None, rounded_rect_path(rect, 8.0)?, true)
            .with_attr("fill", bg)
            .with_attr("stroke", tone.clone())
            .with_attr("stroke-width", "1");
        let icon = SvgPathArtifact::new(None, circle_path(SvgPoint::new(22.0, 22.0), 8.0)?, true)
            .with_attr("fill", tone.clone())
            .with_attr("opacity", "0.18")
            .with_attr("stroke", tone.clone())
            .with_attr("stroke-width", "1");
        let heading = SvgTextNode::new(42.0, 24.0, self.message.clone()).with_style(
            SvgTextMetrics::body(&self.theme)
                .to_style()
                .with_attr("font-size", "14")
                .with_attr("font-weight", "600"),
        );
        let mut scene = SvgComponentScene::new(self.width, height)?
            .with_node(SvgDocumentNode::Path(surface))
            .with_node(SvgDocumentNode::Path(icon))
            .with_node(SvgDocumentNode::Text(heading));
        if let Some(description) = &self.description {
            scene = scene.with_node(text_block(
                42.0,
                46.0,
                self.width - 58.0,
                description,
                &SvgTextMetrics::caption(&self.theme),
                Some("alert-copy"),
            ));
        }
        Ok(scene.to_document())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgAntModalPreset {
    pub title: String,
    pub body: String,
    pub theme: SvgTheme,
    pub tone: SvgComponentTone,
    pub variant: SvgComponentVariant,
    pub width: f32,
    pub height: f32,
}

impl Default for SvgAntModalPreset {
    fn default() -> Self {
        Self {
            title: "Publish SVG theme".to_string(),
            body: "Review the generated tokens, component variants, and runtime guards before promoting this release to production.".to_string(),
            theme: SvgTheme::ant_default(),
            tone: SvgComponentTone::Primary,
            variant: SvgComponentVariant::Solid,
            width: 460.0,
            height: 280.0,
        }
    }
}

impl SvgAntModalPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let total_h = self.height;
        let total_w = self.width;
        let dialog_w = (self.width * 0.72).max(320.0);
        let dialog_h = (self.height * 0.7).max(200.0);
        let dx = (total_w - dialog_w) * 0.5;
        let dy = (total_h - dialog_h) * 0.5;
        let mut defs = SvgDefs::default();
        defs.filters
            .push(outer_shadow_filter("ant-modal-shadow", &self.theme));
        let overlay = SvgPathArtifact::new(
            None,
            rounded_rect_path(SvgRect::new(0.0, 0.0, total_w, total_h), 0.0)?,
            true,
        )
        .with_attr("fill", "rgba(0,0,0,0.32)");
        let panel = SvgPathArtifact::new(
            None,
            rounded_rect_path(SvgRect::new(dx, dy, dialog_w, dialog_h), 16.0)?,
            true,
        )
        .with_attr("fill", self.theme.tokens.surface.clone())
        .with_attr("stroke", self.theme.tokens.border.clone())
        .with_attr("filter", "url(#ant-modal-shadow)");
        let primary_fill =
            self.theme
                .tone_fill(self.tone, self.variant, SvgComponentState::Default);
        let primary_text =
            self.theme
                .tone_text(self.tone, self.variant, SvgComponentState::Default);
        let cancel_btn = SvgPathArtifact::new(
            None,
            rounded_rect_path(
                SvgRect::new(dx + dialog_w - 196.0, dy + dialog_h - 52.0, 84.0, 32.0),
                8.0,
            )?,
            true,
        )
        .with_attr("fill", self.theme.tokens.surface_alt.clone())
        .with_attr("stroke", self.theme.tokens.border.clone());
        let ok_btn = SvgPathArtifact::new(
            None,
            rounded_rect_path(
                SvgRect::new(dx + dialog_w - 100.0, dy + dialog_h - 52.0, 84.0, 32.0),
                8.0,
            )?,
            true,
        )
        .with_attr("fill", primary_fill)
        .with_attr(
            "stroke",
            self.theme
                .tone_border(self.tone, self.variant, SvgComponentState::Default),
        );
        Ok(SvgComponentScene::new(total_w, total_h)?
            .with_defs(defs)
            .with_node(SvgDocumentNode::Path(overlay))
            .with_node(SvgDocumentNode::Path(panel))
            .with_node(SvgDocumentNode::Text(
                SvgTextNode::new(dx + 24.0, dy + 34.0, self.title.clone()).with_style(
                    SvgTextMetrics::body(&self.theme)
                        .to_style()
                        .with_attr("font-size", "16")
                        .with_attr("font-weight", "700"),
                ),
            ))
            .with_node(text_block(
                dx + 24.0,
                dy + 68.0,
                dialog_w - 48.0,
                &self.body,
                &SvgTextMetrics::body(&self.theme),
                Some("ant-modal-body"),
            ))
            .with_node(SvgDocumentNode::Path(cancel_btn))
            .with_node(SvgDocumentNode::Path(ok_btn))
            .with_node(SvgDocumentNode::Text(
                SvgTextNode::new(dx + dialog_w - 154.0, dy + dialog_h - 30.0, "Cancel")
                    .with_anchor(SvgTextAnchor::Middle)
                    .with_style(
                        SvgTextMetrics::body(&self.theme)
                            .to_style()
                            .with_attr("font-size", "13")
                            .with_attr("font-weight", "600"),
                    ),
            ))
            .with_node(SvgDocumentNode::Text(
                SvgTextNode::new(dx + dialog_w - 58.0, dy + dialog_h - 30.0, "Publish")
                    .with_anchor(SvgTextAnchor::Middle)
                    .with_style(
                        SvgTextMetrics::body(&self.theme)
                            .to_style()
                            .with_attr("font-size", "13")
                            .with_attr("font-weight", "700")
                            .with_attr("fill", primary_text),
                    ),
            ))
            .to_document())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgAntDrawerPreset {
    pub title: String,
    pub body: String,
    pub theme: SvgTheme,
    pub tone: SvgComponentTone,
    pub width: f32,
    pub height: f32,
    pub side: SvgTextAnchor,
}

impl Default for SvgAntDrawerPreset {
    fn default() -> Self {
        Self {
            title: "Theme Settings".to_string(),
            body: "Adjust accent ramps, motion tokens, and SVG control density before saving the next shared preset wave.".to_string(),
            theme: SvgTheme::ant_default(),
            tone: SvgComponentTone::Primary,
            width: 520.0,
            height: 320.0,
            side: SvgTextAnchor::End,
        }
    }
}

impl SvgAntDrawerPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let drawer_w = (self.width * 0.42).max(220.0);
        let x = self.width - drawer_w;
        let mut defs = SvgDefs::default();
        defs.filters
            .push(outer_shadow_filter("ant-drawer-shadow", &self.theme));
        Ok(SvgComponentScene::new(self.width, self.height)?
            .with_defs(defs)
            .with_node(SvgDocumentNode::Path(
                SvgPathArtifact::new(
                    None,
                    rounded_rect_path(SvgRect::new(0.0, 0.0, self.width, self.height), 0.0)?,
                    true,
                )
                .with_attr("fill", "rgba(0,0,0,0.26)"),
            ))
            .with_node(SvgDocumentNode::Path(
                SvgPathArtifact::new(
                    None,
                    rounded_rect_path(SvgRect::new(x, 0.0, drawer_w, self.height), 0.0)?,
                    true,
                )
                .with_attr("fill", self.theme.tokens.surface.clone())
                .with_attr("stroke", self.theme.tokens.border.clone())
                .with_attr("filter", "url(#ant-drawer-shadow)"),
            ))
            .with_node(SvgDocumentNode::Text(
                SvgTextNode::new(x + 24.0, 34.0, self.title.clone()).with_style(
                    SvgTextMetrics::body(&self.theme)
                        .to_style()
                        .with_attr("font-size", "16")
                        .with_attr("font-weight", "700")
                        .with_attr("fill", self.theme.tone_base(self.tone)),
                ),
            ))
            .with_node(text_block(
                x + 24.0,
                70.0,
                drawer_w - 48.0,
                &self.body,
                &SvgTextMetrics::body(&self.theme),
                Some("ant-drawer-body"),
            ))
            .to_document())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgAntMessagePreset {
    pub message: String,
    pub theme: SvgTheme,
    pub tone: SvgComponentTone,
    pub variant: SvgComponentVariant,
    pub width: f32,
    pub height: f32,
}

impl Default for SvgAntMessagePreset {
    fn default() -> Self {
        Self {
            message: "Saved successfully".to_string(),
            theme: SvgTheme::ant_default(),
            tone: SvgComponentTone::Success,
            variant: SvgComponentVariant::Filled,
            width: 260.0,
            height: 48.0,
        }
    }
}

impl SvgAntMessagePreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let bg = self
            .theme
            .tone_fill(self.tone, self.variant, SvgComponentState::Default);
        let fg = self
            .theme
            .tone_text(self.tone, self.variant, SvgComponentState::Default);
        Ok(SvgComponentScene::new(self.width, self.height)?
            .with_node(SvgDocumentNode::Path(
                SvgPathArtifact::new(
                    None,
                    rounded_rect_path(SvgRect::new(0.0, 0.0, self.width, self.height), 24.0)?,
                    true,
                )
                .with_attr("fill", bg)
                .with_attr(
                    "stroke",
                    self.theme
                        .tone_border(self.tone, self.variant, SvgComponentState::Default),
                ),
            ))
            .with_node(SvgDocumentNode::Text(
                SvgTextNode::new(22.0, 31.0, "\u{2713}").with_style(
                    SvgTextMetrics::body(&self.theme)
                        .to_style()
                        .with_attr("font-size", "16")
                        .with_attr("font-weight", "700")
                        .with_attr("fill", fg.clone()),
                ),
            ))
            .with_node(SvgDocumentNode::Text(
                SvgTextNode::new(44.0, 30.0, self.message.clone()).with_style(
                    SvgTextMetrics::body(&self.theme)
                        .to_style()
                        .with_attr("font-weight", "600")
                        .with_attr("fill", fg),
                ),
            ))
            .to_document())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgAntNotificationPreset {
    pub title: String,
    pub description: String,
    pub theme: SvgTheme,
    pub tone: SvgComponentTone,
    pub width: f32,
    pub height: f32,
}

impl Default for SvgAntNotificationPreset {
    fn default() -> Self {
        Self {
            title: "Build completed".to_string(),
            description: "All 24 checks passed and the release candidate is ready for review."
                .to_string(),
            theme: SvgTheme::ant_default(),
            tone: SvgComponentTone::Primary,
            width: 360.0,
            height: 132.0,
        }
    }
}

impl SvgAntNotificationPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let surface = SvgPathArtifact::new(
            None,
            rounded_rect_path(SvgRect::new(0.0, 0.0, self.width, self.height), 14.0)?,
            true,
        )
        .with_attr("fill", self.theme.tokens.surface.clone())
        .with_attr("stroke", self.theme.tokens.border.clone());
        let icon = SvgPathArtifact::new(None, circle_path(SvgPoint::new(30.0, 28.0), 14.0)?, true)
            .with_attr(
                "fill",
                self.theme.tone_fill(
                    self.tone,
                    SvgComponentVariant::Filled,
                    SvgComponentState::Default,
                ),
            );
        Ok(SvgComponentScene::new(self.width, self.height)?
            .with_node(SvgDocumentNode::Path(surface))
            .with_node(SvgDocumentNode::Path(icon))
            .with_node(SvgDocumentNode::Text(
                SvgTextNode::new(30.0, 34.0, "i")
                    .with_anchor(SvgTextAnchor::Middle)
                    .with_style(
                        SvgTextMetrics::body(&self.theme)
                            .to_style()
                            .with_attr("font-size", "16")
                            .with_attr("font-weight", "700")
                            .with_attr(
                                "fill",
                                self.theme.tone_text(
                                    self.tone,
                                    SvgComponentVariant::Filled,
                                    SvgComponentState::Default,
                                ),
                            ),
                    ),
            ))
            .with_node(SvgDocumentNode::Text(
                SvgTextNode::new(54.0, 26.0, self.title.clone()).with_style(
                    SvgTextMetrics::body(&self.theme)
                        .to_style()
                        .with_attr("font-size", "15")
                        .with_attr("font-weight", "700"),
                ),
            ))
            .with_node(text_block(
                54.0,
                48.0,
                self.width - 76.0,
                &self.description,
                &SvgTextMetrics::caption(&self.theme),
                Some("ant-notification-body"),
            ))
            .with_node(SvgDocumentNode::Text(
                SvgTextNode::new(self.width - 24.0, 24.0, "\u{00d7}")
                    .with_anchor(SvgTextAnchor::Middle)
                    .with_style(
                        SvgTextMetrics::body(&self.theme)
                            .to_style()
                            .with_attr("font-size", "16")
                            .with_attr("fill", self.theme.tokens.text_muted.clone()),
                    ),
            ))
            .to_document())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgAntResultPreset {
    pub title: String,
    pub subtitle: String,
    pub theme: SvgTheme,
    pub tone: SvgComponentTone,
    pub size: SvgComponentSize,
    pub width: f32,
}

impl Default for SvgAntResultPreset {
    fn default() -> Self {
        Self {
            title: "Payment completed".into(),
            subtitle: "The invoice has been settled and the receipt is ready for export.".into(),
            theme: SvgTheme::ant_default(),
            tone: SvgComponentTone::Success,
            size: SvgComponentSize::Middle,
            width: 360.0,
        }
    }
}

impl SvgAntResultPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let mut scene = SvgComponentScene::new(self.width, 190.0)?;
        scene = scene.with_node(SvgDocumentNode::Path(
            SvgPathArtifact::new(
                None,
                circle_path(SvgPoint::new(self.width * 0.5, 44.0), 28.0)?,
                true,
            )
            .with_attr(
                "fill",
                self.theme.tone_fill(
                    self.tone,
                    SvgComponentVariant::Solid,
                    SvgComponentState::Selected,
                ),
            ),
        ));
        scene = scene.with_node(SvgDocumentNode::Text(
            SvgTextNode::new(self.width * 0.5, 54.0, "\u{2713}")
                .with_anchor(SvgTextAnchor::Middle)
                .with_style(
                    SvgTextMetrics::heading(&self.theme)
                        .to_style()
                        .with_attr(
                            "fill",
                            self.theme.tone_text(
                                self.tone,
                                SvgComponentVariant::Solid,
                                SvgComponentState::Selected,
                            ),
                        )
                        .with_attr("font-size", "30"),
                ),
        ));
        scene = scene.with_node(SvgDocumentNode::Text(
            SvgTextNode::new(self.width * 0.5, 104.0, self.title.clone())
                .with_anchor(SvgTextAnchor::Middle)
                .with_style(
                    SvgTextMetrics::heading(&self.theme)
                        .to_style()
                        .with_attr("font-size", "24"),
                ),
        ));
        scene = scene.with_node(text_block(
            32.0,
            132.0,
            self.width - 64.0,
            &self.subtitle,
            &SvgTextMetrics::body(&self.theme),
            Some("result-copy"),
        ));
        Ok(scene.to_document())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgAntResultDetailPreset {
    pub title: String,
    pub subtitle: String,
    pub details: Vec<(String, String)>,
    pub theme: SvgTheme,
    pub tone: SvgComponentTone,
    pub size: SvgComponentSize,
    pub width: f32,
}

impl Default for SvgAntResultDetailPreset {
    fn default() -> Self {
        Self {
            title: "Release completed".into(),
            subtitle:
                "The deployment finished successfully and the detailed output is available below."
                    .into(),
            details: vec![
                ("Version".into(), "2026.03.15".into()),
                ("Region".into(), "eu-central".into()),
                ("Operator".into(), "svg-system-bot".into()),
            ],
            theme: SvgTheme::ant_default(),
            tone: SvgComponentTone::Success,
            size: SvgComponentSize::Middle,
            width: 420.0,
        }
    }
}

impl SvgAntResultDetailPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let row_h = 28.0;
        let detail_h = self.details.len().max(1) as f32 * row_h + 20.0;
        let total_h = 220.0 + detail_h;
        let mut scene = SvgComponentScene::new(self.width, total_h)?;
        let center = self.width * 0.5;
        scene = scene.with_node(SvgDocumentNode::Path(
            SvgPathArtifact::new(None, circle_path(SvgPoint::new(center, 42.0), 26.0)?, true)
                .with_attr(
                    "fill",
                    self.theme.tone_fill(
                        self.tone,
                        SvgComponentVariant::Solid,
                        SvgComponentState::Selected,
                    ),
                )
                .with_attr(
                    "stroke",
                    self.theme.tone_border(
                        self.tone,
                        SvgComponentVariant::Solid,
                        SvgComponentState::Selected,
                    ),
                ),
        ));
        scene = scene.with_node(SvgDocumentNode::Text(
            SvgTextNode::new(center, 51.0, "\u{2713}")
                .with_anchor(SvgTextAnchor::Middle)
                .with_style(
                    SvgTextMetrics::heading(&self.theme)
                        .to_style()
                        .with_attr("font-size", "28")
                        .with_attr(
                            "fill",
                            self.theme.tone_text(
                                self.tone,
                                SvgComponentVariant::Solid,
                                SvgComponentState::Selected,
                            ),
                        ),
                ),
        ));
        scene = scene.with_node(SvgDocumentNode::Text(
            SvgTextNode::new(center, 98.0, self.title.clone())
                .with_anchor(SvgTextAnchor::Middle)
                .with_style(
                    SvgTextMetrics::heading(&self.theme)
                        .to_style()
                        .with_attr("font-size", "22"),
                ),
        ));
        scene = scene.with_node(text_block(
            40.0,
            122.0,
            self.width - 80.0,
            &self.subtitle,
            &SvgTextMetrics::body(&self.theme),
            Some("result-detail-copy"),
        ));
        let box_y = 192.0;
        scene = scene.with_node(SvgDocumentNode::Path(
            SvgPathArtifact::new(
                None,
                rounded_rect_path(
                    SvgRect::new(18.0, box_y, self.width - 36.0, detail_h),
                    self.theme.corner_radius_for_size(self.size),
                )?,
                true,
            )
            .with_attr("fill", self.theme.tokens.surface.clone())
            .with_attr("stroke", self.theme.tokens.border.clone()),
        ));
        for (idx, (label, value)) in self.details.iter().enumerate() {
            let y = box_y + 22.0 + idx as f32 * row_h;
            scene = scene.with_node(SvgDocumentNode::Text(
                SvgTextNode::new(32.0, y, label.clone()).with_style(
                    SvgTextMetrics::caption(&self.theme)
                        .to_style()
                        .with_attr("fill", self.theme.tokens.text_muted.clone()),
                ),
            ));
            scene = scene.with_node(SvgDocumentNode::Text(
                SvgTextNode::new(self.width - 32.0, y, value.clone())
                    .with_anchor(SvgTextAnchor::End)
                    .with_style(
                        SvgTextMetrics::body(&self.theme)
                            .to_style()
                            .with_attr("font-size", "13")
                            .with_attr("font-weight", "600"),
                    ),
            ));
            if idx + 1 != self.details.len() {
                scene = scene.with_node(SvgDocumentNode::Path(
                    SvgPathArtifact::new(
                        None,
                        serialize_path_commands(
                            &[
                                SvgPathCommand::MoveTo(SvgPoint::new(28.0, y + 10.0)),
                                SvgPathCommand::LineTo(SvgPoint::new(self.width - 28.0, y + 10.0)),
                            ],
                            SvgPathWriteCfg::default(),
                        )?,
                        false,
                    )
                    .with_attr("fill", "none")
                    .with_attr("stroke", self.theme.tokens.border_soft.clone())
                    .with_attr("stroke-width", "1"),
                ));
            }
        }
        Ok(scene.to_document())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgAntSkeletonPreset {
    pub rows: usize,
    pub avatar: bool,
    pub active: bool,
    pub theme: SvgTheme,
    pub width: f32,
}

impl Default for SvgAntSkeletonPreset {
    fn default() -> Self {
        Self {
            rows: 3,
            avatar: true,
            active: true,
            theme: SvgTheme::ant_default(),
            width: 320.0,
        }
    }
}

impl SvgAntSkeletonPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let h = 22.0 + self.rows.max(1) as f32 * 18.0 + if self.avatar { 28.0 } else { 0.0 };
        let mut group = SvgGroupNode::new(Vec::new());
        let shimmer = if self.active { "0.72" } else { "1" };
        if self.avatar {
            group.children.push(SvgDocumentNode::Path(
                SvgPathArtifact::new(None, circle_path(SvgPoint::new(20.0, 20.0), 16.0)?, true)
                    .with_attr("fill", self.theme.tokens.background_alt.clone())
                    .with_attr("opacity", shimmer),
            ));
        }
        let start_x = if self.avatar { 48.0 } else { 0.0 };
        for i in 0..self.rows.max(1) {
            let w = if i + 1 == self.rows.max(1) {
                self.width * 0.58
            } else {
                self.width - start_x
            };
            let y = 6.0 + i as f32 * 22.0 + if self.avatar { 6.0 } else { 0.0 };
            group.children.push(SvgDocumentNode::Path(
                SvgPathArtifact::new(
                    None,
                    rounded_rect_path(SvgRect::new(start_x, y, w - 8.0, 12.0), 6.0)?,
                    true,
                )
                .with_attr("fill", self.theme.tokens.background_alt.clone())
                .with_attr("opacity", shimmer),
            ));
        }
        Ok(SvgComponentScene::new(self.width, h)?
            .with_node(SvgDocumentNode::Group(group))
            .to_document())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgAntSpinPreset {
    pub theme: SvgTheme,
    pub tone: SvgComponentTone,
    pub size: f32,
    pub active: bool,
}

impl Default for SvgAntSpinPreset {
    fn default() -> Self {
        Self {
            theme: SvgTheme::ant_default(),
            tone: SvgComponentTone::Primary,
            size: 40.0,
            active: true,
        }
    }
}

impl SvgAntSpinPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let r = self.size * 0.5;
        let center = SvgPoint::new(r, r);
        let dot_r = (self.size * 0.08).max(2.0);
        let mut group = SvgGroupNode::new(Vec::new());
        for idx in 0..8 {
            let angle = std::f32::consts::TAU * idx as f32 / 8.0;
            let point = SvgPoint::new(
                center.x + angle.cos() * (self.size * 0.32),
                center.y + angle.sin() * (self.size * 0.32),
            );
            let dot = SvgPathArtifact::new(None, circle_path(point, dot_r)?, true)
                .with_attr("fill", self.theme.tone_base(self.tone))
                .with_attr("opacity", format_num(0.22 + idx as f32 * 0.09, 2));
            let dot_node = SvgDocumentNode::Path(dot);
            if self.active {
                let wrapper = SvgGroupNode::new(vec![dot_node]).with_style(
                    SvgNodeStyle::new().with_animation(
                        SvgAnimation::transform("rotate", "1s")
                            .with_values(["0 20 20", "360 20 20"])
                            .with_repeat(SvgAnimationRepeat::Indefinite),
                    ),
                );
                group.children.push(SvgDocumentNode::Group(wrapper));
            } else {
                group.children.push(dot_node);
            }
        }
        Ok(SvgComponentScene::new(self.size, self.size)?
            .with_node(SvgDocumentNode::Group(group))
            .to_document())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgAntPopconfirmPreset {
    pub title: String,
    pub description: String,
    pub theme: SvgTheme,
    pub tone: SvgComponentTone,
    pub width: f32,
}

impl Default for SvgAntPopconfirmPreset {
    fn default() -> Self {
        Self {
            title: "Delete release candidate?".to_string(),
            description: "This removes the current preview artifact and cannot be undone."
                .to_string(),
            theme: SvgTheme::ant_default(),
            tone: SvgComponentTone::Danger,
            width: 300.0,
        }
    }
}

impl SvgAntPopconfirmPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let metrics = SvgTextMetrics::caption(&self.theme);
        let lines = wrap_text_lines(&self.description, self.width - 56.0, &metrics);
        let h = 104.0 + lines.len().max(1) as f32 * metrics.line_height;
        let mut defs = SvgDefs::default();
        defs.filters
            .push(soft_blur_filter("ant-popconfirm-shadow", 5.0));
        let bubble_h = h - 10.0;
        let surface = SvgPathArtifact::new(
            None,
            rounded_rect_path(SvgRect::new(0.0, 0.0, self.width, bubble_h), 12.0)?,
            true,
        )
        .with_attr("fill", self.theme.tokens.surface.clone())
        .with_attr("stroke", self.theme.tokens.border.clone())
        .with_attr("filter", "url(#ant-popconfirm-shadow)");
        let warn = SvgPathArtifact::new(None, circle_path(SvgPoint::new(22.0, 24.0), 8.0)?, true)
            .with_attr("fill", self.theme.tone_base(self.tone))
            .with_attr("opacity", "0.14")
            .with_attr("stroke", self.theme.tone_base(self.tone));
        let cancel = SvgPathArtifact::new(
            None,
            rounded_rect_path(SvgRect::new(self.width - 182.0, h - 42.0, 74.0, 30.0), 8.0)?,
            true,
        )
        .with_attr("fill", self.theme.tokens.surface_alt.clone())
        .with_attr("stroke", self.theme.tokens.border.clone());
        let ok = SvgPathArtifact::new(
            None,
            rounded_rect_path(SvgRect::new(self.width - 96.0, h - 42.0, 74.0, 30.0), 8.0)?,
            true,
        )
        .with_attr(
            "fill",
            self.theme.tone_fill(
                self.tone,
                SvgComponentVariant::Solid,
                SvgComponentState::Default,
            ),
        )
        .with_attr(
            "stroke",
            self.theme.tone_border(
                self.tone,
                SvgComponentVariant::Solid,
                SvgComponentState::Default,
            ),
        );
        Ok(SvgComponentScene::new(self.width, h)?
            .with_defs(defs)
            .with_node(SvgDocumentNode::Path(surface))
            .with_node(SvgDocumentNode::Path(warn))
            .with_node(SvgDocumentNode::Text(
                SvgTextNode::new(40.0, 27.0, self.title.clone()).with_style(
                    SvgTextMetrics::body(&self.theme)
                        .to_style()
                        .with_attr("font-size", "14")
                        .with_attr("font-weight", "700"),
                ),
            ))
            .with_node(text_block(
                40.0,
                50.0,
                self.width - 56.0,
                &self.description,
                &metrics,
                Some("ant-popconfirm-copy"),
            ))
            .with_node(SvgDocumentNode::Path(cancel))
            .with_node(SvgDocumentNode::Path(ok))
            .with_node(SvgDocumentNode::Text(
                SvgTextNode::new(self.width - 145.0, h - 23.0, "Cancel")
                    .with_anchor(SvgTextAnchor::Middle)
                    .with_style(
                        SvgTextMetrics::body(&self.theme)
                            .to_style()
                            .with_attr("font-size", "12")
                            .with_attr("font-weight", "600"),
                    ),
            ))
            .with_node(SvgDocumentNode::Text(
                SvgTextNode::new(self.width - 59.0, h - 23.0, "Delete")
                    .with_anchor(SvgTextAnchor::Middle)
                    .with_style(
                        SvgTextMetrics::body(&self.theme)
                            .to_style()
                            .with_attr("font-size", "12")
                            .with_attr("font-weight", "700")
                            .with_attr(
                                "fill",
                                self.theme.tone_text(
                                    self.tone,
                                    SvgComponentVariant::Solid,
                                    SvgComponentState::Default,
                                ),
                            ),
                    ),
            ))
            .to_document())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgAntWatermarkPreset {
    pub text: String,
    pub theme: SvgTheme,
    pub width: f32,
    pub height: f32,
}

impl Default for SvgAntWatermarkPreset {
    fn default() -> Self {
        Self {
            text: "CONFIDENTIAL".to_string(),
            theme: SvgTheme::ant_default(),
            width: 420.0,
            height: 220.0,
        }
    }
}

impl SvgAntWatermarkPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let mut scene =
            SvgComponentScene::new(self.width, self.height)?.with_node(SvgDocumentNode::Path(
                SvgPathArtifact::new(
                    None,
                    rounded_rect_path(SvgRect::new(0.0, 0.0, self.width, self.height), 12.0)?,
                    true,
                )
                .with_attr("fill", self.theme.tokens.surface.clone()),
            ));
        for row in 0..3 {
            for col in 0..3 {
                let x = 60.0 + col as f32 * 120.0;
                let y = 60.0 + row as f32 * 56.0;
                scene =
                    scene.with_node(SvgDocumentNode::Group(
                        SvgGroupNode::new(vec![SvgDocumentNode::Text(
                            SvgTextNode::new(x, y, self.text.clone())
                                .with_anchor(SvgTextAnchor::Middle)
                                .with_style(
                                    SvgTextMetrics::body(&self.theme)
                                        .to_style()
                                        .with_attr("font-size", "18")
                                        .with_attr("font-weight", "700")
                                        .with_attr("fill", self.theme.tokens.text_muted.clone())
                                        .with_attr("opacity", "0.15"),
                                ),
                        )])
                        .with_style(SvgNodeStyle::new().with_transform(
                            format!("rotate(-24 {} {})", format_num(x, 2), format_num(y, 2)),
                        )),
                    ));
            }
        }
        Ok(scene.to_document())
    }
}
