use crate::ui::avatar::SvgAvatarPreset;
use crate::ui::badge::SvgBadgePreset;
use crate::ui::card::SvgCardPreset;
use crate::ui::core::*;
use crate::ui::helpers::*;
use crate::ui::progress::SvgProgressBarPreset;
use crate::{
    SvgComponentSize, SvgComponentState, SvgComponentTone, SvgComponentVariant, SvgSurfaceStyle,
    SvgTheme,
};
use crate::{
    SvgDefs, SvgDocument, SvgDocumentNode, SvgError, SvgGroupNode, SvgPathArtifact, SvgPathCommand,
    SvgPathWriteCfg, SvgPoint, SvgTextAnchor, SvgTextNode, format_num, serialize_path_commands,
};

#[derive(Clone, Debug, PartialEq)]
pub struct SvgAntTablePreset {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<String>>,
    pub theme: SvgTheme,
    pub tone: SvgComponentTone,
    pub variant: SvgComponentVariant,
    pub size: SvgComponentSize,
    pub zebra: bool,
    pub width: f32,
}

impl Default for SvgAntTablePreset {
    fn default() -> Self {
        Self {
            columns: vec!["Name".into(), "Role".into(), "Status".into()],
            rows: vec![
                vec!["Amina".into(), "Design Ops".into(), "Active".into()],
                vec!["Yusuf".into(), "Frontend".into(), "Review".into()],
                vec!["Lina".into(), "Analytics".into(), "Blocked".into()],
            ],
            theme: SvgTheme::ant_default(),
            tone: SvgComponentTone::Primary,
            variant: SvgComponentVariant::Outlined,
            size: SvgComponentSize::Middle,
            zebra: true,
            width: 540.0,
        }
    }
}

impl SvgAntTablePreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let row_h = self.theme.control_height(self.size) + 12.0;
        let header_h = row_h;
        let total_h = header_h + row_h * self.rows.len() as f32 + 16.0;
        let cols = self.columns.len().max(1) as f32;
        let col_w = self.width / cols;
        let mut group = SvgGroupNode::new(Vec::new());
        group.children.push(SvgDocumentNode::Path(
            SvgPathArtifact::new(
                None,
                rounded_rect_path(
                    SvgRect::new(0.0, 0.0, self.width, total_h),
                    self.theme.corner_radius_for_size(self.size),
                )?,
                true,
            )
            .with_attr(
                "fill",
                self.theme.tone_fill(
                    SvgComponentTone::Default,
                    SvgComponentVariant::Filled,
                    SvgComponentState::Default,
                ),
            )
            .with_attr(
                "stroke",
                self.theme
                    .tone_border(self.tone, self.variant, SvgComponentState::Default),
            ),
        ));
        group.children.push(SvgDocumentNode::Path(
            SvgPathArtifact::new(
                None,
                rounded_rect_path(
                    SvgRect::new(0.0, 0.0, self.width, header_h),
                    self.theme.corner_radius_for_size(self.size),
                )?,
                true,
            )
            .with_attr("fill", self.theme.tokens.background_alt.clone()),
        ));
        for (idx, col) in self.columns.iter().enumerate() {
            let x = idx as f32 * col_w;
            if idx > 0 {
                group.children.push(SvgDocumentNode::Path(
                    SvgPathArtifact::new(
                        None,
                        serialize_path_commands(
                            &[
                                SvgPathCommand::MoveTo(SvgPoint::new(x, 0.0)),
                                SvgPathCommand::LineTo(SvgPoint::new(x, total_h)),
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
            group.children.push(SvgDocumentNode::Text(
                SvgTextNode::new(x + 16.0, header_h * 0.62, col.clone()).with_style(
                    SvgTextMetrics::caption(&self.theme)
                        .to_style()
                        .with_attr("fill", self.theme.tokens.text.clone())
                        .with_attr(
                            "font-size",
                            format_num(self.theme.font_size_for_size(self.size), 2),
                        )
                        .with_attr("font-weight", "700"),
                ),
            ));
        }
        for (row_idx, row) in self.rows.iter().enumerate() {
            let y = header_h + row_idx as f32 * row_h;
            if self.zebra && row_idx % 2 == 1 {
                group.children.push(SvgDocumentNode::Path(
                    SvgPathArtifact::new(
                        None,
                        rounded_rect_path(SvgRect::new(0.0, y, self.width, row_h), 0.0)?,
                        true,
                    )
                    .with_attr("fill", self.theme.tokens.background_alt.clone())
                    .with_attr("opacity", "0.55"),
                ));
            }
            group.children.push(SvgDocumentNode::Path(
                SvgPathArtifact::new(
                    None,
                    serialize_path_commands(
                        &[
                            SvgPathCommand::MoveTo(SvgPoint::new(0.0, y)),
                            SvgPathCommand::LineTo(SvgPoint::new(self.width, y)),
                        ],
                        SvgPathWriteCfg::default(),
                    )?,
                    false,
                )
                .with_attr("fill", "none")
                .with_attr("stroke", self.theme.tokens.border_soft.clone())
                .with_attr("stroke-width", "1"),
            ));
            for (col_idx, value) in row.iter().enumerate() {
                let x = col_idx as f32 * col_w;
                group.children.push(SvgDocumentNode::Text(
                    SvgTextNode::new(x + 16.0, y + row_h * 0.62, value.clone()).with_style(
                        SvgTextMetrics::body(&self.theme).to_style().with_attr(
                            "font-size",
                            format_num(self.theme.font_size_for_size(self.size), 2),
                        ),
                    ),
                ));
            }
        }
        Ok(SvgComponentScene::new(self.width, total_h)?
            .with_node(SvgDocumentNode::Group(group))
            .to_document())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgAntListPreset {
    pub title: Option<String>,
    pub items: Vec<String>,
    pub theme: SvgTheme,
    pub width: f32,
    pub size: SvgComponentSize,
}

impl Default for SvgAntListPreset {
    fn default() -> Self {
        Self {
            title: Some("Recent activity".to_string()),
            items: vec![
                "Token palette synchronized".to_string(),
                "SVG icon set published".to_string(),
                "Portal runtime upgraded".to_string(),
            ],
            theme: SvgTheme::ant_default(),
            width: 360.0,
            size: SvgComponentSize::Middle,
        }
    }
}

impl SvgAntListPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let row_h = self.theme.control_height(self.size) + 4.0;
        let head_h = if self.title.is_some() { 36.0 } else { 10.0 };
        let height = head_h + self.items.len().max(1) as f32 * row_h + 10.0;
        let mut scene =
            SvgComponentScene::new(self.width, height)?.with_node(SvgDocumentNode::Path(
                SvgPathArtifact::new(
                    None,
                    rounded_rect_path(
                        SvgRect::new(0.0, 0.0, self.width, height),
                        self.theme.corner_radius_for_size(self.size),
                    )?,
                    true,
                )
                .with_attr("fill", self.theme.tokens.surface.clone())
                .with_attr("stroke", self.theme.tokens.border.clone()),
            ));
        if let Some(title) = &self.title {
            scene = scene.with_node(SvgDocumentNode::Text(
                SvgTextNode::new(18.0, 24.0, title.clone()).with_style(
                    SvgTextMetrics::body(&self.theme)
                        .to_style()
                        .with_attr("font-weight", "600"),
                ),
            ));
        }
        for (idx, item) in self.items.iter().enumerate() {
            let y = head_h + idx as f32 * row_h;
            scene = scene.with_node(SvgDocumentNode::Path(
                SvgPathArtifact::new(
                    None,
                    circle_path(SvgPoint::new(22.0, y + row_h * 0.46), 3.0)?,
                    true,
                )
                .with_attr("fill", self.theme.tokens.accent.clone()),
            ));
            scene = scene.with_node(SvgDocumentNode::Text(
                SvgTextNode::new(34.0, y + row_h * 0.56, item.clone()).with_style(
                    SvgTextMetrics::body(&self.theme).to_style().with_attr(
                        "font-size",
                        format_num(self.theme.font_size_for_size(self.size), 2),
                    ),
                ),
            ));
            if idx + 1 != self.items.len() {
                scene = scene.with_node(SvgDocumentNode::Path(
                    SvgPathArtifact::new(
                        None,
                        serialize_path_commands(
                            &[
                                SvgPathCommand::MoveTo(SvgPoint::new(18.0, y + row_h - 1.0)),
                                SvgPathCommand::LineTo(SvgPoint::new(
                                    self.width - 18.0,
                                    y + row_h - 1.0,
                                )),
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
pub struct SvgAntCardPreset {
    pub title: String,
    pub body: String,
    pub theme: SvgTheme,
    pub tone: SvgComponentTone,
    pub variant: SvgComponentVariant,
    pub size: SvgComponentSize,
    pub width: f32,
    pub height: f32,
}

impl Default for SvgAntCardPreset {
    fn default() -> Self {
        Self {
            title: "Quarterly performance".into(),
            body: "A neutral enterprise card with SVG-native tokens, typed copy layout, and reusable action affordances.".into(),
            theme: SvgTheme::ant_default(),
            tone: SvgComponentTone::Primary,
            variant: SvgComponentVariant::Filled,
            size: SvgComponentSize::Middle,
            width: 340.0,
            height: 220.0,
        }
    }
}

impl SvgAntCardPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        SvgCardPreset {
            title: self.title.clone(),
            body: self.body.clone(),
            theme: self.theme.clone(),
            surface_style: SvgSurfaceStyle::Flatish,
            width: self.width,
            height: self.height,
        }
        .to_document()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgAntBadgePreset {
    pub text: String,
    pub theme: SvgTheme,
    pub tone: SvgComponentTone,
    pub variant: SvgComponentVariant,
    pub size: SvgComponentSize,
    pub state: SvgComponentState,
    pub width: f32,
    pub height: f32,
}

impl Default for SvgAntBadgePreset {
    fn default() -> Self {
        Self {
            text: "Beta".into(),
            theme: SvgTheme::ant_default(),
            tone: SvgComponentTone::Primary,
            variant: SvgComponentVariant::Solid,
            size: SvgComponentSize::Small,
            state: SvgComponentState::Default,
            width: 92.0,
            height: 30.0,
        }
    }
}

impl SvgAntBadgePreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let node = SvgBadgePreset {
            text: self.text.clone(),
            theme: self.theme.clone(),
            state: self.state,
            width: self.width,
            height: self.height,
        }
        .to_node()?;
        Ok(SvgComponentScene::new(self.width, self.height)?
            .with_node(node)
            .to_document())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgAntAvatarPreset {
    pub initials: String,
    pub theme: SvgTheme,
    pub tone: SvgComponentTone,
    pub size: SvgComponentSize,
    pub width: f32,
    pub height: f32,
}

impl Default for SvgAntAvatarPreset {
    fn default() -> Self {
        Self {
            initials: "AG".into(),
            theme: SvgTheme::ant_default(),
            tone: SvgComponentTone::Primary,
            size: SvgComponentSize::Middle,
            width: 64.0,
            height: 64.0,
        }
    }
}

impl SvgAntAvatarPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        SvgAvatarPreset {
            initials: self.initials.clone(),
            theme: self.theme.clone(),
            size: self.width.min(self.height),
            ring_progress: Some(0.72),
        }
        .to_document()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgAntStatisticPreset {
    pub title: String,
    pub value: String,
    pub suffix: Option<String>,
    pub trend_up: bool,
    pub theme: SvgTheme,
    pub width: f32,
}

impl Default for SvgAntStatisticPreset {
    fn default() -> Self {
        Self {
            title: "Conversion".to_string(),
            value: "12.8".to_string(),
            suffix: Some("%".to_string()),
            trend_up: true,
            theme: SvgTheme::ant_default(),
            width: 220.0,
        }
    }
}

impl SvgAntStatisticPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let trend = if self.trend_up {
            self.theme.tokens.success.clone()
        } else {
            self.theme.tokens.danger.clone()
        };
        let mut scene = SvgComponentScene::new(self.width, 88.0)?;
        scene = scene.with_node(SvgDocumentNode::Text(
            SvgTextNode::new(0.0, 14.0, self.title.clone()).with_style(
                SvgTextMetrics::caption(&self.theme)
                    .to_style()
                    .with_attr("fill", self.theme.tokens.text_muted.clone()),
            ),
        ));
        scene = scene.with_node(SvgDocumentNode::Text(
            SvgTextNode::new(0.0, 52.0, self.value.clone()).with_style(
                SvgTextMetrics::heading(&self.theme)
                    .to_style()
                    .with_attr("font-size", "34")
                    .with_attr("font-weight", "700"),
            ),
        ));
        if let Some(suffix) = &self.suffix {
            scene = scene.with_node(SvgDocumentNode::Text(
                SvgTextNode::new(
                    estimate_text_width(&self.value, &SvgTextMetrics::heading(&self.theme)) + 8.0,
                    52.0,
                    suffix.clone(),
                )
                .with_style(
                    SvgTextMetrics::body(&self.theme)
                        .to_style()
                        .with_attr("font-size", "18")
                        .with_attr("fill", self.theme.tokens.text_muted.clone()),
                ),
            ));
        }
        let arrow = if self.trend_up {
            "\u{2197}"
        } else {
            "\u{2198}"
        };
        scene = scene.with_node(SvgDocumentNode::Text(
            SvgTextNode::new(0.0, 76.0, format!("{arrow} 2.4%")).with_style(
                SvgTextMetrics::caption(&self.theme)
                    .to_style()
                    .with_attr("fill", trend),
            ),
        ));
        Ok(scene.to_document())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgAntDescriptionsPreset {
    pub title: Option<String>,
    pub items: Vec<(String, String)>,
    pub theme: SvgTheme,
    pub width: f32,
    pub columns: usize,
}

impl Default for SvgAntDescriptionsPreset {
    fn default() -> Self {
        Self {
            title: Some("Deployment".to_string()),
            items: vec![
                ("Service".to_string(), "svg".to_string()),
                ("Environment".to_string(), "staging".to_string()),
                ("Version".to_string(), "0.7.3".to_string()),
                ("Owner".to_string(), "design-systems".to_string()),
            ],
            theme: SvgTheme::ant_default(),
            width: 420.0,
            columns: 2,
        }
    }
}

impl SvgAntDescriptionsPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let cols = self.columns.max(1);
        let rows = self.items.len().div_ceil(cols);
        let head_h = if self.title.is_some() { 34.0 } else { 8.0 };
        let row_h = 44.0;
        let height = head_h + rows as f32 * row_h + 8.0;
        let cell_w = (self.width - 24.0) / cols as f32;
        let mut scene = SvgComponentScene::new(self.width, height)?;
        if let Some(title) = &self.title {
            scene = scene.with_node(SvgDocumentNode::Text(
                SvgTextNode::new(0.0, 24.0, title.clone()).with_style(
                    SvgTextMetrics::body(&self.theme)
                        .to_style()
                        .with_attr("font-weight", "600"),
                ),
            ));
        }
        for (idx, (label, value)) in self.items.iter().enumerate() {
            let row = idx / cols;
            let col = idx % cols;
            let x = 8.0 + col as f32 * cell_w;
            let y = head_h + row as f32 * row_h;
            scene = scene.with_node(SvgDocumentNode::Text(
                SvgTextNode::new(x, y + 12.0, label.clone()).with_style(
                    SvgTextMetrics::caption(&self.theme)
                        .to_style()
                        .with_attr("fill", self.theme.tokens.text_muted.clone()),
                ),
            ));
            scene = scene.with_node(SvgDocumentNode::Text(
                SvgTextNode::new(x, y + 30.0, value.clone()).with_style(
                    SvgTextMetrics::body(&self.theme)
                        .to_style()
                        .with_attr("font-weight", "600"),
                ),
            ));
        }
        for r in 0..rows.saturating_sub(1) {
            let y = head_h + (r + 1) as f32 * row_h - 4.0;
            scene = scene.with_node(SvgDocumentNode::Path(
                SvgPathArtifact::new(
                    None,
                    serialize_path_commands(
                        &[
                            SvgPathCommand::MoveTo(SvgPoint::new(0.0, y)),
                            SvgPathCommand::LineTo(SvgPoint::new(self.width, y)),
                        ],
                        SvgPathWriteCfg::default(),
                    )?,
                    false,
                )
                .with_attr("fill", "none")
                .with_attr("stroke", self.theme.tokens.border_soft.clone()),
            ));
        }
        Ok(scene.to_document())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgAntCalendarPreset {
    pub month_label: String,
    pub theme: SvgTheme,
    pub tone: SvgComponentTone,
    pub selected_day: usize,
    pub width: f32,
    pub height: f32,
}

impl Default for SvgAntCalendarPreset {
    fn default() -> Self {
        Self {
            month_label: "March 2026".to_string(),
            theme: SvgTheme::ant_default(),
            tone: SvgComponentTone::Primary,
            selected_day: 15,
            width: 360.0,
            height: 300.0,
        }
    }
}

impl SvgAntCalendarPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let outer = SvgPathArtifact::new(
            None,
            rounded_rect_path(SvgRect::new(0.0, 0.0, self.width, self.height), 12.0)?,
            true,
        )
        .with_attr("fill", self.theme.tokens.surface.clone())
        .with_attr("stroke", self.theme.tokens.border.clone());
        let weekdays = ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"];
        let start_y = 64.0;
        let cell_w = (self.width - 24.0) / 7.0;
        let cell_h = (self.height - start_y - 12.0) / 6.0;
        let mut scene = SvgComponentScene::new(self.width, self.height)?
            .with_node(SvgDocumentNode::Path(outer))
            .with_node(SvgDocumentNode::Text(
                SvgTextNode::new(18.0, 30.0, self.month_label.clone()).with_style(
                    SvgTextMetrics::body(&self.theme)
                        .to_style()
                        .with_attr("font-size", "16")
                        .with_attr("font-weight", "700"),
                ),
            ));
        for (idx, label) in weekdays.iter().enumerate() {
            scene = scene.with_node(SvgDocumentNode::Text(
                SvgTextNode::new(12.0 + idx as f32 * cell_w + cell_w * 0.5, 52.0, *label)
                    .with_anchor(SvgTextAnchor::Middle)
                    .with_style(SvgTextMetrics::caption(&self.theme).to_style()),
            ));
        }
        for day in 1..=31usize {
            let idx = day - 1 + 1; // Monday-ish offset
            let row = idx / 7;
            let col = idx % 7;
            let x = 12.0 + col as f32 * cell_w;
            let y = start_y + row as f32 * cell_h;
            if day == self.selected_day {
                scene = scene.with_node(SvgDocumentNode::Path(
                    SvgPathArtifact::new(
                        None,
                        rounded_rect_path(
                            SvgRect::new(x + 4.0, y + 4.0, cell_w - 8.0, cell_h - 8.0),
                            8.0,
                        )?,
                        true,
                    )
                    .with_attr(
                        "fill",
                        self.theme.tone_fill(
                            self.tone,
                            SvgComponentVariant::Filled,
                            SvgComponentState::Selected,
                        ),
                    )
                    .with_attr(
                        "stroke",
                        self.theme.tone_border(
                            self.tone,
                            SvgComponentVariant::Filled,
                            SvgComponentState::Selected,
                        ),
                    ),
                ));
            }
            scene = scene.with_node(SvgDocumentNode::Text(
                SvgTextNode::new(x + cell_w * 0.5, y + cell_h * 0.58, format!("{day}"))
                    .with_anchor(SvgTextAnchor::Middle)
                    .with_style(
                        SvgTextMetrics::body(&self.theme)
                            .to_style()
                            .with_attr("font-size", "13")
                            .with_attr(
                                "font-weight",
                                if day == self.selected_day {
                                    "700"
                                } else {
                                    "500"
                                },
                            )
                            .with_attr(
                                "fill",
                                if day == self.selected_day {
                                    self.theme.tone_text(
                                        self.tone,
                                        SvgComponentVariant::Filled,
                                        SvgComponentState::Selected,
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

#[derive(Clone, Debug, PartialEq)]
pub struct SvgAntCarouselPreset {
    pub title: String,
    pub slides: usize,
    pub active_index: usize,
    pub theme: SvgTheme,
    pub tone: SvgComponentTone,
    pub width: f32,
    pub height: f32,
}

impl Default for SvgAntCarouselPreset {
    fn default() -> Self {
        Self {
            title: "Carousel".to_string(),
            slides: 4,
            active_index: 1,
            theme: SvgTheme::ant_default(),
            tone: SvgComponentTone::Primary,
            width: 360.0,
            height: 220.0,
        }
    }
}

impl SvgAntCarouselPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let surface = SvgPathArtifact::new(
            None,
            rounded_rect_path(SvgRect::new(0.0, 0.0, self.width, self.height), 16.0)?,
            true,
        )
        .with_attr("fill", self.theme.tokens.surface.clone())
        .with_attr("stroke", self.theme.tokens.border.clone());
        let slide = SvgPathArtifact::new(
            None,
            rounded_rect_path(
                SvgRect::new(20.0, 24.0, self.width - 40.0, self.height - 72.0),
                14.0,
            )?,
            true,
        )
        .with_attr(
            "fill",
            self.theme.tone_fill(
                self.tone,
                SvgComponentVariant::Filled,
                SvgComponentState::Default,
            ),
        )
        .with_attr(
            "stroke",
            self.theme.tone_border(
                self.tone,
                SvgComponentVariant::Filled,
                SvgComponentState::Default,
            ),
        );
        let left = SvgPathArtifact::new(
            None,
            rounded_rect_path(
                SvgRect::new(16.0, self.height * 0.5 - 18.0, 28.0, 36.0),
                14.0,
            )?,
            true,
        )
        .with_attr("fill", self.theme.tokens.background_alt.clone())
        .with_attr("stroke", self.theme.tokens.border.clone());
        let right = SvgPathArtifact::new(
            None,
            rounded_rect_path(
                SvgRect::new(self.width - 44.0, self.height * 0.5 - 18.0, 28.0, 36.0),
                14.0,
            )?,
            true,
        )
        .with_attr("fill", self.theme.tokens.background_alt.clone())
        .with_attr("stroke", self.theme.tokens.border.clone());
        let mut scene = SvgComponentScene::new(self.width, self.height)?
            .with_node(SvgDocumentNode::Path(surface))
            .with_node(SvgDocumentNode::Path(slide))
            .with_node(SvgDocumentNode::Path(left))
            .with_node(SvgDocumentNode::Path(right))
            .with_node(SvgDocumentNode::Text(
                SvgTextNode::new(self.width * 0.5, 54.0, self.title.clone())
                    .with_anchor(SvgTextAnchor::Middle)
                    .with_style(
                        SvgTextMetrics::heading(&self.theme)
                            .to_style()
                            .with_attr("font-size", "20")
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
                SvgTextNode::new(30.0, self.height * 0.5 + 6.0, "\u{2039}").with_style(
                    SvgTextMetrics::heading(&self.theme)
                        .to_style()
                        .with_attr("font-size", "18"),
                ),
            ))
            .with_node(SvgDocumentNode::Text(
                SvgTextNode::new(self.width - 34.0, self.height * 0.5 + 6.0, "\u{203a}")
                    .with_style(
                        SvgTextMetrics::heading(&self.theme)
                            .to_style()
                            .with_attr("font-size", "18"),
                    ),
            ));
        let dots = self.slides.max(1);
        let total_w = dots as f32 * 14.0 - 6.0;
        let start_x = self.width * 0.5 - total_w * 0.5;
        for i in 0..dots {
            let active = i == self.active_index.min(dots - 1);
            scene = scene.with_node(SvgDocumentNode::Path(
                SvgPathArtifact::new(
                    None,
                    rounded_rect_path(
                        SvgRect::new(
                            start_x + i as f32 * 14.0,
                            self.height - 28.0,
                            if active { 20.0 } else { 8.0 },
                            8.0,
                        ),
                        4.0,
                    )?,
                    true,
                )
                .with_attr(
                    "fill",
                    if active {
                        self.theme.tone_fill(
                            self.tone,
                            SvgComponentVariant::Filled,
                            SvgComponentState::Selected,
                        )
                    } else {
                        self.theme.tokens.border.clone()
                    },
                ),
            ));
        }
        Ok(scene.to_document())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgAntCommentPreset {
    pub author: String,
    pub timestamp: String,
    pub content: String,
    pub theme: SvgTheme,
    pub tone: SvgComponentTone,
    pub width: f32,
    pub height: f32,
}

impl Default for SvgAntCommentPreset {
    fn default() -> Self {
        Self {
            author: "Olivia Martin".to_string(),
            timestamp: "2 hours ago".to_string(),
            content: "This SVG comment pattern mirrors Ant-style discussion surfaces with avatar, metadata, and concise actions.".to_string(),
            theme: SvgTheme::ant_default(),
            tone: SvgComponentTone::Primary,
            width: 420.0,
            height: 120.0,
        }
    }
}

impl SvgAntCommentPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let avatar =
            SvgPathArtifact::new(None, circle_path(SvgPoint::new(28.0, 28.0), 20.0)?, true)
                .with_attr(
                    "fill",
                    self.theme.tone_fill(
                        self.tone,
                        SvgComponentVariant::Filled,
                        SvgComponentState::Default,
                    ),
                );
        Ok(SvgComponentScene::new(self.width, self.height)?
            .with_node(SvgDocumentNode::Path(avatar))
            .with_node(SvgDocumentNode::Text(
                SvgTextNode::new(
                    28.0,
                    34.0,
                    self.author.chars().next().unwrap_or('A').to_string(),
                )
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
                SvgTextNode::new(62.0, 22.0, self.author.clone()).with_style(
                    SvgTextMetrics::body(&self.theme)
                        .to_style()
                        .with_attr("font-weight", "700"),
                ),
            ))
            .with_node(SvgDocumentNode::Text(
                SvgTextNode::new(170.0, 22.0, self.timestamp.clone())
                    .with_style(SvgTextMetrics::caption(&self.theme).to_style()),
            ))
            .with_node(text_block(
                62.0,
                46.0,
                self.width - 82.0,
                &self.content,
                &SvgTextMetrics::body(&self.theme),
                Some("ant-comment-body"),
            ))
            .with_node(SvgDocumentNode::Text(
                SvgTextNode::new(62.0, self.height - 14.0, "Reply   Like   Share")
                    .with_style(SvgTextMetrics::caption(&self.theme).to_style()),
            ))
            .to_document())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgAntImagePreset {
    pub label: String,
    pub theme: SvgTheme,
    pub tone: SvgComponentTone,
    pub width: f32,
    pub height: f32,
}

impl Default for SvgAntImagePreset {
    fn default() -> Self {
        Self {
            label: "Product Preview".to_string(),
            theme: SvgTheme::ant_default(),
            tone: SvgComponentTone::Primary,
            width: 320.0,
            height: 220.0,
        }
    }
}

impl SvgAntImagePreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let frame = SvgPathArtifact::new(
            None,
            rounded_rect_path(SvgRect::new(0.0, 0.0, self.width, self.height), 14.0)?,
            true,
        )
        .with_attr("fill", self.theme.tokens.surface.clone())
        .with_attr("stroke", self.theme.tokens.border.clone());
        let sky = SvgPathArtifact::new(
            None,
            rounded_rect_path(
                SvgRect::new(14.0, 14.0, self.width - 28.0, self.height - 52.0),
                10.0,
            )?,
            true,
        )
        .with_attr("fill", self.theme.tokens.background_alt.clone());
        let sun = SvgPathArtifact::new(
            None,
            circle_path(SvgPoint::new(self.width - 54.0, 54.0), 14.0)?,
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
        let hills = SvgPathArtifact::new(
            None,
            serialize_path_commands(
                &[
                    SvgPathCommand::MoveTo(SvgPoint::new(28.0, self.height - 74.0)),
                    SvgPathCommand::LineTo(SvgPoint::new(96.0, self.height - 122.0)),
                    SvgPathCommand::LineTo(SvgPoint::new(156.0, self.height - 90.0)),
                    SvgPathCommand::LineTo(SvgPoint::new(236.0, self.height - 138.0)),
                    SvgPathCommand::LineTo(SvgPoint::new(self.width - 28.0, self.height - 74.0)),
                    SvgPathCommand::LineTo(SvgPoint::new(self.width - 28.0, self.height - 30.0)),
                    SvgPathCommand::LineTo(SvgPoint::new(28.0, self.height - 30.0)),
                    SvgPathCommand::ClosePath,
                ],
                SvgPathWriteCfg::default(),
            )?,
            true,
        )
        .with_attr(
            "fill",
            self.theme.tone_fill(
                self.tone,
                SvgComponentVariant::Outlined,
                SvgComponentState::Default,
            ),
        );
        Ok(SvgComponentScene::new(self.width, self.height)?
            .with_node(SvgDocumentNode::Path(frame))
            .with_node(SvgDocumentNode::Path(sky))
            .with_node(SvgDocumentNode::Path(sun))
            .with_node(SvgDocumentNode::Path(hills))
            .with_node(SvgDocumentNode::Text(
                SvgTextNode::new(18.0, self.height - 14.0, self.label.clone()).with_style(
                    SvgTextMetrics::body(&self.theme)
                        .to_style()
                        .with_attr("font-size", "13")
                        .with_attr("font-weight", "600"),
                ),
            ))
            .to_document())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgAntQRCodePreset {
    pub label: String,
    pub theme: SvgTheme,
    pub tone: SvgComponentTone,
    pub size: f32,
}

impl Default for SvgAntQRCodePreset {
    fn default() -> Self {
        Self {
            label: "Scan to continue".to_string(),
            theme: SvgTheme::ant_default(),
            tone: SvgComponentTone::Primary,
            size: 220.0,
        }
    }
}

impl SvgAntQRCodePreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let cell = 8.0;
        let grid = 17usize;
        let pad = 24.0;
        let side = pad * 2.0 + cell * grid as f32 + 32.0;
        let mut scene =
            SvgComponentScene::new(side, side + 28.0)?.with_node(SvgDocumentNode::Path(
                SvgPathArtifact::new(
                    None,
                    rounded_rect_path(SvgRect::new(0.0, 0.0, side, side), 16.0)?,
                    true,
                )
                .with_attr("fill", self.theme.tokens.surface.clone())
                .with_attr("stroke", self.theme.tokens.border.clone()),
            ));
        for row in 0..grid {
            for col in 0..grid {
                let finder =
                    (row < 4 && (col < 4 || col >= grid - 4)) || (row >= grid - 4 && col < 4);
                let in_center = (6..11).contains(&row) && (6..11).contains(&col);
                let dark = !in_center && (finder || (row * 5 + col * 3 + 7) % 11 < 5);
                if dark {
                    scene = scene.with_node(SvgDocumentNode::Path(
                        SvgPathArtifact::new(
                            None,
                            rounded_rect_path(
                                SvgRect::new(
                                    pad + col as f32 * cell,
                                    pad + row as f32 * cell,
                                    cell - 1.0,
                                    cell - 1.0,
                                ),
                                1.0,
                            )?,
                            true,
                        )
                        .with_attr(
                            "fill",
                            self.theme.tone_text(
                                self.tone,
                                SvgComponentVariant::Filled,
                                SvgComponentState::Default,
                            ),
                        ),
                    ));
                }
            }
        }
        Ok(scene
            .with_node(SvgDocumentNode::Text(
                SvgTextNode::new(side * 0.5, side + 18.0, self.label.clone())
                    .with_anchor(SvgTextAnchor::Middle)
                    .with_style(SvgTextMetrics::caption(&self.theme).to_style()),
            ))
            .to_document())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgAntTimelinePreset {
    pub items: Vec<String>,
    pub theme: SvgTheme,
    pub tone: SvgComponentTone,
    pub width: f32,
    pub height: f32,
}

impl Default for SvgAntTimelinePreset {
    fn default() -> Self {
        Self {
            items: vec![
                "Order created".to_string(),
                "Packaging completed".to_string(),
                "In transit".to_string(),
                "Delivered".to_string(),
            ],
            theme: SvgTheme::ant_default(),
            tone: SvgComponentTone::Primary,
            width: 320.0,
            height: 220.0,
        }
    }
}

impl SvgAntTimelinePreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let mut scene = SvgComponentScene::new(self.width, self.height)?;
        let base_y = 26.0;
        let step = ((self.height - 38.0) / self.items.len().max(1) as f32).max(36.0);
        scene = scene.with_node(SvgDocumentNode::Path(
            SvgPathArtifact::new(
                None,
                rounded_rect_path(
                    SvgRect::new(
                        16.0,
                        base_y - 4.0,
                        2.0,
                        step * (self.items.len().saturating_sub(1)) as f32 + 8.0,
                    ),
                    1.0,
                )?,
                true,
            )
            .with_attr("fill", self.theme.tokens.border.clone()),
        ));
        for (idx, item) in self.items.iter().enumerate() {
            let y = base_y + idx as f32 * step;
            scene = scene
                .with_node(SvgDocumentNode::Path(
                    SvgPathArtifact::new(None, circle_path(SvgPoint::new(17.0, y), 7.0)?, true)
                        .with_attr(
                            "fill",
                            if idx + 1 == self.items.len() {
                                self.theme.tone_fill(
                                    self.tone,
                                    SvgComponentVariant::Filled,
                                    SvgComponentState::Selected,
                                )
                            } else {
                                self.theme.tokens.surface.clone()
                            },
                        )
                        .with_attr(
                            "stroke",
                            self.theme.tone_border(
                                self.tone,
                                SvgComponentVariant::Outlined,
                                SvgComponentState::Default,
                            ),
                        ),
                ))
                .with_node(SvgDocumentNode::Text(
                    SvgTextNode::new(36.0, y + 4.0, item.clone()).with_style(
                        SvgTextMetrics::body(&self.theme)
                            .to_style()
                            .with_attr("font-size", "13"),
                    ),
                ));
        }
        Ok(scene.to_document())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgAntTreePreset {
    pub nodes: Vec<(usize, String, bool)>,
    pub theme: SvgTheme,
    pub tone: SvgComponentTone,
    pub width: f32,
    pub height: f32,
}

impl Default for SvgAntTreePreset {
    fn default() -> Self {
        Self {
            nodes: vec![
                (0, "src".to_string(), true),
                (1, "components".to_string(), true),
                (2, "button.rs".to_string(), false),
                (2, "card.rs".to_string(), false),
                (1, "theme".to_string(), true),
                (2, "tokens.rs".to_string(), false),
            ],
            theme: SvgTheme::ant_default(),
            tone: SvgComponentTone::Primary,
            width: 300.0,
            height: 190.0,
        }
    }
}

impl SvgAntTreePreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let mut scene = SvgComponentScene::new(self.width, self.height)?;
        for (idx, (depth, label, branch)) in self.nodes.iter().enumerate() {
            let y = 22.0 + idx as f32 * 26.0;
            let x = 18.0 + *depth as f32 * 22.0;
            if *depth > 0 {
                scene = scene.with_node(SvgDocumentNode::Path(
                    SvgPathArtifact::new(
                        None,
                        rounded_rect_path(SvgRect::new(x - 10.0, y - 13.0, 1.5, 18.0), 0.75)?,
                        true,
                    )
                    .with_attr("fill", self.theme.tokens.border.clone()),
                ));
            }
            scene = scene
                .with_node(SvgDocumentNode::Path(
                    SvgPathArtifact::new(
                        None,
                        rounded_rect_path(SvgRect::new(x, y - 10.0, 14.0, 14.0), 4.0)?,
                        true,
                    )
                    .with_attr(
                        "fill",
                        if *branch {
                            self.theme.tone_fill(
                                self.tone,
                                SvgComponentVariant::Outlined,
                                SvgComponentState::Default,
                            )
                        } else {
                            self.theme.tokens.background_alt.clone()
                        },
                    )
                    .with_attr("stroke", self.theme.tokens.border.clone()),
                ))
                .with_node(SvgDocumentNode::Text(
                    SvgTextNode::new(x + 22.0, y + 1.0, label.clone()).with_style(
                        SvgTextMetrics::body(&self.theme)
                            .to_style()
                            .with_attr("font-size", "13"),
                    ),
                ));
        }
        Ok(scene.to_document())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgAntCollapsePreset {
    pub items: Vec<(String, String)>,
    pub active_index: usize,
    pub theme: SvgTheme,
    pub tone: SvgComponentTone,
    pub variant: SvgComponentVariant,
    pub width: f32,
}

impl Default for SvgAntCollapsePreset {
    fn default() -> Self {
        Self {
            items: vec![
                ("Design tokens".to_string(), "Centralize color, spacing, and typography so your SVG presets scale consistently across product surfaces.".to_string()),
                ("Variants".to_string(), "Adopt shared size, tone, and variant props so controls feel like one system.".to_string()),
                ("Delivery".to_string(), "Lower to compact SVG markup and reuse symbols for high-traffic UI scenes.".to_string()),
            ],
            active_index: 0,
            theme: SvgTheme::ant_default(),
            tone: SvgComponentTone::Primary,
            variant: SvgComponentVariant::Outlined,
            width: 360.0,
        }
    }
}

impl SvgAntCollapsePreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let header_h = 44.0;
        let body_metrics = SvgTextMetrics::caption(&self.theme);
        let mut height = 8.0;
        for (idx, (_, body)) in self.items.iter().enumerate() {
            height += header_h;
            if idx == self.active_index {
                let lines = wrap_text_lines(body, self.width - 36.0, &body_metrics);
                height += 12.0 + lines.len().max(1) as f32 * body_metrics.line_height + 8.0;
            }
        }
        let mut scene = SvgComponentScene::new(self.width, height)?;
        let panel = SvgPathArtifact::new(
            None,
            rounded_rect_path(SvgRect::new(0.0, 0.0, self.width, height), 10.0)?,
            true,
        )
        .with_attr("fill", self.theme.tokens.surface.clone())
        .with_attr("stroke", self.theme.tokens.border.clone());
        scene = scene.with_node(SvgDocumentNode::Path(panel));
        let mut y = 0.0;
        for (idx, (title, body)) in self.items.iter().enumerate() {
            let selected = idx == self.active_index;
            let row = SvgPathArtifact::new(
                None,
                rounded_rect_path(
                    SvgRect::new(8.0, y + 8.0, self.width - 16.0, header_h - 4.0),
                    8.0,
                )?,
                true,
            )
            .with_attr(
                "fill",
                if selected {
                    self.theme.tone_fill(
                        self.tone,
                        SvgComponentVariant::Filled,
                        SvgComponentState::Selected,
                    )
                } else {
                    self.theme.tokens.surface_alt.clone()
                },
            )
            .with_attr(
                "stroke",
                if selected {
                    self.theme
                        .tone_border(self.tone, self.variant, SvgComponentState::Selected)
                } else {
                    self.theme.tokens.border_soft.clone()
                },
            );
            scene = scene.with_node(SvgDocumentNode::Path(row));
            scene = scene.with_node(SvgDocumentNode::Text(
                SvgTextNode::new(20.0, y + 33.0, title.clone()).with_style(
                    SvgTextMetrics::body(&self.theme)
                        .to_style()
                        .with_attr("font-size", "14")
                        .with_attr("font-weight", if selected { "600" } else { "500" })
                        .with_attr(
                            "fill",
                            if selected {
                                self.theme.tone_text(
                                    self.tone,
                                    SvgComponentVariant::Filled,
                                    SvgComponentState::Selected,
                                )
                            } else {
                                self.theme.tokens.text.clone()
                            },
                        ),
                ),
            ));
            let chevron = if selected { "\u{25be}" } else { "\u{25b8}" };
            scene = scene.with_node(SvgDocumentNode::Text(
                SvgTextNode::new(self.width - 24.0, y + 33.0, chevron)
                    .with_anchor(SvgTextAnchor::Middle)
                    .with_style(
                        SvgTextMetrics::body(&self.theme)
                            .to_style()
                            .with_attr("font-size", "14")
                            .with_attr("fill", self.theme.tokens.text_muted.clone()),
                    ),
            ));
            y += header_h;
            if selected {
                let lines = wrap_text_lines(body, self.width - 36.0, &body_metrics);
                let body_h = 12.0 + lines.len().max(1) as f32 * body_metrics.line_height + 8.0;
                scene = scene.with_node(SvgDocumentNode::Path(
                    SvgPathArtifact::new(
                        None,
                        rounded_rect_path(
                            SvgRect::new(12.0, y, self.width - 24.0, body_h - 8.0),
                            8.0,
                        )?,
                        true,
                    )
                    .with_attr("fill", self.theme.tokens.background_alt.clone())
                    .with_attr("stroke", self.theme.tokens.border_soft.clone()),
                ));
                scene = scene.with_node(text_block(
                    22.0,
                    y + 22.0,
                    self.width - 44.0,
                    body,
                    &body_metrics,
                    Some("ant-collapse-body"),
                ));
                y += body_h;
            }
        }
        Ok(scene.to_document())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgAntProgressPreset {
    pub value: f32,
    pub max: f32,
    pub theme: SvgTheme,
    pub tone: SvgComponentTone,
    pub size: SvgComponentSize,
    pub width: f32,
    pub height: f32,
}

impl Default for SvgAntProgressPreset {
    fn default() -> Self {
        Self {
            value: 68.0,
            max: 100.0,
            theme: SvgTheme::ant_default(),
            tone: SvgComponentTone::Primary,
            size: SvgComponentSize::Middle,
            width: 320.0,
            height: 46.0,
        }
    }
}

impl SvgAntProgressPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        SvgProgressBarPreset {
            value: self.value,
            max: self.max,
            theme: self.theme.clone(),
            width: self.width,
            height: self.height,
            animated: false,
        }
        .to_document()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgAntTourPreset {
    pub title: String,
    pub description: String,
    pub step_label: String,
    pub theme: SvgTheme,
    pub tone: SvgComponentTone,
    pub width: f32,
    pub height: f32,
}

impl Default for SvgAntTourPreset {
    fn default() -> Self {
        Self {
            title: "Invite reviewers".into(),
            description: "Guide users through the workflow with anchored, progressive callouts rendered as typed SVG surfaces.".into(),
            step_label: "2 / 5".into(),
            theme: SvgTheme::ant_default(),
            tone: SvgComponentTone::Primary,
            width: 320.0,
            height: 180.0,
        }
    }
}

impl SvgAntTourPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let mut scene = SvgComponentScene::new(self.width, self.height)?;
        scene = scene.with_node(SvgDocumentNode::Path(
            SvgPathArtifact::new(
                None,
                rounded_rect_path(SvgRect::new(0.0, 0.0, self.width, self.height - 12.0), 14.0)?,
                true,
            )
            .with_attr("fill", self.theme.tokens.surface.clone())
            .with_attr("stroke", self.theme.tokens.border.clone()),
        ));
        scene = scene.with_node(SvgDocumentNode::Path(
            SvgPathArtifact::new(
                None,
                serialize_path_commands(
                    &[
                        SvgPathCommand::MoveTo(SvgPoint::new(28.0, self.height - 12.0)),
                        SvgPathCommand::LineTo(SvgPoint::new(40.0, self.height - 12.0)),
                        SvgPathCommand::LineTo(SvgPoint::new(34.0, self.height)),
                        SvgPathCommand::ClosePath,
                    ],
                    SvgPathWriteCfg::default(),
                )?,
                true,
            )
            .with_attr("fill", self.theme.tokens.surface.clone()),
        ));
        let badge = SvgAntBadgePreset {
            text: self.step_label.clone(),
            theme: self.theme.clone(),
            tone: self.tone,
            ..Default::default()
        }
        .to_document()?;
        for node in badge.nodes {
            scene = scene.with_node(translated_node(node, self.width - 108.0, 16.0));
        }
        scene = scene.with_node(SvgDocumentNode::Text(
            SvgTextNode::new(18.0, 34.0, self.title.clone()).with_style(
                SvgTextMetrics::heading(&self.theme)
                    .to_style()
                    .with_attr("font-size", "20"),
            ),
        ));
        scene = scene.with_node(text_block(
            18.0,
            62.0,
            self.width - 36.0,
            &self.description,
            &SvgTextMetrics::body(&self.theme),
            Some("tour-copy"),
        ));
        Ok(scene.to_document())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgAntPopoverPreset {
    pub title: Option<String>,
    pub body: String,
    pub theme: SvgTheme,
    pub tone: SvgComponentTone,
    pub width: f32,
}

impl Default for SvgAntPopoverPreset {
    fn default() -> Self {
        Self {
            title: Some("Popover title".to_string()),
            body: "Popover content can carry richer contextual detail than a tooltip and still follow the same Ant-style token system.".to_string(),
            theme: SvgTheme::ant_default(),
            tone: SvgComponentTone::Default,
            width: 280.0,
        }
    }
}

impl SvgAntPopoverPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let title_h = if self.title.is_some() { 26.0 } else { 8.0 };
        let body_metrics = SvgTextMetrics::body(&self.theme);
        let lines = wrap_text_lines(&self.body, self.width - 28.0, &body_metrics);
        let body_h = lines.len().max(1) as f32 * body_metrics.line_height;
        let h = title_h + body_h + 26.0;
        let bubble_h = h - 12.0;
        let bubble = SvgPathArtifact::new(
            None,
            rounded_rect_path(SvgRect::new(0.0, 0.0, self.width, bubble_h), 12.0)?,
            true,
        )
        .with_attr("fill", self.theme.tokens.surface.clone())
        .with_attr(
            "stroke",
            self.theme.tone_border(
                self.tone,
                SvgComponentVariant::Outlined,
                SvgComponentState::Default,
            ),
        )
        .with_attr("filter", "url(#popover-shadow)");
        let arrow = SvgPathArtifact::new(
            None,
            serialize_path_commands(
                &[
                    SvgPathCommand::MoveTo(SvgPoint::new(22.0, bubble_h - 1.0)),
                    SvgPathCommand::LineTo(SvgPoint::new(34.0, bubble_h - 1.0)),
                    SvgPathCommand::LineTo(SvgPoint::new(28.0, h)),
                    SvgPathCommand::ClosePath,
                ],
                SvgPathWriteCfg::default(),
            )?,
            true,
        )
        .with_attr("fill", self.theme.tokens.surface.clone())
        .with_attr(
            "stroke",
            self.theme.tone_border(
                self.tone,
                SvgComponentVariant::Outlined,
                SvgComponentState::Default,
            ),
        );
        let mut defs = SvgDefs::default();
        defs.filters.push(soft_blur_filter("popover-shadow", 6.0));
        let mut scene = SvgComponentScene::new(self.width, h)?
            .with_defs(defs)
            .with_node(SvgDocumentNode::Path(bubble))
            .with_node(SvgDocumentNode::Path(arrow));
        if let Some(title) = &self.title {
            scene = scene.with_node(SvgDocumentNode::Text(
                SvgTextNode::new(14.0, 22.0, title.clone()).with_style(
                    SvgTextMetrics::body(&self.theme)
                        .to_style()
                        .with_attr("font-weight", "600")
                        .with_attr("fill", self.theme.tone_base(self.tone)),
                ),
            ));
        }
        Ok(scene
            .with_node(text_block(
                14.0,
                title_h + 10.0,
                self.width - 28.0,
                &self.body,
                &body_metrics,
                Some("ant-popover-body"),
            ))
            .to_document())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgAntTooltipPreset {
    pub title: String,
    pub description: Option<String>,
    pub theme: SvgTheme,
    pub tone: SvgComponentTone,
    pub size: SvgComponentSize,
    pub width: f32,
}

impl Default for SvgAntTooltipPreset {
    fn default() -> Self {
        Self {
            title: "Deploy to production".into(),
            description: Some("Push the current reviewed build to the primary environment.".into()),
            theme: SvgTheme::ant_dark(),
            tone: SvgComponentTone::Default,
            size: SvgComponentSize::Middle,
            width: 260.0,
        }
    }
}

impl SvgAntTooltipPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let body_h = if self.description.is_some() {
            78.0
        } else {
            48.0
        };
        let mut scene = SvgComponentScene::new(self.width, body_h + 10.0)?;
        scene = scene.with_node(SvgDocumentNode::Path(
            SvgPathArtifact::new(
                None,
                rounded_rect_path(
                    SvgRect::new(0.0, 0.0, self.width, body_h),
                    self.theme.corner_radius_for_size(self.size),
                )?,
                true,
            )
            .with_attr(
                "fill",
                self.theme.tone_fill(
                    self.tone,
                    SvgComponentVariant::Filled,
                    SvgComponentState::Default,
                ),
            )
            .with_attr("stroke", self.theme.tokens.border_soft.clone()),
        ));
        scene = scene.with_node(SvgDocumentNode::Path(
            SvgPathArtifact::new(
                None,
                serialize_path_commands(
                    &[
                        SvgPathCommand::MoveTo(SvgPoint::new(24.0, body_h)),
                        SvgPathCommand::LineTo(SvgPoint::new(34.0, body_h)),
                        SvgPathCommand::LineTo(SvgPoint::new(29.0, body_h + 10.0)),
                        SvgPathCommand::ClosePath,
                    ],
                    SvgPathWriteCfg::default(),
                )?,
                true,
            )
            .with_attr(
                "fill",
                self.theme.tone_fill(
                    self.tone,
                    SvgComponentVariant::Filled,
                    SvgComponentState::Default,
                ),
            ),
        ));
        scene = scene.with_node(SvgDocumentNode::Text(
            SvgTextNode::new(14.0, 22.0, self.title.clone()).with_style(
                SvgTextMetrics::body(&self.theme)
                    .to_style()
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
        ));
        if let Some(description) = &self.description {
            scene = scene.with_node(text_block(
                14.0,
                44.0,
                self.width - 28.0,
                description,
                &SvgTextMetrics::caption(&self.theme),
                Some("tooltip-copy"),
            ));
        }
        Ok(scene.to_document())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgAntEmptyPreset {
    pub title: String,
    pub description: String,
    pub action_label: Option<String>,
    pub theme: SvgTheme,
    pub tone: SvgComponentTone,
    pub size: SvgComponentSize,
    pub width: f32,
}

impl Default for SvgAntEmptyPreset {
    fn default() -> Self {
        Self {
            title: "No results".into(),
            description:
                "Adjust your filters or create a fresh SVG component preset to get started.".into(),
            action_label: Some("Create preset".into()),
            theme: SvgTheme::ant_default(),
            tone: SvgComponentTone::Primary,
            size: SvgComponentSize::Middle,
            width: 340.0,
        }
    }
}

impl SvgAntEmptyPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let button_h = if self.action_label.is_some() {
            self.theme.control_height(self.size) + 4.0
        } else {
            0.0
        };
        let height = 220.0 + button_h;
        let center = self.width * 0.5;
        let mut scene = SvgComponentScene::new(self.width, height)?;
        scene = scene.with_node(SvgDocumentNode::Path(
            SvgPathArtifact::new(None, circle_path(SvgPoint::new(center, 54.0), 28.0)?, true)
                .with_attr("fill", self.theme.tokens.background_alt.clone())
                .with_attr("stroke", self.theme.tokens.border_soft.clone()),
        ));
        scene = scene.with_node(SvgDocumentNode::Path(
            SvgPathArtifact::new(
                None,
                rounded_rect_path(SvgRect::new(center - 58.0, 86.0, 116.0, 58.0), 14.0)?,
                true,
            )
            .with_attr("fill", self.theme.tokens.surface.clone())
            .with_attr("stroke", self.theme.tokens.border.clone()),
        ));
        scene = scene.with_node(SvgDocumentNode::Text(
            SvgTextNode::new(center, 172.0, self.title.clone())
                .with_anchor(SvgTextAnchor::Middle)
                .with_style(
                    SvgTextMetrics::body(&self.theme)
                        .to_style()
                        .with_attr("font-size", "18")
                        .with_attr("font-weight", "700"),
                ),
        ));
        scene = scene.with_node(text_block(
            32.0,
            192.0,
            self.width - 64.0,
            &self.description,
            &SvgTextMetrics::caption(&self.theme),
            Some("empty-copy"),
        ));
        if let Some(label) = &self.action_label {
            let btn_w =
                (estimate_text_width(label, &SvgTextMetrics::body(&self.theme)) + 30.0).max(120.0);
            let y = height - button_h;
            scene = scene.with_node(SvgDocumentNode::Path(
                SvgPathArtifact::new(
                    None,
                    rounded_rect_path(
                        SvgRect::new(center - btn_w * 0.5, y, btn_w, button_h - 8.0),
                        self.theme.corner_radius_for_size(self.size),
                    )?,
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
                ),
            ));
            scene = scene.with_node(SvgDocumentNode::Text(
                SvgTextNode::new(center, y + (button_h - 8.0) * 0.62, label.clone())
                    .with_anchor(SvgTextAnchor::Middle)
                    .with_style(
                        SvgTextMetrics::body(&self.theme)
                            .to_style()
                            .with_attr("font-weight", "600")
                            .with_attr(
                                "fill",
                                self.theme.tone_text(
                                    self.tone,
                                    SvgComponentVariant::Solid,
                                    SvgComponentState::Default,
                                ),
                            ),
                    ),
            ));
        }
        Ok(scene.to_document())
    }
}
