use crate::ui::core::*;
use crate::ui::helpers::*;
use crate::{SvgComponentSize, SvgComponentState, SvgComponentTone, SvgComponentVariant, SvgTheme};
use crate::{
    SvgDocument, SvgDocumentNode, SvgError, SvgGroupNode, SvgPathArtifact, SvgTextAnchor,
    SvgTextNode, format_num,
};

#[derive(Clone, Debug, PartialEq)]
pub struct SvgAntFlexPreset {
    pub items: Vec<String>,
    pub theme: SvgTheme,
    pub size: SvgComponentSize,
    pub width: f32,
    pub height: f32,
}

impl Default for SvgAntFlexPreset {
    fn default() -> Self {
        Self {
            items: vec!["Start".into(), "Center".into(), "End".into()],
            theme: SvgTheme::ant_default(),
            size: SvgComponentSize::Middle,
            width: 360.0,
            height: 92.0,
        }
    }
}

impl SvgAntFlexPreset {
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
        let item_w = (self.width - 48.0) / self.items.len().max(1) as f32;
        for (idx, item) in self.items.iter().enumerate() {
            let x = 16.0 + idx as f32 * item_w;
            scene = scene.with_node(SvgDocumentNode::Path(
                SvgPathArtifact::new(
                    None,
                    rounded_rect_path(SvgRect::new(x, 24.0, item_w - 12.0, 44.0), 10.0)?,
                    true,
                )
                .with_attr(
                    "fill",
                    if idx == 1 {
                        self.theme.tone_fill(
                            SvgComponentTone::Primary,
                            SvgComponentVariant::Filled,
                            SvgComponentState::Default,
                        )
                    } else {
                        self.theme.tokens.background_alt.clone()
                    },
                )
                .with_attr("stroke", self.theme.tokens.border_soft.clone()),
            ));
            scene = scene.with_node(SvgDocumentNode::Text(
                SvgTextNode::new(x + (item_w - 12.0) * 0.5, 50.0, item.clone())
                    .with_anchor(SvgTextAnchor::Middle)
                    .with_style(SvgTextMetrics::body(&self.theme).to_style().with_attr(
                        "font-size",
                        format_num(self.theme.font_size_for_size(self.size), 2),
                    )),
            ));
        }
        Ok(scene.to_document())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgAntGridPreset {
    pub columns: usize,
    pub rows: usize,
    pub theme: SvgTheme,
    pub width: f32,
    pub height: f32,
}

impl Default for SvgAntGridPreset {
    fn default() -> Self {
        Self {
            columns: 4,
            rows: 3,
            theme: SvgTheme::ant_default(),
            width: 360.0,
            height: 220.0,
        }
    }
}

impl SvgAntGridPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let mut scene = SvgComponentScene::new(self.width, self.height)?;
        let cell_w = (self.width - 32.0) / self.columns.max(1) as f32;
        let cell_h = (self.height - 32.0) / self.rows.max(1) as f32;
        for row in 0..self.rows.max(1) {
            for col in 0..self.columns.max(1) {
                let x = 16.0 + col as f32 * cell_w;
                let y = 16.0 + row as f32 * cell_h;
                scene = scene.with_node(SvgDocumentNode::Path(
                    SvgPathArtifact::new(
                        None,
                        rounded_rect_path(SvgRect::new(x, y, cell_w - 8.0, cell_h - 8.0), 10.0)?,
                        true,
                    )
                    .with_attr(
                        "fill",
                        if row == 0 && col == 0 {
                            self.theme.tone_fill(
                                SvgComponentTone::Primary,
                                SvgComponentVariant::Filled,
                                SvgComponentState::Default,
                            )
                        } else {
                            self.theme.tokens.surface.clone()
                        },
                    )
                    .with_attr("stroke", self.theme.tokens.border.clone()),
                ));
            }
        }
        Ok(scene.to_document())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgAntLayoutPreset {
    pub theme: SvgTheme,
    pub width: f32,
    pub height: f32,
}

impl Default for SvgAntLayoutPreset {
    fn default() -> Self {
        Self {
            theme: SvgTheme::ant_default(),
            width: 420.0,
            height: 240.0,
        }
    }
}

impl SvgAntLayoutPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let mut scene = SvgComponentScene::new(self.width, self.height)?;
        scene = scene.with_node(SvgDocumentNode::Path(
            SvgPathArtifact::new(
                None,
                rounded_rect_path(SvgRect::new(0.0, 0.0, self.width, self.height), 16.0)?,
                true,
            )
            .with_attr("fill", self.theme.tokens.background.clone()),
        ));
        scene = scene.with_node(SvgDocumentNode::Path(
            SvgPathArtifact::new(
                None,
                rounded_rect_path(SvgRect::new(0.0, 0.0, self.width, 46.0), 16.0)?,
                true,
            )
            .with_attr("fill", self.theme.tokens.text.clone()),
        ));
        scene = scene.with_node(SvgDocumentNode::Path(
            SvgPathArtifact::new(
                None,
                rounded_rect_path(SvgRect::new(0.0, 38.0, 96.0, self.height - 38.0), 0.0)?,
                true,
            )
            .with_attr("fill", self.theme.tokens.surface_alt.clone()),
        ));
        scene = scene.with_node(SvgDocumentNode::Path(
            SvgPathArtifact::new(
                None,
                rounded_rect_path(
                    SvgRect::new(116.0, 66.0, self.width - 136.0, self.height - 86.0),
                    14.0,
                )?,
                true,
            )
            .with_attr("fill", self.theme.tokens.surface.clone())
            .with_attr("stroke", self.theme.tokens.border.clone()),
        ));
        Ok(scene.to_document())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgAntMasonryPreset {
    pub columns: usize,
    pub theme: SvgTheme,
    pub width: f32,
    pub height: f32,
}

impl Default for SvgAntMasonryPreset {
    fn default() -> Self {
        Self {
            columns: 4,
            theme: SvgTheme::ant_default(),
            width: 360.0,
            height: 240.0,
        }
    }
}

impl SvgAntMasonryPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let mut scene = SvgComponentScene::new(self.width, self.height)?;
        let col_w = (self.width - 32.0) / self.columns.max(1) as f32;
        let heights = [52.0, 86.0, 66.0, 98.0, 74.0, 58.0, 82.0, 68.0];
        let mut offsets = vec![16.0; self.columns.max(1)];
        for (idx, h) in heights.iter().enumerate() {
            let col = idx % self.columns.max(1);
            let x = 16.0 + col as f32 * col_w;
            let y = offsets[col];
            offsets[col] += *h + 12.0;
            scene = scene.with_node(SvgDocumentNode::Path(
                SvgPathArtifact::new(
                    None,
                    rounded_rect_path(SvgRect::new(x, y, col_w - 10.0, *h), 10.0)?,
                    true,
                )
                .with_attr(
                    "fill",
                    if idx % 3 == 0 {
                        self.theme.tone_fill(
                            SvgComponentTone::Primary,
                            SvgComponentVariant::Filled,
                            SvgComponentState::Default,
                        )
                    } else {
                        self.theme.tokens.surface.clone()
                    },
                )
                .with_attr("stroke", self.theme.tokens.border.clone()),
            ));
        }
        Ok(scene.to_document())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgAntSpacePreset {
    pub labels: Vec<String>,
    pub theme: SvgTheme,
    pub size: SvgComponentSize,
    pub width: f32,
    pub height: f32,
}

impl Default for SvgAntSpacePreset {
    fn default() -> Self {
        Self {
            labels: vec!["Region".into(), "Team".into(), "Stage".into()],
            theme: SvgTheme::ant_default(),
            size: SvgComponentSize::Middle,
            width: 320.0,
            height: 70.0,
        }
    }
}

impl SvgAntSpacePreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let mut group = SvgGroupNode::new(Vec::new());
        let mut x = 8.0;
        for label in &self.labels {
            let w = estimate_text_width(label, &SvgTextMetrics::body(&self.theme)) + 28.0;
            group.children.push(SvgDocumentNode::Path(
                SvgPathArtifact::new(
                    None,
                    rounded_rect_path(SvgRect::new(x, 16.0, w, 36.0), 10.0)?,
                    true,
                )
                .with_attr("fill", self.theme.tokens.surface.clone())
                .with_attr("stroke", self.theme.tokens.border.clone()),
            ));
            group.children.push(SvgDocumentNode::Text(
                SvgTextNode::new(x + w * 0.5, 39.0, label.clone())
                    .with_anchor(SvgTextAnchor::Middle)
                    .with_style(SvgTextMetrics::body(&self.theme).to_style().with_attr(
                        "font-size",
                        format_num(self.theme.font_size_for_size(self.size), 2),
                    )),
            ));
            x += w + 12.0;
        }
        Ok(SvgComponentScene::new(self.width, self.height)?
            .with_node(SvgDocumentNode::Group(group))
            .to_document())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgAntSplitterPreset {
    pub ratio: f32,
    pub theme: SvgTheme,
    pub width: f32,
    pub height: f32,
}

impl Default for SvgAntSplitterPreset {
    fn default() -> Self {
        Self {
            ratio: 0.38,
            theme: SvgTheme::ant_default(),
            width: 420.0,
            height: 220.0,
        }
    }
}

impl SvgAntSplitterPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let split_x = 12.0 + (self.width - 24.0) * self.ratio.clamp(0.15, 0.85);
        let mut scene = SvgComponentScene::new(self.width, self.height)?;
        scene = scene.with_node(SvgDocumentNode::Path(
            SvgPathArtifact::new(
                None,
                rounded_rect_path(SvgRect::new(0.0, 0.0, self.width, self.height), 14.0)?,
                true,
            )
            .with_attr("fill", self.theme.tokens.background.clone()),
        ));
        scene = scene.with_node(SvgDocumentNode::Path(
            SvgPathArtifact::new(
                None,
                rounded_rect_path(
                    SvgRect::new(12.0, 12.0, split_x - 18.0, self.height - 24.0),
                    12.0,
                )?,
                true,
            )
            .with_attr("fill", self.theme.tokens.surface.clone())
            .with_attr("stroke", self.theme.tokens.border.clone()),
        ));
        scene = scene.with_node(SvgDocumentNode::Path(
            SvgPathArtifact::new(
                None,
                rounded_rect_path(
                    SvgRect::new(
                        split_x + 6.0,
                        12.0,
                        self.width - split_x - 18.0,
                        self.height - 24.0,
                    ),
                    12.0,
                )?,
                true,
            )
            .with_attr("fill", self.theme.tokens.surface.clone())
            .with_attr("stroke", self.theme.tokens.border.clone()),
        ));
        scene = scene.with_node(SvgDocumentNode::Path(
            SvgPathArtifact::new(
                None,
                rounded_rect_path(
                    SvgRect::new(split_x - 2.0, 28.0, 4.0, self.height - 56.0),
                    2.0,
                )?,
                true,
            )
            .with_attr("fill", self.theme.tokens.border_soft.clone()),
        ));
        Ok(scene.to_document())
    }
}
