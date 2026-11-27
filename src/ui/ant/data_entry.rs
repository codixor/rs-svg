use crate::ui::core::*;
use crate::ui::helpers::*;
use crate::{
    SvgAnimation, SvgDocument, SvgDocumentNode, SvgError, SvgGroupNode, SvgNodeStyle,
    SvgPathArtifact, SvgPathCommand, SvgPathWriteCfg, SvgPoint, SvgTextAnchor, SvgTextNode,
    format_num, serialize_path_commands,
};
use crate::{SvgComponentSize, SvgComponentState, SvgComponentTone, SvgComponentVariant, SvgTheme};

#[derive(Clone, Debug, PartialEq)]
pub struct SvgAntInputPreset {
    pub placeholder: String,
    pub value: Option<String>,
    pub theme: SvgTheme,
    pub state: SvgComponentState,
    pub size: SvgComponentSize,
    pub status: SvgComponentTone,
    pub width: f32,
}

impl Default for SvgAntInputPreset {
    fn default() -> Self {
        Self {
            placeholder: "Search components".to_string(),
            value: None,
            theme: SvgTheme::ant_default(),
            state: SvgComponentState::Default,
            size: SvgComponentSize::Middle,
            status: SvgComponentTone::Default,
            width: 240.0,
        }
    }
}

impl SvgAntInputPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let height = self.theme.control_height(self.size);
        let rect = SvgRect::new(0.0, 0.0, self.width, height);
        let border = if self.status == SvgComponentTone::Default {
            if self.state == SvgComponentState::Focused {
                self.theme.tone_base(SvgComponentTone::Primary)
            } else {
                self.theme.tokens.border.clone()
            }
        } else {
            self.theme.tone_base(self.status)
        };
        let surface = SvgPathArtifact::new(
            None,
            rounded_rect_path(rect, self.theme.corner_radius_for_size(self.size))?,
            true,
        )
        .with_attr("fill", self.theme.tokens.surface.clone())
        .with_attr("stroke", border)
        .with_attr("stroke-width", "1");
        let shown = self.value.as_deref().unwrap_or(&self.placeholder);
        let fill = if self.value.is_some() {
            self.theme.tokens.text.clone()
        } else {
            self.theme.tokens.text_muted.clone()
        };
        let text = SvgTextNode::new(
            self.theme.control_padding_x(self.size),
            height * 0.62,
            shown.to_string(),
        )
        .with_style(
            SvgTextMetrics::body(&self.theme)
                .to_style()
                .with_attr(
                    "font-size",
                    format_num(self.theme.font_size_for_size(self.size), 2),
                )
                .with_attr("fill", fill),
        );
        Ok(SvgComponentScene::new(self.width, height)?
            .with_node(SvgDocumentNode::Path(surface))
            .with_node(SvgDocumentNode::Text(text))
            .to_document())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgAntInputNumberPreset {
    pub value: f32,
    pub theme: SvgTheme,
    pub tone: SvgComponentTone,
    pub size: SvgComponentSize,
    pub width: f32,
}

impl Default for SvgAntInputNumberPreset {
    fn default() -> Self {
        Self {
            value: 12.0,
            theme: SvgTheme::ant_default(),
            tone: SvgComponentTone::Default,
            size: SvgComponentSize::Middle,
            width: 160.0,
        }
    }
}

impl SvgAntInputNumberPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let h = self.theme.control_height(self.size);
        let rect = SvgRect::new(0.0, 0.0, self.width, h);
        let surface = SvgPathArtifact::new(
            None,
            rounded_rect_path(rect, self.theme.corner_radius_for_size(self.size))?,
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
        let divider_x = self.width - 36.0;
        let divider = SvgPathArtifact::new(
            None,
            serialize_path_commands(
                &[
                    SvgPathCommand::MoveTo(SvgPoint::new(divider_x, 4.0)),
                    SvgPathCommand::LineTo(SvgPoint::new(divider_x, h - 4.0)),
                    SvgPathCommand::MoveTo(SvgPoint::new(divider_x, h * 0.5)),
                    SvgPathCommand::LineTo(SvgPoint::new(self.width - 4.0, h * 0.5)),
                ],
                SvgPathWriteCfg::default(),
            )?,
            false,
        )
        .with_attr("fill", "none")
        .with_attr("stroke", self.theme.tokens.border_soft.clone());
        Ok(SvgComponentScene::new(self.width, h)?
            .with_node(SvgDocumentNode::Path(surface))
            .with_node(SvgDocumentNode::Path(divider))
            .with_node(SvgDocumentNode::Text(
                SvgTextNode::new(14.0, h * 0.62, format_num(self.value, 0).clone()).with_style(
                    SvgTextMetrics::body(&self.theme).to_style().with_attr(
                        "font-size",
                        format_num(self.theme.font_size_for_size(self.size), 2),
                    ),
                ),
            ))
            .with_node(SvgDocumentNode::Text(
                SvgTextNode::new(self.width - 18.0, h * 0.3, "+")
                    .with_anchor(SvgTextAnchor::Middle)
                    .with_style(
                        SvgTextMetrics::body(&self.theme)
                            .to_style()
                            .with_attr("font-size", "12")
                            .with_attr("font-weight", "700"),
                    ),
            ))
            .with_node(SvgDocumentNode::Text(
                SvgTextNode::new(self.width - 18.0, h * 0.8, "\u{2212}")
                    .with_anchor(SvgTextAnchor::Middle)
                    .with_style(
                        SvgTextMetrics::body(&self.theme)
                            .to_style()
                            .with_attr("font-size", "12")
                            .with_attr("font-weight", "700"),
                    ),
            ))
            .to_document())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgAntSelectPreset {
    pub label: String,
    pub options: Vec<String>,
    pub open: bool,
    pub theme: SvgTheme,
    pub tone: SvgComponentTone,
    pub variant: SvgComponentVariant,
    pub size: SvgComponentSize,
    pub state: SvgComponentState,
    pub width: f32,
}

impl Default for SvgAntSelectPreset {
    fn default() -> Self {
        Self {
            label: "Choose workspace".into(),
            options: vec!["Design".into(), "Engineering".into(), "Analytics".into()],
            open: false,
            theme: SvgTheme::ant_default(),
            tone: SvgComponentTone::Primary,
            variant: SvgComponentVariant::Outlined,
            size: SvgComponentSize::Middle,
            state: SvgComponentState::Default,
            width: 280.0,
        }
    }
}

impl SvgAntSelectPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let h = self.theme.control_height(self.size) + 12.0;
        let mut scene = SvgComponentScene::new(
            self.width,
            if self.open {
                h + (self.options.len() as f32 * (h - 4.0)) + 12.0
            } else {
                h
            },
        )?;
        let border = self.theme.tone_border(self.tone, self.variant, self.state);
        let fill = self.theme.tone_fill(self.tone, self.variant, self.state);
        scene = scene.with_node(SvgDocumentNode::Path(
            SvgPathArtifact::new(
                None,
                rounded_rect_path(
                    SvgRect::new(0.0, 0.0, self.width, h),
                    self.theme.corner_radius_for_size(self.size),
                )?,
                true,
            )
            .with_attr("fill", fill)
            .with_attr("stroke", border)
            .with_attr(
                "stroke-width",
                if self.state == SvgComponentState::Focused {
                    "2"
                } else {
                    "1"
                },
            ),
        ));
        scene = scene.with_node(SvgDocumentNode::Text(
            SvgTextNode::new(16.0, h * 0.6, self.label.clone()).with_style(
                SvgTextMetrics::body(&self.theme).to_style().with_attr(
                    "font-size",
                    format_num(self.theme.font_size_for_size(self.size), 2),
                ),
            ),
        ));
        let arrow_y = h * 0.5;
        scene = scene.with_node(SvgDocumentNode::Path(
            SvgPathArtifact::new(
                None,
                serialize_path_commands(
                    &[
                        SvgPathCommand::MoveTo(SvgPoint::new(self.width - 22.0, arrow_y - 4.0)),
                        SvgPathCommand::LineTo(SvgPoint::new(self.width - 16.0, arrow_y + 2.0)),
                        SvgPathCommand::LineTo(SvgPoint::new(self.width - 10.0, arrow_y - 4.0)),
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
            let panel_y = h + 8.0;
            scene = scene.with_node(SvgDocumentNode::Path(
                SvgPathArtifact::new(
                    None,
                    rounded_rect_path(
                        SvgRect::new(
                            0.0,
                            panel_y,
                            self.width,
                            self.options.len() as f32 * (h - 4.0) + 4.0,
                        ),
                        self.theme.corner_radius_for_size(self.size),
                    )?,
                    true,
                )
                .with_attr("fill", self.theme.tokens.surface.clone())
                .with_attr("stroke", self.theme.tokens.border.clone()),
            ));
            for (idx, option) in self.options.iter().enumerate() {
                let y = panel_y + 18.0 + idx as f32 * (h - 4.0);
                scene = scene.with_node(SvgDocumentNode::Text(
                    SvgTextNode::new(16.0, y, option.clone()).with_style(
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
pub struct SvgAntCheckboxPreset {
    pub items: Vec<String>,
    pub checked: Vec<usize>,
    pub theme: SvgTheme,
    pub tone: SvgComponentTone,
    pub size: SvgComponentSize,
    pub state: SvgComponentState,
    pub width: f32,
}

impl Default for SvgAntCheckboxPreset {
    fn default() -> Self {
        Self {
            items: vec![
                "Email alerts".into(),
                "Push notifications".into(),
                "Weekly summary".into(),
            ],
            checked: vec![0, 2],
            theme: SvgTheme::ant_default(),
            tone: SvgComponentTone::Primary,
            size: SvgComponentSize::Middle,
            state: SvgComponentState::Default,
            width: 280.0,
        }
    }
}

impl SvgAntCheckboxPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let row_h = self.theme.control_height(self.size);
        let h = self.items.len().max(1) as f32 * row_h;
        let mut scene = SvgComponentScene::new(self.width, h)?;
        for (idx, item) in self.items.iter().enumerate() {
            let y = idx as f32 * row_h + (row_h - 16.0) * 0.5;
            let on = self.checked.contains(&idx);
            scene = scene.with_node(SvgDocumentNode::Path(
                SvgPathArtifact::new(
                    None,
                    rounded_rect_path(SvgRect::new(6.0, y, 16.0, 16.0), 4.0)?,
                    true,
                )
                .with_attr(
                    "fill",
                    if on {
                        self.theme.tone_fill(
                            self.tone,
                            SvgComponentVariant::Solid,
                            SvgComponentState::Selected,
                        )
                    } else {
                        self.theme.tokens.surface.clone()
                    },
                )
                .with_attr(
                    "stroke",
                    if on {
                        self.theme.tone_border(
                            self.tone,
                            SvgComponentVariant::Solid,
                            SvgComponentState::Selected,
                        )
                    } else {
                        self.theme.tokens.border.clone()
                    },
                )
                .with_attr("stroke-width", if on { "1.5" } else { "1" }),
            ));
            if on {
                scene = scene.with_node(SvgDocumentNode::Path(
                    SvgPathArtifact::new(
                        None,
                        serialize_path_commands(
                            &[
                                SvgPathCommand::MoveTo(SvgPoint::new(10.0, y + 8.5)),
                                SvgPathCommand::LineTo(SvgPoint::new(13.0, y + 11.5)),
                                SvgPathCommand::LineTo(SvgPoint::new(18.0, y + 5.5)),
                            ],
                            SvgPathWriteCfg::default(),
                        )?,
                        false,
                    )
                    .with_attr("fill", "none")
                    .with_attr(
                        "stroke",
                        self.theme.tone_text(
                            self.tone,
                            SvgComponentVariant::Solid,
                            SvgComponentState::Selected,
                        ),
                    )
                    .with_attr("stroke-linecap", "round")
                    .with_attr("stroke-linejoin", "round")
                    .with_attr("stroke-width", "1.8"),
                ));
            }
            scene = scene.with_node(SvgDocumentNode::Text(
                SvgTextNode::new(30.0, idx as f32 * row_h + row_h * 0.62, item.clone()).with_style(
                    SvgTextMetrics::body(&self.theme).to_style().with_attr(
                        "font-size",
                        format_num(self.theme.font_size_for_size(self.size), 2),
                    ),
                ),
            ));
        }
        Ok(scene.to_document())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgAntRadioPreset {
    pub items: Vec<String>,
    pub selected: usize,
    pub theme: SvgTheme,
    pub tone: SvgComponentTone,
    pub size: SvgComponentSize,
    pub state: SvgComponentState,
    pub width: f32,
}

impl Default for SvgAntRadioPreset {
    fn default() -> Self {
        Self {
            items: vec!["Daily".into(), "Weekly".into(), "Monthly".into()],
            selected: 1,
            theme: SvgTheme::ant_default(),
            tone: SvgComponentTone::Primary,
            size: SvgComponentSize::Middle,
            state: SvgComponentState::Default,
            width: 260.0,
        }
    }
}

impl SvgAntRadioPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let row_h = self.theme.control_height(self.size);
        let h = self.items.len().max(1) as f32 * row_h;
        let mut scene = SvgComponentScene::new(self.width, h)?;
        for (idx, item) in self.items.iter().enumerate() {
            let cy = row_h * 0.5 + idx as f32 * row_h;
            scene = scene.with_node(SvgDocumentNode::Path(
                SvgPathArtifact::new(None, circle_path(SvgPoint::new(14.0, cy), 7.0)?, true)
                    .with_attr("fill", self.theme.tokens.surface.clone())
                    .with_attr(
                        "stroke",
                        if idx == self.selected {
                            self.theme.tone_base(self.tone)
                        } else {
                            self.theme.tokens.border.clone()
                        },
                    )
                    .with_attr(
                        "stroke-width",
                        if idx == self.selected { "2" } else { "1.25" },
                    ),
            ));
            if idx == self.selected {
                scene = scene.with_node(SvgDocumentNode::Path(
                    SvgPathArtifact::new(None, circle_path(SvgPoint::new(14.0, cy), 3.25)?, true)
                        .with_attr("fill", self.theme.tone_base(self.tone)),
                ));
            }
            scene = scene.with_node(SvgDocumentNode::Text(
                SvgTextNode::new(30.0, cy + 4.0, item.clone()).with_style(
                    SvgTextMetrics::body(&self.theme)
                        .to_style()
                        .with_attr(
                            "font-size",
                            format_num(self.theme.font_size_for_size(self.size), 2),
                        )
                        .with_attr(
                            "fill",
                            if idx == self.selected {
                                self.theme.tokens.text.clone()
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
pub struct SvgAntSegmentedPreset {
    pub items: Vec<String>,
    pub selected: usize,
    pub theme: SvgTheme,
    pub tone: SvgComponentTone,
    pub size: SvgComponentSize,
    pub width: f32,
}

impl Default for SvgAntSegmentedPreset {
    fn default() -> Self {
        Self {
            items: vec!["Day".into(), "Week".into(), "Month".into()],
            selected: 1,
            theme: SvgTheme::ant_default(),
            tone: SvgComponentTone::Primary,
            size: SvgComponentSize::Middle,
            width: 280.0,
        }
    }
}

impl SvgAntSegmentedPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let h = self.theme.control_height(self.size) + 6.0;
        let seg_count = self.items.len().max(1) as f32;
        let seg_w = self.width / seg_count;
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
            .with_attr("fill", self.theme.tokens.background_alt.clone())
            .with_attr("stroke", self.theme.tokens.border_soft.clone()),
        ));
        scene = scene.with_node(SvgDocumentNode::Path(
            SvgPathArtifact::new(
                None,
                rounded_rect_path(
                    SvgRect::new(
                        3.0 + self.selected.min(self.items.len().saturating_sub(1)) as f32 * seg_w,
                        3.0,
                        seg_w - 6.0,
                        h - 6.0,
                    ),
                    self.theme.corner_radius_for_size(self.size) - 2.0,
                )?,
                true,
            )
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
        for (idx, item) in self.items.iter().enumerate() {
            let cx = seg_w * (idx as f32 + 0.5);
            scene = scene.with_node(SvgDocumentNode::Text(
                SvgTextNode::new(cx, h * 0.62, item.clone())
                    .with_anchor(SvgTextAnchor::Middle)
                    .with_style(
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
                                        SvgComponentVariant::Solid,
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
pub struct SvgAntFormPreset {
    pub title: String,
    pub fields: Vec<(String, String)>,
    pub theme: SvgTheme,
    pub tone: SvgComponentTone,
    pub size: SvgComponentSize,
    pub width: f32,
    pub height: f32,
}

impl Default for SvgAntFormPreset {
    fn default() -> Self {
        Self {
            title: "Profile settings".to_string(),
            fields: vec![
                ("Name".to_string(), "Amina Hassan".to_string()),
                ("Email".to_string(), "amina@example.com".to_string()),
                ("Role".to_string(), "Design Lead".to_string()),
            ],
            theme: SvgTheme::ant_default(),
            tone: SvgComponentTone::Primary,
            size: SvgComponentSize::Middle,
            width: 360.0,
            height: 220.0,
        }
    }
}

impl SvgAntFormPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let control_h = self.theme.control_height(self.size);
        let mut scene = SvgComponentScene::new(self.width, self.height)?;
        scene = scene.with_node(SvgDocumentNode::Text(
            SvgTextNode::new(0.0, 18.0, self.title.clone()).with_style(
                SvgTextMetrics::body(&self.theme)
                    .to_style()
                    .with_attr("font-size", "16")
                    .with_attr("font-weight", "700"),
            ),
        ));
        for (idx, (label, value)) in self.fields.iter().enumerate() {
            let y = 36.0 + idx as f32 * (control_h + 26.0);
            scene = scene.with_node(SvgDocumentNode::Text(
                SvgTextNode::new(0.0, y, label.clone()).with_style(
                    SvgTextMetrics::caption(&self.theme)
                        .to_style()
                        .with_attr("fill", self.theme.tokens.text_muted.clone()),
                ),
            ));
            scene = scene.with_node(SvgDocumentNode::Path(
                SvgPathArtifact::new(
                    None,
                    rounded_rect_path(
                        SvgRect::new(0.0, y + 8.0, self.width, control_h),
                        self.theme.corner_radius_for_size(self.size),
                    )?,
                    true,
                )
                .with_attr("fill", self.theme.tokens.surface.clone())
                .with_attr("stroke", self.theme.tokens.border.clone()),
            ));
            scene = scene.with_node(SvgDocumentNode::Text(
                SvgTextNode::new(14.0, y + 8.0 + control_h * 0.62, value.clone())
                    .with_style(SvgTextMetrics::body(&self.theme).to_style()),
            ));
        }
        Ok(scene.to_document())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgAntAutoCompletePreset {
    pub value: String,
    pub suggestions: Vec<String>,
    pub theme: SvgTheme,
    pub tone: SvgComponentTone,
    pub variant: SvgComponentVariant,
    pub size: SvgComponentSize,
    pub width: f32,
    pub height: f32,
}

impl Default for SvgAntAutoCompletePreset {
    fn default() -> Self {
        Self {
            value: "Search components".to_string(),
            suggestions: vec![
                "Button".to_string(),
                "Badge".to_string(),
                "Breadcrumb".to_string(),
                "Card".to_string(),
            ],
            theme: SvgTheme::ant_default(),
            tone: SvgComponentTone::Primary,
            variant: SvgComponentVariant::Outlined,
            size: SvgComponentSize::Middle,
            width: 320.0,
            height: 180.0,
        }
    }
}

impl SvgAntAutoCompletePreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let control_h = self.theme.control_height(self.size);
        let mut scene = SvgComponentScene::new(self.width, self.height)?;
        scene = scene.with_node(SvgDocumentNode::Path(
            SvgPathArtifact::new(
                None,
                rounded_rect_path(
                    SvgRect::new(0.0, 0.0, self.width, control_h),
                    self.theme.corner_radius_for_size(self.size),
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
            ),
        ));
        scene = scene.with_node(SvgDocumentNode::Text(
            SvgTextNode::new(14.0, control_h * 0.62, self.value.clone()).with_style(
                SvgTextMetrics::body(&self.theme).to_style().with_attr(
                    "fill",
                    self.theme
                        .tone_text(self.tone, self.variant, SvgComponentState::Default),
                ),
            ),
        ));
        scene = scene.with_node(SvgDocumentNode::Text(
            SvgTextNode::new(self.width - 20.0, control_h * 0.62, "\u{25be}")
                .with_anchor(SvgTextAnchor::Middle)
                .with_style(
                    SvgTextMetrics::body(&self.theme)
                        .to_style()
                        .with_attr("fill", self.theme.tokens.text_muted.clone()),
                ),
        ));
        let popup_y = control_h + 10.0;
        let popup_h =
            (self.suggestions.len() as f32 * 28.0 + 16.0).min((self.height - popup_y).max(40.0));
        scene = scene.with_node(SvgDocumentNode::Path(
            SvgPathArtifact::new(
                None,
                rounded_rect_path(SvgRect::new(0.0, popup_y, self.width, popup_h), 12.0)?,
                true,
            )
            .with_attr("fill", self.theme.tokens.surface.clone())
            .with_attr("stroke", self.theme.tokens.border.clone()),
        ));
        for (idx, item) in self.suggestions.iter().enumerate() {
            let y = popup_y + 24.0 + idx as f32 * 28.0;
            scene = scene.with_node(SvgDocumentNode::Text(
                SvgTextNode::new(14.0, y, item.clone())
                    .with_style(SvgTextMetrics::body(&self.theme).to_style()),
            ));
        }
        Ok(scene.to_document())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgAntCascaderPreset {
    pub path: Vec<String>,
    pub columns: Vec<Vec<String>>,
    pub theme: SvgTheme,
    pub tone: SvgComponentTone,
    pub size: SvgComponentSize,
    pub width: f32,
    pub height: f32,
}

impl Default for SvgAntCascaderPreset {
    fn default() -> Self {
        Self {
            path: vec![
                "Workspace".to_string(),
                "Design".to_string(),
                "Icons".to_string(),
            ],
            columns: vec![
                vec![
                    "Workspace".to_string(),
                    "Marketing".to_string(),
                    "Engineering".to_string(),
                ],
                vec!["Design".to_string(), "Docs".to_string(), "QA".to_string()],
                vec![
                    "Icons".to_string(),
                    "Illustrations".to_string(),
                    "Tokens".to_string(),
                ],
            ],
            theme: SvgTheme::ant_default(),
            tone: SvgComponentTone::Primary,
            size: SvgComponentSize::Middle,
            width: 360.0,
            height: 200.0,
        }
    }
}

impl SvgAntCascaderPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let control_h = self.theme.control_height(self.size);
        let mut scene = SvgComponentScene::new(self.width, self.height)?;
        let path_text = self.path.join(" / ");
        scene = scene.with_node(SvgDocumentNode::Path(
            SvgPathArtifact::new(
                None,
                rounded_rect_path(
                    SvgRect::new(0.0, 0.0, self.width, control_h),
                    self.theme.corner_radius_for_size(self.size),
                )?,
                true,
            )
            .with_attr("fill", self.theme.tokens.surface.clone())
            .with_attr("stroke", self.theme.tokens.border.clone()),
        ));
        scene = scene.with_node(SvgDocumentNode::Text(
            SvgTextNode::new(14.0, control_h * 0.62, path_text)
                .with_style(SvgTextMetrics::body(&self.theme).to_style()),
        ));
        let popup_y = control_h + 10.0;
        scene = scene.with_node(SvgDocumentNode::Path(
            SvgPathArtifact::new(
                None,
                rounded_rect_path(
                    SvgRect::new(0.0, popup_y, self.width, self.height - popup_y),
                    12.0,
                )?,
                true,
            )
            .with_attr("fill", self.theme.tokens.surface.clone())
            .with_attr("stroke", self.theme.tokens.border.clone()),
        ));
        let cols = self.columns.len().max(1) as f32;
        let col_w = self.width / cols;
        for (col_idx, col) in self.columns.iter().enumerate() {
            let x = col_idx as f32 * col_w;
            if col_idx > 0 {
                scene = scene.with_node(SvgDocumentNode::Path(
                    SvgPathArtifact::new(
                        None,
                        rounded_rect_path(
                            SvgRect::new(x, popup_y + 10.0, 1.0, self.height - popup_y - 20.0),
                            0.5,
                        )?,
                        true,
                    )
                    .with_attr("fill", self.theme.tokens.border.clone()),
                ));
            }
            for (row_idx, item) in col.iter().enumerate() {
                let y = popup_y + 26.0 + row_idx as f32 * 28.0;
                let fill = if col_idx + 1 == self.columns.len() && row_idx == 0 {
                    self.theme.tone_fill(
                        self.tone,
                        SvgComponentVariant::Filled,
                        SvgComponentState::Selected,
                    )
                } else {
                    self.theme.tokens.text.clone()
                };
                scene = scene.with_node(SvgDocumentNode::Text(
                    SvgTextNode::new(x + 14.0, y, item.clone()).with_style(
                        SvgTextMetrics::body(&self.theme)
                            .to_style()
                            .with_attr("fill", fill),
                    ),
                ));
            }
        }
        Ok(scene.to_document())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgAntColorPickerPreset {
    pub colors: Vec<String>,
    pub selected_index: usize,
    pub theme: SvgTheme,
    pub size: SvgComponentSize,
    pub width: f32,
    pub height: f32,
}

impl Default for SvgAntColorPickerPreset {
    fn default() -> Self {
        Self {
            colors: vec![
                "#1677ff".to_string(),
                "#52c41a".to_string(),
                "#faad14".to_string(),
                "#ff4d4f".to_string(),
                "#722ed1".to_string(),
                "#13c2c2".to_string(),
            ],
            selected_index: 0,
            theme: SvgTheme::ant_default(),
            size: SvgComponentSize::Middle,
            width: 260.0,
            height: 140.0,
        }
    }
}

impl SvgAntColorPickerPreset {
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
        let sw = 32.0;
        for (idx, color) in self.colors.iter().enumerate() {
            let col = idx % 6;
            let row = idx / 6;
            let x = 18.0 + col as f32 * 38.0;
            let y = 24.0 + row as f32 * 42.0;
            scene = scene.with_node(SvgDocumentNode::Path(
                SvgPathArtifact::new(
                    None,
                    rounded_rect_path(SvgRect::new(x, y, sw, sw), 8.0)?,
                    true,
                )
                .with_attr("fill", color.clone())
                .with_attr(
                    "stroke",
                    if idx == self.selected_index {
                        self.theme.tokens.text.clone()
                    } else {
                        self.theme.tokens.border.clone()
                    },
                )
                .with_attr(
                    "stroke-width",
                    if idx == self.selected_index { "2" } else { "1" },
                ),
            ));
        }
        Ok(scene.to_document())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgAntDatePickerPreset {
    pub month_label: String,
    pub selected_day: u32,
    pub theme: SvgTheme,
    pub tone: SvgComponentTone,
    pub size: SvgComponentSize,
    pub width: f32,
    pub height: f32,
}

impl Default for SvgAntDatePickerPreset {
    fn default() -> Self {
        Self {
            month_label: "September 2026".to_string(),
            selected_day: 14,
            theme: SvgTheme::ant_default(),
            tone: SvgComponentTone::Primary,
            size: SvgComponentSize::Middle,
            width: 320.0,
            height: 260.0,
        }
    }
}

impl SvgAntDatePickerPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let control_h = self.theme.control_height(self.size);
        let mut scene = SvgComponentScene::new(self.width, self.height)?;
        scene = scene.with_node(SvgDocumentNode::Path(
            SvgPathArtifact::new(
                None,
                rounded_rect_path(
                    SvgRect::new(0.0, 0.0, self.width, control_h),
                    self.theme.corner_radius_for_size(self.size),
                )?,
                true,
            )
            .with_attr("fill", self.theme.tokens.surface.clone())
            .with_attr("stroke", self.theme.tokens.border.clone()),
        ));
        scene = scene.with_node(SvgDocumentNode::Text(
            SvgTextNode::new(14.0, control_h * 0.62, self.month_label.clone())
                .with_style(SvgTextMetrics::body(&self.theme).to_style()),
        ));
        let popup_y = control_h + 10.0;
        scene = scene.with_node(SvgDocumentNode::Path(
            SvgPathArtifact::new(
                None,
                rounded_rect_path(
                    SvgRect::new(0.0, popup_y, self.width, self.height - popup_y),
                    14.0,
                )?,
                true,
            )
            .with_attr("fill", self.theme.tokens.surface.clone())
            .with_attr("stroke", self.theme.tokens.border.clone()),
        ));
        let names = ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"];
        for (idx, name) in names.iter().enumerate() {
            scene = scene.with_node(SvgDocumentNode::Text(
                SvgTextNode::new(
                    28.0 + idx as f32 * 40.0,
                    popup_y + 24.0,
                    (*name).to_string(),
                )
                .with_anchor(SvgTextAnchor::Middle)
                .with_style(
                    SvgTextMetrics::caption(&self.theme)
                        .to_style()
                        .with_attr("fill", self.theme.tokens.text_muted.clone()),
                ),
            ));
        }
        for day in 1..=30 {
            let idx = day - 1;
            let col = idx % 7;
            let row = idx / 7;
            let cx = 28.0 + col as f32 * 40.0;
            let cy = popup_y + 54.0 + row as f32 * 32.0;
            if day == self.selected_day {
                scene = scene.with_node(SvgDocumentNode::Path(
                    SvgPathArtifact::new(
                        None,
                        circle_path(SvgPoint::new(cx, cy - 4.0), 14.0)?,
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
                SvgTextNode::new(cx, cy, day.to_string())
                    .with_anchor(SvgTextAnchor::Middle)
                    .with_style(SvgTextMetrics::caption(&self.theme).to_style().with_attr(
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
                    )),
            ));
        }
        Ok(scene.to_document())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgAntMentionsPreset {
    pub value: String,
    pub mentions: Vec<String>,
    pub theme: SvgTheme,
    pub tone: SvgComponentTone,
    pub width: f32,
    pub height: f32,
}

impl Default for SvgAntMentionsPreset {
    fn default() -> Self {
        Self {
            value: "Reviewing with @am".to_string(),
            mentions: vec![
                "@amina".to_string(),
                "@amber".to_string(),
                "@amelia".to_string(),
            ],
            theme: SvgTheme::ant_default(),
            tone: SvgComponentTone::Primary,
            width: 340.0,
            height: 180.0,
        }
    }
}

impl SvgAntMentionsPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let mut scene = SvgComponentScene::new(self.width, self.height)?;
        scene = scene.with_node(SvgDocumentNode::Path(
            SvgPathArtifact::new(
                None,
                rounded_rect_path(SvgRect::new(0.0, 0.0, self.width, 92.0), 12.0)?,
                true,
            )
            .with_attr("fill", self.theme.tokens.surface.clone())
            .with_attr("stroke", self.theme.tokens.border.clone()),
        ));
        scene = scene.with_node(text_block(
            14.0,
            26.0,
            self.width - 28.0,
            &self.value,
            &SvgTextMetrics::body(&self.theme),
            Some("ant-mentions-value"),
        ));
        scene = scene.with_node(SvgDocumentNode::Path(
            SvgPathArtifact::new(
                None,
                rounded_rect_path(
                    SvgRect::new(18.0, 100.0, self.width - 36.0, self.height - 100.0),
                    10.0,
                )?,
                true,
            )
            .with_attr("fill", self.theme.tokens.surface_alt.clone())
            .with_attr("stroke", self.theme.tokens.border.clone()),
        ));
        for (idx, item) in self.mentions.iter().enumerate() {
            let y = 124.0 + idx as f32 * 24.0;
            scene = scene.with_node(SvgDocumentNode::Text(
                SvgTextNode::new(32.0, y, item.clone()).with_style(
                    SvgTextMetrics::body(&self.theme).to_style().with_attr(
                        "fill",
                        if idx == 0 {
                            self.theme.tone_fill(
                                self.tone,
                                SvgComponentVariant::Text,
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
pub struct SvgAntRatePreset {
    pub value: usize,
    pub count: usize,
    pub theme: SvgTheme,
    pub tone: SvgComponentTone,
    pub width: f32,
    pub height: f32,
}

impl Default for SvgAntRatePreset {
    fn default() -> Self {
        Self {
            value: 4,
            count: 5,
            theme: SvgTheme::ant_default(),
            tone: SvgComponentTone::Warning,
            width: 220.0,
            height: 48.0,
        }
    }
}

impl SvgAntRatePreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let mut scene = SvgComponentScene::new(self.width, self.height)?;
        for idx in 0..self.count {
            let x = 18.0 + idx as f32 * 38.0;
            let color = if idx < self.value {
                self.theme.tone_fill(
                    self.tone,
                    SvgComponentVariant::Filled,
                    SvgComponentState::Selected,
                )
            } else {
                self.theme.tokens.border.clone()
            };
            scene = scene.with_node(SvgDocumentNode::Text(
                SvgTextNode::new(x, 30.0, "\u{2605}")
                    .with_anchor(SvgTextAnchor::Middle)
                    .with_style(
                        SvgTextMetrics::body(&self.theme)
                            .to_style()
                            .with_attr("font-size", "24")
                            .with_attr("fill", color),
                    ),
            ));
        }
        Ok(scene.to_document())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgAntSliderPreset {
    pub value: f32,
    pub min: f32,
    pub max: f32,
    pub theme: SvgTheme,
    pub tone: SvgComponentTone,
    pub width: f32,
}

impl Default for SvgAntSliderPreset {
    fn default() -> Self {
        Self {
            value: 68.0,
            min: 0.0,
            max: 100.0,
            theme: SvgTheme::ant_default(),
            tone: SvgComponentTone::Primary,
            width: 320.0,
        }
    }
}

impl SvgAntSliderPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let ratio = if self.max <= self.min {
            0.0
        } else {
            ((self.value - self.min) / (self.max - self.min)).clamp(0.0, 1.0)
        };
        let track_x = 14.0;
        let track_w = self.width - 28.0;
        let y = 20.0;
        let knob_x = track_x + track_w * ratio;
        let base = SvgPathArtifact::new(
            None,
            rounded_rect_path(SvgRect::new(track_x, y, track_w, 4.0), 2.0)?,
            true,
        )
        .with_attr("fill", self.theme.tokens.surface_alt.clone());
        let active = SvgPathArtifact::new(
            None,
            rounded_rect_path(SvgRect::new(track_x, y, track_w * ratio, 4.0), 2.0)?,
            true,
        )
        .with_attr("fill", self.theme.tone_base(self.tone));
        let knob = SvgPathArtifact::new(
            None,
            circle_path(SvgPoint::new(knob_x, y + 2.0), 8.0)?,
            true,
        )
        .with_attr("fill", self.theme.tokens.surface.clone())
        .with_attr("stroke", self.theme.tone_base(self.tone))
        .with_attr("stroke-width", "2");
        Ok(SvgComponentScene::new(self.width, 40.0)?
            .with_node(SvgDocumentNode::Path(base))
            .with_node(SvgDocumentNode::Path(active))
            .with_node(SvgDocumentNode::Path(knob))
            .with_node(SvgDocumentNode::Text(
                SvgTextNode::new(self.width - 4.0, 14.0, format_num(self.value, 0).clone())
                    .with_anchor(SvgTextAnchor::End)
                    .with_style(SvgTextMetrics::caption(&self.theme).to_style()),
            ))
            .to_document())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgAntSwitchPreset {
    pub on: bool,
    pub theme: SvgTheme,
    pub tone: SvgComponentTone,
    pub size: SvgComponentSize,
    pub state: SvgComponentState,
    pub width: f32,
    pub height: f32,
    pub animated: bool,
}

impl Default for SvgAntSwitchPreset {
    fn default() -> Self {
        Self {
            on: true,
            theme: SvgTheme::ant_default(),
            tone: SvgComponentTone::Primary,
            size: SvgComponentSize::Middle,
            state: SvgComponentState::Default,
            width: 64.0,
            height: 32.0,
            animated: true,
        }
    }
}

impl SvgAntSwitchPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let radius = self.height * 0.5;
        let track_fill = if self.on {
            self.theme.tone_fill(
                self.tone,
                SvgComponentVariant::Solid,
                SvgComponentState::Selected,
            )
        } else {
            self.theme.tokens.surface_alt.clone()
        };
        let knob_x = if self.on { self.width - radius } else { radius };
        let mut scene = SvgComponentScene::new(self.width, self.height)?;
        scene = scene.with_node(SvgDocumentNode::Path(
            SvgPathArtifact::new(
                None,
                rounded_rect_path(SvgRect::new(0.0, 0.0, self.width, self.height), radius)?,
                true,
            )
            .with_attr("fill", track_fill)
            .with_attr("stroke", self.theme.tokens.border.clone()),
        ));
        let mut knob = SvgGroupNode::new(vec![SvgDocumentNode::Path(
            SvgPathArtifact::new(
                None,
                circle_path(SvgPoint::new(knob_x, radius), radius - 4.0)?,
                true,
            )
            .with_attr("fill", "#ffffff")
            .with_attr("stroke", "rgba(0,0,0,0.08)"),
        )]);
        if self.animated {
            knob = knob.with_style(
                SvgNodeStyle::new().with_animation(
                    SvgAnimation::transform("translate", "180ms")
                        .with_from("0 0")
                        .with_to("0 0")
                        .with_fill("freeze"),
                ),
            );
        }
        scene = scene.with_node(SvgDocumentNode::Group(knob));
        Ok(scene.to_document())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgAntTimePickerPreset {
    pub value: String,
    pub theme: SvgTheme,
    pub tone: SvgComponentTone,
    pub size: SvgComponentSize,
    pub width: f32,
    pub height: f32,
}

impl Default for SvgAntTimePickerPreset {
    fn default() -> Self {
        Self {
            value: "09:30".to_string(),
            theme: SvgTheme::ant_default(),
            tone: SvgComponentTone::Primary,
            size: SvgComponentSize::Middle,
            width: 280.0,
            height: 190.0,
        }
    }
}

impl SvgAntTimePickerPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let control_h = self.theme.control_height(self.size);
        let mut scene = SvgComponentScene::new(self.width, self.height)?;
        scene = scene.with_node(SvgDocumentNode::Path(
            SvgPathArtifact::new(
                None,
                rounded_rect_path(
                    SvgRect::new(0.0, 0.0, self.width, control_h),
                    self.theme.corner_radius_for_size(self.size),
                )?,
                true,
            )
            .with_attr("fill", self.theme.tokens.surface.clone())
            .with_attr("stroke", self.theme.tokens.border.clone()),
        ));
        scene = scene.with_node(SvgDocumentNode::Text(
            SvgTextNode::new(14.0, control_h * 0.62, self.value.clone())
                .with_style(SvgTextMetrics::body(&self.theme).to_style()),
        ));
        let popup_y = control_h + 10.0;
        scene = scene.with_node(SvgDocumentNode::Path(
            SvgPathArtifact::new(
                None,
                rounded_rect_path(
                    SvgRect::new(0.0, popup_y, self.width, self.height - popup_y),
                    12.0,
                )?,
                true,
            )
            .with_attr("fill", self.theme.tokens.surface.clone())
            .with_attr("stroke", self.theme.tokens.border.clone()),
        ));
        let cols = [("09", 50.0), ("30", 140.0), ("AM", 220.0)];
        for (label, x) in cols {
            scene = scene.with_node(SvgDocumentNode::Path(
                SvgPathArtifact::new(
                    None,
                    rounded_rect_path(SvgRect::new(x - 26.0, popup_y + 26.0, 52.0, 34.0), 10.0)?,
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
            scene = scene.with_node(SvgDocumentNode::Text(
                SvgTextNode::new(x, popup_y + 48.0, label.to_string())
                    .with_anchor(SvgTextAnchor::Middle)
                    .with_style(
                        SvgTextMetrics::body(&self.theme)
                            .to_style()
                            .with_attr("font-weight", "700")
                            .with_attr(
                                "fill",
                                self.theme.tone_text(
                                    self.tone,
                                    SvgComponentVariant::Filled,
                                    SvgComponentState::Selected,
                                ),
                            ),
                    ),
            ));
        }
        Ok(scene.to_document())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgAntTransferPreset {
    pub source_title: String,
    pub target_title: String,
    pub source_items: Vec<String>,
    pub target_items: Vec<String>,
    pub theme: SvgTheme,
    pub tone: SvgComponentTone,
    pub width: f32,
    pub height: f32,
}

impl Default for SvgAntTransferPreset {
    fn default() -> Self {
        Self {
            source_title: "Available".to_string(),
            target_title: "Assigned".to_string(),
            source_items: vec![
                "Dashboard".to_string(),
                "Reports".to_string(),
                "Billing".to_string(),
            ],
            target_items: vec!["Settings".to_string(), "Users".to_string()],
            theme: SvgTheme::ant_default(),
            tone: SvgComponentTone::Primary,
            width: 420.0,
            height: 210.0,
        }
    }
}

impl SvgAntTransferPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let mut scene = SvgComponentScene::new(self.width, self.height)?;
        let panel_w = 160.0;
        for (x, title, items) in [
            (0.0, self.source_title.clone(), self.source_items.clone()),
            (
                self.width - panel_w,
                self.target_title.clone(),
                self.target_items.clone(),
            ),
        ] {
            scene = scene.with_node(SvgDocumentNode::Path(
                SvgPathArtifact::new(
                    None,
                    rounded_rect_path(SvgRect::new(x, 0.0, panel_w, self.height), 12.0)?,
                    true,
                )
                .with_attr("fill", self.theme.tokens.surface.clone())
                .with_attr("stroke", self.theme.tokens.border.clone()),
            ));
            scene = scene.with_node(SvgDocumentNode::Text(
                SvgTextNode::new(x + 14.0, 24.0, title).with_style(
                    SvgTextMetrics::body(&self.theme)
                        .to_style()
                        .with_attr("font-weight", "700"),
                ),
            ));
            for (idx, item) in items.iter().enumerate() {
                let y = 54.0 + idx as f32 * 28.0;
                scene = scene.with_node(SvgDocumentNode::Text(
                    SvgTextNode::new(x + 14.0, y, item.clone())
                        .with_style(SvgTextMetrics::body(&self.theme).to_style()),
                ));
            }
        }
        for (label, y) in [("\u{2192}", 82.0), ("\u{2190}", 126.0)] {
            scene = scene.with_node(SvgDocumentNode::Path(
                SvgPathArtifact::new(
                    None,
                    rounded_rect_path(
                        SvgRect::new(self.width * 0.5 - 22.0, y - 18.0, 44.0, 32.0),
                        10.0,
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
                SvgTextNode::new(self.width * 0.5, y + 4.0, label.to_string())
                    .with_anchor(SvgTextAnchor::Middle)
                    .with_style(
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
        }
        Ok(scene.to_document())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgAntTreeSelectPreset {
    pub value: String,
    pub tree: Vec<(usize, String)>,
    pub theme: SvgTheme,
    pub tone: SvgComponentTone,
    pub size: SvgComponentSize,
    pub width: f32,
    pub height: f32,
}

impl Default for SvgAntTreeSelectPreset {
    fn default() -> Self {
        Self {
            value: "Design / Icons".to_string(),
            tree: vec![
                (0, "Design".to_string()),
                (1, "Icons".to_string()),
                (1, "Illustrations".to_string()),
                (0, "Engineering".to_string()),
                (1, "Runtime".to_string()),
            ],
            theme: SvgTheme::ant_default(),
            tone: SvgComponentTone::Primary,
            size: SvgComponentSize::Middle,
            width: 320.0,
            height: 210.0,
        }
    }
}

impl SvgAntTreeSelectPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let control_h = self.theme.control_height(self.size);
        let mut scene = SvgComponentScene::new(self.width, self.height)?;
        scene = scene.with_node(SvgDocumentNode::Path(
            SvgPathArtifact::new(
                None,
                rounded_rect_path(
                    SvgRect::new(0.0, 0.0, self.width, control_h),
                    self.theme.corner_radius_for_size(self.size),
                )?,
                true,
            )
            .with_attr("fill", self.theme.tokens.surface.clone())
            .with_attr("stroke", self.theme.tokens.border.clone()),
        ));
        scene = scene.with_node(SvgDocumentNode::Text(
            SvgTextNode::new(14.0, control_h * 0.62, self.value.clone())
                .with_style(SvgTextMetrics::body(&self.theme).to_style()),
        ));
        let popup_y = control_h + 10.0;
        scene = scene.with_node(SvgDocumentNode::Path(
            SvgPathArtifact::new(
                None,
                rounded_rect_path(
                    SvgRect::new(0.0, popup_y, self.width, self.height - popup_y),
                    12.0,
                )?,
                true,
            )
            .with_attr("fill", self.theme.tokens.surface.clone())
            .with_attr("stroke", self.theme.tokens.border.clone()),
        ));
        for (idx, (depth, label)) in self.tree.iter().enumerate() {
            let y = popup_y + 26.0 + idx as f32 * 26.0;
            let x = 16.0 + *depth as f32 * 18.0;
            if *depth == 0 {
                scene = scene.with_node(SvgDocumentNode::Text(
                    SvgTextNode::new(x, y, "\u{25be}".to_string()).with_style(
                        SvgTextMetrics::caption(&self.theme)
                            .to_style()
                            .with_attr("fill", self.theme.tokens.text_muted.clone()),
                    ),
                ));
            }
            scene = scene.with_node(SvgDocumentNode::Text(
                SvgTextNode::new(x + 14.0, y, label.clone()).with_style(
                    SvgTextMetrics::body(&self.theme).to_style().with_attr(
                        "fill",
                        if idx == 1 {
                            self.theme.tone_fill(
                                self.tone,
                                SvgComponentVariant::Text,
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
pub struct SvgAntUploadPreset {
    pub title: String,
    pub hint: String,
    pub theme: SvgTheme,
    pub tone: SvgComponentTone,
    pub width: f32,
    pub height: f32,
}

impl Default for SvgAntUploadPreset {
    fn default() -> Self {
        Self {
            title: "Click or drag file to this area to upload".to_string(),
            hint: "Support for a single or bulk upload. Strictly prohibit uploading company data to untrusted environments.".to_string(),
            theme: SvgTheme::ant_default(),
            tone: SvgComponentTone::Primary,
            width: 380.0,
            height: 180.0,
        }
    }
}

impl SvgAntUploadPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let surface = SvgPathArtifact::new(
            None,
            rounded_rect_path(SvgRect::new(0.0, 0.0, self.width, self.height), 12.0)?,
            true,
        )
        .with_attr("fill", self.theme.tokens.background_alt.clone())
        .with_attr(
            "stroke",
            self.theme.tone_border(
                self.tone,
                SvgComponentVariant::Dashed,
                SvgComponentState::Default,
            ),
        )
        .with_attr("stroke-dasharray", "6 4");
        let icon = SvgPathArtifact::new(
            None,
            rounded_rect_path(SvgRect::new(self.width * 0.5 - 16.0, 28.0, 32.0, 32.0), 8.0)?,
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
        Ok(SvgComponentScene::new(self.width, self.height)?
            .with_node(SvgDocumentNode::Path(surface))
            .with_node(SvgDocumentNode::Path(icon))
            .with_node(SvgDocumentNode::Text(
                SvgTextNode::new(self.width * 0.5, 49.0, "\u{2191}")
                    .with_anchor(SvgTextAnchor::Middle)
                    .with_style(
                        SvgTextMetrics::body(&self.theme)
                            .to_style()
                            .with_attr("font-size", "18")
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
                SvgTextNode::new(self.width * 0.5, 88.0, self.title.clone())
                    .with_anchor(SvgTextAnchor::Middle)
                    .with_style(
                        SvgTextMetrics::body(&self.theme)
                            .to_style()
                            .with_attr("font-size", "14")
                            .with_attr("font-weight", "600"),
                    ),
            ))
            .with_node(text_block(
                30.0,
                110.0,
                self.width - 60.0,
                &self.hint,
                &SvgTextMetrics::caption(&self.theme),
                Some("ant-upload-hint"),
            ))
            .to_document())
    }
}
