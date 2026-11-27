use crate::ui::core::*;
use crate::ui::helpers::*;
use crate::ui::tabs::SvgTabsPreset;
use crate::{SvgComponentSize, SvgComponentState, SvgComponentTone, SvgComponentVariant, SvgTheme};
use crate::{
    SvgDocument, SvgDocumentNode, SvgError, SvgGroupNode, SvgPathArtifact, SvgPathCommand,
    SvgPathWriteCfg, SvgPoint, SvgTextAnchor, SvgTextNode, format_num, serialize_path_commands,
};

#[derive(Clone, Debug, PartialEq)]
pub struct SvgAntMenuPreset {
    pub items: Vec<String>,
    pub selected: usize,
    pub theme: SvgTheme,
    pub tone: SvgComponentTone,
    pub variant: SvgComponentVariant,
    pub size: SvgComponentSize,
    pub state: SvgComponentState,
    pub width: f32,
}

impl Default for SvgAntMenuPreset {
    fn default() -> Self {
        Self {
            items: vec![
                "Overview".into(),
                "Projects".into(),
                "Members".into(),
                "Settings".into(),
            ],
            selected: 1,
            theme: SvgTheme::ant_default(),
            tone: SvgComponentTone::Primary,
            variant: SvgComponentVariant::Filled,
            size: SvgComponentSize::Middle,
            state: SvgComponentState::Default,
            width: 240.0,
        }
    }
}

impl SvgAntMenuPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let row_h = self.theme.control_height(self.size) + 6.0;
        let h = self.items.len().max(1) as f32 * row_h + 12.0;
        let mut scene = SvgComponentScene::new(self.width, h)?;
        scene = scene.with_node(SvgDocumentNode::Path(
            SvgPathArtifact::new(
                None,
                rounded_rect_path(
                    SvgRect::new(0.0, 0.0, self.width, h),
                    self.theme.corner_radius_for_size(self.size) + 2.0,
                )?,
                true,
            )
            .with_attr("fill", self.theme.tokens.surface.clone())
            .with_attr("stroke", self.theme.tokens.border.clone()),
        ));
        for (idx, item) in self.items.iter().enumerate() {
            let y = 8.0 + idx as f32 * row_h;
            if idx == self.selected {
                scene = scene.with_node(SvgDocumentNode::Path(
                    SvgPathArtifact::new(
                        None,
                        rounded_rect_path(
                            SvgRect::new(8.0, y, self.width - 16.0, row_h - 4.0),
                            self.theme.corner_radius_for_size(self.size),
                        )?,
                        true,
                    )
                    .with_attr(
                        "fill",
                        self.theme
                            .tone_fill(self.tone, self.variant, SvgComponentState::Selected),
                    )
                    .with_attr(
                        "stroke",
                        self.theme.tone_border(
                            self.tone,
                            self.variant,
                            SvgComponentState::Selected,
                        ),
                    ),
                ));
            }
            scene = scene.with_node(SvgDocumentNode::Text(
                SvgTextNode::new(18.0, y + row_h * 0.6, item.clone()).with_style(
                    SvgTextMetrics::body(&self.theme)
                        .to_style()
                        .with_attr(
                            "font-size",
                            format_num(self.theme.font_size_for_size(self.size), 2),
                        )
                        .with_attr(
                            "font-weight",
                            if idx == self.selected { "600" } else { "500" },
                        )
                        .with_attr(
                            "fill",
                            if idx == self.selected {
                                self.theme.tone_text(
                                    self.tone,
                                    self.variant,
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
pub struct SvgAntBreadcrumbPreset {
    pub items: Vec<String>,
    pub theme: SvgTheme,
    pub width: f32,
}

impl Default for SvgAntBreadcrumbPreset {
    fn default() -> Self {
        Self {
            items: vec!["Design".into(), "SVG".into(), "Themes".into()],
            theme: SvgTheme::ant_default(),
            width: 360.0,
        }
    }
}

impl SvgAntBreadcrumbPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let metrics = SvgTextMetrics::caption(&self.theme);
        let mut group = SvgGroupNode::new(Vec::new());
        let mut x = 0.0;
        for (index, item) in self.items.iter().enumerate() {
            let fill = if index + 1 == self.items.len() {
                self.theme.tokens.text.clone()
            } else {
                self.theme.tokens.text_muted.clone()
            };
            group.children.push(SvgDocumentNode::Text(
                SvgTextNode::new(x, 14.0, item.clone()).with_style(
                    metrics
                        .clone()
                        .to_style()
                        .with_attr("fill", fill)
                        .with_attr(
                            "font-weight",
                            if index + 1 == self.items.len() {
                                "600"
                            } else {
                                "500"
                            },
                        ),
                ),
            ));
            x += estimate_text_width(item, &metrics) + 12.0;
            if index + 1 != self.items.len() {
                group.children.push(SvgDocumentNode::Text(
                    SvgTextNode::new(x - 5.0, 14.0, "/").with_style(
                        metrics
                            .clone()
                            .to_style()
                            .with_attr("fill", self.theme.tokens.text_muted.clone()),
                    ),
                ));
            }
        }
        Ok(SvgComponentScene::new(self.width, 20.0)?
            .with_node(SvgDocumentNode::Group(group))
            .to_document())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgAntDropdownPreset {
    pub label: String,
    pub items: Vec<String>,
    pub open: bool,
    pub selected: Option<usize>,
    pub theme: SvgTheme,
    pub tone: SvgComponentTone,
    pub variant: SvgComponentVariant,
    pub size: SvgComponentSize,
    pub state: SvgComponentState,
    pub width: f32,
}

impl Default for SvgAntDropdownPreset {
    fn default() -> Self {
        Self {
            label: "Actions".into(),
            items: vec![
                "Open".into(),
                "Duplicate".into(),
                "Archive".into(),
                "Delete".into(),
            ],
            open: true,
            selected: Some(1),
            theme: SvgTheme::ant_default(),
            tone: SvgComponentTone::Primary,
            variant: SvgComponentVariant::Outlined,
            size: SvgComponentSize::Middle,
            state: SvgComponentState::Default,
            width: 180.0,
        }
    }
}

impl SvgAntDropdownPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let trigger_h = self.theme.control_height(self.size);
        let item_h = trigger_h - 2.0;
        let total_h = if self.open {
            trigger_h + 8.0 + self.items.len().max(1) as f32 * item_h + 8.0
        } else {
            trigger_h
        };
        let mut scene = SvgComponentScene::new(self.width, total_h)?;
        scene = scene.with_node(SvgDocumentNode::Path(
            SvgPathArtifact::new(
                None,
                rounded_rect_path(
                    SvgRect::new(0.0, 0.0, self.width, trigger_h),
                    self.theme.corner_radius_for_size(self.size),
                )?,
                true,
            )
            .with_attr(
                "fill",
                self.theme.tone_fill(self.tone, self.variant, self.state),
            )
            .with_attr(
                "stroke",
                self.theme.tone_border(self.tone, self.variant, self.state),
            ),
        ));
        scene = scene.with_node(SvgDocumentNode::Text(
            SvgTextNode::new(14.0, trigger_h * 0.62, self.label.clone()).with_style(
                SvgTextMetrics::body(&self.theme)
                    .to_style()
                    .with_attr(
                        "font-size",
                        format_num(self.theme.font_size_for_size(self.size), 2),
                    )
                    .with_attr("font-weight", "600")
                    .with_attr(
                        "fill",
                        self.theme.tone_text(self.tone, self.variant, self.state),
                    ),
            ),
        ));
        scene = scene.with_node(SvgDocumentNode::Path(
            SvgPathArtifact::new(
                None,
                serialize_path_commands(
                    &[
                        SvgPathCommand::MoveTo(SvgPoint::new(
                            self.width - 22.0,
                            trigger_h * 0.5 - 3.0,
                        )),
                        SvgPathCommand::LineTo(SvgPoint::new(
                            self.width - 16.0,
                            trigger_h * 0.5 + 3.0,
                        )),
                        SvgPathCommand::LineTo(SvgPoint::new(
                            self.width - 10.0,
                            trigger_h * 0.5 - 3.0,
                        )),
                    ],
                    SvgPathWriteCfg::default(),
                )?,
                false,
            )
            .with_attr("fill", "none")
            .with_attr("stroke", self.theme.tokens.text_muted.clone())
            .with_attr("stroke-linecap", "round")
            .with_attr("stroke-linejoin", "round")
            .with_attr("stroke-width", "1.5"),
        ));
        if self.open {
            let panel_y = trigger_h + 8.0;
            scene = scene.with_node(SvgDocumentNode::Path(
                SvgPathArtifact::new(
                    None,
                    rounded_rect_path(
                        SvgRect::new(
                            0.0,
                            panel_y,
                            self.width,
                            self.items.len().max(1) as f32 * item_h + 8.0,
                        ),
                        self.theme.corner_radius_for_size(self.size),
                    )?,
                    true,
                )
                .with_attr("fill", self.theme.tokens.surface.clone())
                .with_attr("stroke", self.theme.tokens.border.clone()),
            ));
            for (idx, item) in self.items.iter().enumerate() {
                let row_y = panel_y + 4.0 + idx as f32 * item_h;
                if Some(idx) == self.selected {
                    scene = scene.with_node(SvgDocumentNode::Path(
                        SvgPathArtifact::new(
                            None,
                            rounded_rect_path(
                                SvgRect::new(6.0, row_y + 2.0, self.width - 12.0, item_h - 4.0),
                                self.theme.corner_radius_for_size(self.size) - 2.0,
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
                            "opacity",
                            if self.theme.name.contains("dark") {
                                "0.55"
                            } else {
                                "1"
                            },
                        ),
                    ));
                }
                scene = scene.with_node(SvgDocumentNode::Text(
                    SvgTextNode::new(14.0, row_y + item_h * 0.62, item.clone()).with_style(
                        SvgTextMetrics::body(&self.theme).to_style().with_attr(
                            "font-size",
                            format_num(self.theme.font_size_for_size(self.size), 2),
                        ),
                    ),
                ));
            }
        }
        Ok(scene.to_document())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgAntStepsPreset {
    pub items: Vec<String>,
    pub current: usize,
    pub theme: SvgTheme,
    pub width: f32,
}

impl Default for SvgAntStepsPreset {
    fn default() -> Self {
        Self {
            items: vec!["Plan".into(), "Build".into(), "Verify".into()],
            current: 1,
            theme: SvgTheme::ant_default(),
            width: 480.0,
        }
    }
}

impl SvgAntStepsPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let count = self.items.len().max(1) as f32;
        let step_w = self.width / count;
        let mut group = SvgGroupNode::new(Vec::new());
        for (index, item) in self.items.iter().enumerate() {
            let cx = step_w * index as f32 + 14.0;
            let tone = if index < self.current {
                SvgComponentTone::Primary
            } else if index == self.current {
                SvgComponentTone::Info
            } else {
                SvgComponentTone::Default
            };
            let fill = if index <= self.current {
                self.theme.tone_base(tone)
            } else {
                self.theme.tokens.surface.clone()
            };
            let border = if index <= self.current {
                self.theme.tone_base(tone)
            } else {
                self.theme.tokens.border.clone()
            };
            group.children.push(SvgDocumentNode::Path(
                SvgPathArtifact::new(None, circle_path(SvgPoint::new(cx, 12.0), 10.0)?, true)
                    .with_attr("fill", fill)
                    .with_attr("stroke", border)
                    .with_attr("stroke-width", "1"),
            ));
            group.children.push(SvgDocumentNode::Text(
                SvgTextNode::new(cx, 16.0, (index + 1).to_string())
                    .with_anchor(SvgTextAnchor::Middle)
                    .with_style(
                        SvgTextMetrics::caption(&self.theme)
                            .to_style()
                            .with_attr("font-size", "11")
                            .with_attr("font-weight", "700")
                            .with_attr(
                                "fill",
                                if index <= self.current {
                                    "#ffffff".to_string()
                                } else {
                                    self.theme.tokens.text.clone()
                                },
                            ),
                    ),
            ));
            group.children.push(SvgDocumentNode::Text(
                SvgTextNode::new(cx + 18.0, 16.0, item.clone()).with_style(
                    SvgTextMetrics::caption(&self.theme)
                        .to_style()
                        .with_attr("font-size", "12")
                        .with_attr("fill", self.theme.tokens.text.clone()),
                ),
            ));
            if index + 1 != self.items.len() {
                let x1 = cx + 40.0;
                let x2 = step_w * (index as f32 + 1.0) - 18.0;
                group.children.push(SvgDocumentNode::Path(
                    SvgPathArtifact::new(
                        None,
                        serialize_path_commands(
                            &[
                                SvgPathCommand::MoveTo(SvgPoint::new(x1, 12.0)),
                                SvgPathCommand::LineTo(SvgPoint::new(x2, 12.0)),
                            ],
                            SvgPathWriteCfg::default(),
                        )?,
                        false,
                    )
                    .with_attr("fill", "none")
                    .with_attr(
                        "stroke",
                        if index < self.current {
                            self.theme.tokens.accent.clone()
                        } else {
                            self.theme.tokens.border.clone()
                        },
                    )
                    .with_attr("stroke-width", "1.5"),
                ));
            }
        }
        Ok(SvgComponentScene::new(self.width, 28.0)?
            .with_node(SvgDocumentNode::Group(group))
            .to_document())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgAntPaginationPreset {
    pub current: usize,
    pub total_pages: usize,
    pub theme: SvgTheme,
}

impl Default for SvgAntPaginationPreset {
    fn default() -> Self {
        Self {
            current: 2,
            total_pages: 5,
            theme: SvgTheme::ant_default(),
        }
    }
}

impl SvgAntPaginationPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let pages = self.total_pages.max(1).min(7);
        let item_w = 32.0;
        let gap = 8.0;
        let width = pages as f32 * item_w + (pages as f32 - 1.0) * gap;
        let mut group = SvgGroupNode::new(Vec::new());
        for i in 0..pages {
            let x = i as f32 * (item_w + gap);
            let selected = i + 1 == self.current;
            let surface = SvgPathArtifact::new(
                None,
                rounded_rect_path(SvgRect::new(x, 0.0, item_w, 32.0), 8.0)?,
                true,
            )
            .with_attr(
                "fill",
                if selected {
                    self.theme.tokens.accent.clone()
                } else {
                    self.theme.tokens.surface.clone()
                },
            )
            .with_attr(
                "stroke",
                if selected {
                    self.theme.tokens.accent.clone()
                } else {
                    self.theme.tokens.border.clone()
                },
            );
            let text = SvgTextNode::new(x + item_w * 0.5, 20.0, (i + 1).to_string())
                .with_anchor(SvgTextAnchor::Middle)
                .with_style(
                    SvgTextMetrics::body(&self.theme)
                        .to_style()
                        .with_attr("font-size", "14")
                        .with_attr("font-weight", if selected { "600" } else { "500" })
                        .with_attr(
                            "fill",
                            if selected {
                                "#ffffff".to_string()
                            } else {
                                self.theme.tokens.text.clone()
                            },
                        ),
                );
            group.children.push(SvgDocumentNode::Path(surface));
            group.children.push(SvgDocumentNode::Text(text));
        }
        Ok(SvgComponentScene::new(width, 32.0)?
            .with_node(SvgDocumentNode::Group(group))
            .to_document())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgAntAnchorPreset {
    pub items: Vec<String>,
    pub active_index: usize,
    pub theme: SvgTheme,
    pub tone: SvgComponentTone,
    pub width: f32,
    pub height: f32,
}

impl Default for SvgAntAnchorPreset {
    fn default() -> Self {
        Self {
            items: vec![
                "Overview".to_string(),
                "API".to_string(),
                "Examples".to_string(),
                "FAQ".to_string(),
            ],
            active_index: 1,
            theme: SvgTheme::ant_default(),
            tone: SvgComponentTone::Primary,
            width: 220.0,
            height: 150.0,
        }
    }
}

impl SvgAntAnchorPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let mut scene =
            SvgComponentScene::new(self.width, self.height)?.with_node(SvgDocumentNode::Path(
                SvgPathArtifact::new(
                    None,
                    rounded_rect_path(SvgRect::new(12.0, 18.0, 2.0, self.height - 36.0), 1.0)?,
                    true,
                )
                .with_attr("fill", self.theme.tokens.border.clone()),
            ));
        for (idx, item) in self.items.iter().enumerate() {
            let y = 30.0 + idx as f32 * 28.0;
            if idx == self.active_index.min(self.items.len().saturating_sub(1)) {
                scene = scene.with_node(SvgDocumentNode::Path(
                    SvgPathArtifact::new(
                        None,
                        rounded_rect_path(SvgRect::new(10.0, y - 10.0, 6.0, 20.0), 3.0)?,
                        true,
                    )
                    .with_attr(
                        "fill",
                        self.theme.tone_fill(
                            self.tone,
                            SvgComponentVariant::Filled,
                            SvgComponentState::Selected,
                        ),
                    ),
                ));
            }
            scene = scene.with_node(SvgDocumentNode::Text(
                SvgTextNode::new(28.0, y + 4.0, item.clone()).with_style(
                    SvgTextMetrics::body(&self.theme).to_style().with_attr(
                        "fill",
                        if idx == self.active_index {
                            self.theme.tone_fill(
                                self.tone,
                                SvgComponentVariant::Text,
                                SvgComponentState::Selected,
                            )
                        } else {
                            self.theme.tokens.text_muted.clone()
                        },
                    ),
                ),
            ));
        }
        Ok(scene.to_document())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgAntTabsPreset {
    pub tabs: Vec<String>,
    pub active_index: usize,
    pub theme: SvgTheme,
    pub tone: SvgComponentTone,
    pub variant: SvgComponentVariant,
    pub size: SvgComponentSize,
    pub width: f32,
    pub height: f32,
}

impl Default for SvgAntTabsPreset {
    fn default() -> Self {
        Self {
            tabs: vec!["Overview".into(), "Activity".into(), "Settings".into()],
            active_index: 0,
            theme: SvgTheme::ant_default(),
            tone: SvgComponentTone::Primary,
            variant: SvgComponentVariant::Filled,
            size: SvgComponentSize::Middle,
            width: 420.0,
            height: 58.0,
        }
    }
}

impl SvgAntTabsPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        SvgTabsPreset {
            tabs: self.tabs.clone(),
            active_index: self.active_index,
            theme: self.theme.clone(),
            width: self.width,
            height: self.height,
        }
        .to_document()
    }
}
