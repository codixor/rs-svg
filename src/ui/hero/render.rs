use super::model::{
    SvgHeroButtonAction, SvgHeroGalleryPreset, SvgHeroIllustrationPreset, SvgHeroLinkAction,
    SvgHeroStyle,
};
use crate::SvgTheme;
use crate::{
    SvgAnimation, SvgAnimationRepeat, SvgButtonPreset, SvgDashboardWidgetPreset,
    SvgDecorativeBackgroundKind, SvgDecorativeBackgroundPreset, SvgDefs, SvgDocument,
    SvgDocumentNode, SvgError, SvgGradientStop, SvgGroupNode, SvgLinkNode, SvgNodeStyle,
    SvgPathArtifact, SvgPathCommand, SvgPathWriteCfg, SvgPoint, SvgRadialGradientDef, SvgTextNode,
    emit_cubic_path_data, format_num, rounded_rect_path, serialize_path_commands, simplify_points,
};

use super::super::core::*;
use super::super::helpers::*;

impl SvgHeroIllustrationPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let mut defs = hero_defs(&self.theme);
        let mut scene = SvgComponentScene::new(self.width, self.height)?;

        let background = SvgDecorativeBackgroundPreset {
            theme: self.theme.clone(),
            width: self.width,
            height: self.height,
            animated: self.animated,
            kind: background_kind(self.style),
        }
        .to_node()?;
        scene = scene.with_node(background);

        match self.style {
            SvgHeroStyle::Spotlight => {
                let blob = blob_group(self, 720.0, 210.0, 1.0)?;
                scene = scene
                    .with_node(blob)
                    .with_node(copy_block(self, 72.0, 92.0, 390.0)?)
                    .with_node(action_row(self, 56.0, 228.0, 320.0, 276.0, &mut defs)?);
            }
            SvgHeroStyle::SplitPanel => {
                let widget = extract_document_node(merge_document(
                    &mut defs,
                    SvgDashboardWidgetPreset {
                        title: "Revenue pulse".into(),
                        value: "$128.4k".into(),
                        delta: "+8.4%".into(),
                        theme: self.theme.clone(),
                        width: 360.0,
                        height: 236.0,
                        ..Default::default()
                    }
                    .to_document()?,
                ));
                scene = scene
                    .with_node(metric_strip(self, 560.0, 82.0)?)
                    .with_node(copy_block(self, 72.0, 86.0, 404.0)?)
                    .with_node(action_row(self, 56.0, 240.0, 328.0, 288.0, &mut defs)?)
                    .with_node(translated_node(widget, 548.0, 118.0));
            }
            SvgHeroStyle::CenterStage => {
                let blob = blob_group(self, self.width * 0.5, self.height * 0.5, 1.18)?;
                scene = scene
                    .with_node(blob)
                    .with_node(centered_copy_block(self, self.width * 0.5, 104.0, 520.0)?)
                    .with_node(centered_action_row(
                        self,
                        self.width * 0.5,
                        248.0,
                        344.0,
                        &mut defs,
                    )?);
            }
            SvgHeroStyle::Editorial => {
                scene = scene
                    .with_node(editorial_frame(self, 580.0, 40.0)?)
                    .with_node(copy_block(self, 72.0, 104.0, 360.0)?)
                    .with_node(action_row(self, 56.0, 252.0, 314.0, 302.0, &mut defs)?)
                    .with_node(editorial_accent(self)?);
            }
        }

        scene = scene.with_defs(defs);
        Ok(scene.to_document())
    }
}

impl SvgHeroGalleryPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let mut defs = hero_defs(&self.theme);
        defs.filters
            .push(outer_shadow_filter("hero-gallery-shadow", &self.theme));

        let mut scene = SvgComponentScene::new(self.width, self.height)?;
        let background = SvgDecorativeBackgroundPreset {
            theme: self.theme.clone(),
            width: self.width,
            height: self.height,
            animated: false,
            kind: SvgDecorativeBackgroundKind::Mesh,
        }
        .to_node()?;
        scene = scene
            .with_node(background)
            .with_node(SvgDocumentNode::Text(
                SvgTextNode::new(72.0, 84.0, self.title.clone()).with_style(
                    SvgTextMetrics::heading(&self.theme)
                        .to_style()
                        .with_attr("font-size", "38"),
                ),
            ))
            .with_node(text_block(
                72.0,
                122.0,
                560.0,
                &self.subtitle,
                &SvgTextMetrics::body(&self.theme),
                Some("hero-gallery-subtitle"),
            ));

        let gutter = 28.0;
        let frame_x = 72.0;
        let frame_y = 194.0;
        let card_width = ((self.width - frame_x * 2.0) - gutter) * 0.5;
        let card_height = ((self.height - frame_y - 72.0) - gutter) * 0.5;
        let styles = [
            SvgHeroStyle::Spotlight,
            SvgHeroStyle::SplitPanel,
            SvgHeroStyle::CenterStage,
            SvgHeroStyle::Editorial,
        ];

        for (index, style) in styles.into_iter().enumerate() {
            let column = (index % 2) as f32;
            let row = (index / 2) as f32;
            let x = frame_x + column * (card_width + gutter);
            let y = frame_y + row * (card_height + gutter);
            scene = scene.with_node(hero_gallery_card(
                self,
                SvgRect::new(x, y, card_width, card_height),
                style,
            )?);
        }

        scene = scene.with_defs(defs);
        for attr in self.theme.tokens.attrs_for_root() {
            scene = scene.with_attr(attr.name, attr.value);
        }
        Ok(scene.to_document())
    }
}

fn background_kind(style: SvgHeroStyle) -> SvgDecorativeBackgroundKind {
    match style {
        SvgHeroStyle::Spotlight => SvgDecorativeBackgroundKind::Orbs,
        SvgHeroStyle::SplitPanel => SvgDecorativeBackgroundKind::GridGlow,
        SvgHeroStyle::CenterStage => SvgDecorativeBackgroundKind::Aurora,
        SvgHeroStyle::Editorial => SvgDecorativeBackgroundKind::Facets,
    }
}

fn hero_defs(theme: &SvgTheme) -> SvgDefs {
    let mut defs = SvgDefs::default();
    defs.radial_gradients.push(
        SvgRadialGradientDef::new("hero-orb")
            .with_center("50%", "50%", "60%")
            .with_stop(SvgGradientStop::new("0%", theme.tokens.accent.clone()).with_opacity(0.95))
            .with_stop(
                SvgGradientStop::new("100%", theme.tokens.accent_alt.clone()).with_opacity(0.12),
            ),
    );
    defs.filters.push(soft_blur_filter("hero-blur", 24.0));
    defs
}

fn merge_document(defs: &mut SvgDefs, doc: SvgDocument) -> SvgDocument {
    defs.linear_gradients
        .extend(doc.defs.linear_gradients.clone());
    defs.radial_gradients
        .extend(doc.defs.radial_gradients.clone());
    defs.filters.extend(doc.defs.filters.clone());
    defs.symbols.extend(doc.defs.symbols.clone());
    doc
}

fn extract_document_node(mut doc: SvgDocument) -> SvgDocumentNode {
    if doc.nodes.len() == 1 {
        doc.nodes.remove(0)
    } else {
        SvgDocumentNode::Group(SvgGroupNode::new(doc.nodes))
    }
}

fn hero_button_node(
    defs: &mut SvgDefs,
    theme: &SvgTheme,
    animated: bool,
    action: &SvgHeroButtonAction,
) -> Result<SvgDocumentNode, SvgError> {
    let doc = SvgButtonPreset {
        theme: theme.clone(),
        label: action.label.clone(),
        state: action.state,
        width: action.width,
        height: action.height,
        animated,
        link: action.link.clone(),
    }
    .to_document()?;
    Ok(extract_document_node(merge_document(defs, doc)))
}

fn hero_link_node(
    x: f32,
    y: f32,
    theme: &SvgTheme,
    action: &SvgHeroLinkAction,
) -> Result<SvgDocumentNode, SvgError> {
    let text = SvgDocumentNode::Text(
        SvgTextNode::new(x, y, action.label.clone()).with_style(
            SvgTextMetrics::body(theme)
                .to_style()
                .with_attr("font-size", "15")
                .with_attr("font-weight", "700")
                .with_attr("fill", theme.tokens.text.clone()),
        ),
    );
    let underline = SvgDocumentNode::Path(
        SvgPathArtifact::new(
            None,
            serialize_path_commands(
                &[
                    SvgPathCommand::MoveTo(SvgPoint::new(x, y + 8.0)),
                    SvgPathCommand::LineTo(SvgPoint::new(
                        x + action.label.len() as f32 * 8.2,
                        y + 8.0,
                    )),
                ],
                SvgPathWriteCfg::default(),
            )?,
            false,
        )
        .with_attr("fill", "none")
        .with_attr("stroke", theme.tokens.accent.clone())
        .with_attr("stroke-width", "1.8")
        .with_attr("stroke-linecap", "round"),
    );
    let mut link = SvgLinkNode::new(action.href.clone(), vec![text, underline]).with_style(
        SvgNodeStyle::new()
            .with_attr("data-hero-link", "true")
            .with_attr("cursor", "pointer"),
    );
    if let Some(target) = &action.target {
        link = link.with_target(target.clone());
    }
    if let Some(rel) = &action.rel {
        link = link.with_rel(rel.clone());
    }
    Ok(SvgDocumentNode::Link(link))
}

fn copy_block(
    preset: &SvgHeroIllustrationPreset,
    x: f32,
    y: f32,
    subtitle_width: f32,
) -> Result<SvgDocumentNode, SvgError> {
    let title_y = y + 38.0;
    let subtitle_y = y + 80.0;
    let mut children = Vec::new();
    if let Some(eyebrow) = &preset.eyebrow {
        children.push(SvgDocumentNode::Text(
            SvgTextNode::new(x, y, eyebrow.clone()).with_style(
                SvgTextMetrics::caption(&preset.theme)
                    .to_style()
                    .with_attr("font-size", "13")
                    .with_attr("font-weight", "800")
                    .with_attr("letter-spacing", "0.6")
                    .with_attr("fill", preset.theme.tokens.accent.clone()),
            ),
        ));
    }
    children.push(SvgDocumentNode::Text(
        SvgTextNode::new(x, title_y, preset.title.clone()).with_style(
            SvgTextMetrics::heading(&preset.theme)
                .to_style()
                .with_attr("font-size", "48"),
        ),
    ));
    children.push(text_block(
        x,
        subtitle_y,
        subtitle_width,
        &preset.subtitle,
        &SvgTextMetrics::body(&preset.theme),
        Some("hero-subtitle"),
    ));
    Ok(SvgDocumentNode::Group(SvgGroupNode::new(children)))
}

fn centered_copy_block(
    preset: &SvgHeroIllustrationPreset,
    center_x: f32,
    y: f32,
    subtitle_width: f32,
) -> Result<SvgDocumentNode, SvgError> {
    let left = center_x - subtitle_width * 0.5;
    let copy = copy_block(preset, left, y, subtitle_width)?;
    Ok(SvgDocumentNode::Group(
        SvgGroupNode::new(vec![copy])
            .with_style(SvgNodeStyle::new().with_attr("text-align", "center")),
    ))
}

fn action_row(
    preset: &SvgHeroIllustrationPreset,
    button_x: f32,
    button_y: f32,
    link_x: f32,
    link_y: f32,
    defs: &mut SvgDefs,
) -> Result<SvgDocumentNode, SvgError> {
    let button = translated_node(
        hero_button_node(defs, &preset.theme, preset.animated, &preset.primary_action)?,
        button_x,
        button_y,
    );
    let mut children = vec![button];
    if let Some(secondary) = &preset.secondary_action {
        children.push(hero_link_node(link_x, link_y, &preset.theme, secondary)?);
    }
    Ok(SvgDocumentNode::Group(SvgGroupNode::new(children)))
}

fn centered_action_row(
    preset: &SvgHeroIllustrationPreset,
    center_x: f32,
    button_y: f32,
    button_width: f32,
    defs: &mut SvgDefs,
) -> Result<SvgDocumentNode, SvgError> {
    let button_x = center_x - button_width * 0.5;
    let button = translated_node(
        hero_button_node(defs, &preset.theme, preset.animated, &preset.primary_action)?,
        button_x,
        button_y,
    );
    let mut children = vec![button];
    if let Some(secondary) = &preset.secondary_action {
        let underline_width = secondary_label_width(&secondary.label);
        let link_y = button_y + preset.primary_action.height + 26.0;
        children.push(hero_link_node(
            center_x - underline_width * 0.5,
            link_y,
            &preset.theme,
            secondary,
        )?);
    }
    Ok(SvgDocumentNode::Group(SvgGroupNode::new(children)))
}

fn blob_group(
    preset: &SvgHeroIllustrationPreset,
    cx: f32,
    cy: f32,
    scale: f32,
) -> Result<SvgDocumentNode, SvgError> {
    let blob_points = vec![
        SvgPoint::new(cx - 140.0 * scale, cy - 120.0 * scale),
        SvgPoint::new(cx + 40.0 * scale, cy - 146.0 * scale),
        SvgPoint::new(cx + 154.0 * scale, cy - 48.0 * scale),
        SvgPoint::new(cx + 120.0 * scale, cy + 104.0 * scale),
        SvgPoint::new(cx - 30.0 * scale, cy + 142.0 * scale),
        SvgPoint::new(cx - 164.0 * scale, cy + 64.0 * scale),
        SvgPoint::new(cx - 186.0 * scale, cy - 54.0 * scale),
    ];
    let smooth = simplify_points(&blob_points, 2.0, true);
    let blob = emit_cubic_path_data(&smooth, true, 0.5)?;
    let blob = SvgPathArtifact::new(None, blob, true)
        .with_attr("fill", "url(#hero-orb)")
        .with_attr("filter", "url(#hero-blur)");

    let mut group = SvgGroupNode::new(vec![SvgDocumentNode::Path(blob)]);
    if preset.animated {
        group = group.with_style(
            SvgNodeStyle::new().with_animation(
                SvgAnimation::transform("rotate", "10s")
                    .with_values([
                        format!("0 {} {}", format_num(cx, 1), format_num(cy, 1)),
                        format!("4 {} {}", format_num(cx, 1), format_num(cy, 1)),
                        format!("0 {} {}", format_num(cx, 1), format_num(cy, 1)),
                    ])
                    .with_repeat(SvgAnimationRepeat::Indefinite),
            ),
        );
    }
    Ok(SvgDocumentNode::Group(group))
}

fn metric_strip(
    preset: &SvgHeroIllustrationPreset,
    x: f32,
    y: f32,
) -> Result<SvgDocumentNode, SvgError> {
    let panel = rounded_rect_path(SvgRect::new(x, y, 280.0, 42.0), 21.0)?;
    let surface = SvgDocumentNode::Path(
        SvgPathArtifact::new(None, panel, true)
            .with_attr("fill", preset.theme.tokens.surface_alt.clone())
            .with_attr("fill-opacity", "0.86")
            .with_attr("stroke", preset.theme.tokens.border.clone())
            .with_attr("stroke-width", preset.theme.border_width.to_string()),
    );
    let labels = ["Typed layouts", "Glass surfaces", "Linked CTAs"];
    let values = ["12", "5", "2"];
    let mut children = vec![surface];
    for (index, (label, value)) in labels.into_iter().zip(values).enumerate() {
        let cell_x = x + 24.0 + index as f32 * 86.0;
        children.push(SvgDocumentNode::Text(
            SvgTextNode::new(cell_x, y + 18.0, value).with_style(
                SvgTextMetrics::heading(&preset.theme)
                    .to_style()
                    .with_attr("font-size", "18"),
            ),
        ));
        children.push(SvgDocumentNode::Text(
            SvgTextNode::new(cell_x, y + 32.0, label).with_style(
                SvgTextMetrics::caption(&preset.theme)
                    .to_style()
                    .with_attr("font-size", "11")
                    .with_attr("fill", preset.theme.tokens.text_muted.clone()),
            ),
        ));
    }
    Ok(SvgDocumentNode::Group(SvgGroupNode::new(children)))
}

fn editorial_frame(
    preset: &SvgHeroIllustrationPreset,
    x: f32,
    y: f32,
) -> Result<SvgDocumentNode, SvgError> {
    let outer = SvgDocumentNode::Path(
        SvgPathArtifact::new(
            None,
            rounded_rect_path(SvgRect::new(x, y, 312.0, 320.0), 28.0)?,
            true,
        )
        .with_attr("fill", preset.theme.tokens.surface.clone())
        .with_attr("fill-opacity", "0.86")
        .with_attr("stroke", preset.theme.tokens.border.clone())
        .with_attr("stroke-width", preset.theme.border_width.to_string())
        .with_attr("filter", "url(#hero-blur)"),
    );
    let accent_band = SvgDocumentNode::Path(
        SvgPathArtifact::new(
            None,
            rounded_rect_path(SvgRect::new(x + 24.0, y + 26.0, 264.0, 56.0), 18.0)?,
            true,
        )
        .with_attr("fill", preset.theme.tokens.accent.clone())
        .with_attr("fill-opacity", "0.18")
        .with_attr("stroke", "none"),
    );
    let body = SvgDocumentNode::Text(
        SvgTextNode::new(
            x + 32.0,
            y + 64.0,
            "Design systems with typed paths, layout, and motion.",
        )
        .with_style(
            SvgTextMetrics::body(&preset.theme)
                .to_style()
                .with_attr("font-size", "18"),
        ),
    );
    let stat = metric_strip(preset, x + 16.0, y + 224.0)?;
    Ok(SvgDocumentNode::Group(SvgGroupNode::new(vec![
        outer,
        accent_band,
        body,
        stat,
    ])))
}

fn editorial_accent(preset: &SvgHeroIllustrationPreset) -> Result<SvgDocumentNode, SvgError> {
    let path = rounded_rect_path(SvgRect::new(460.0, 84.0, 18.0, 212.0), 9.0)?;
    Ok(SvgDocumentNode::Path(
        SvgPathArtifact::new(None, path, true)
            .with_attr("fill", preset.theme.tokens.accent_alt.clone())
            .with_attr("fill-opacity", "0.56"),
    ))
}

fn hero_gallery_card(
    gallery: &SvgHeroGalleryPreset,
    frame: SvgRect,
    style: SvgHeroStyle,
) -> Result<SvgDocumentNode, SvgError> {
    let surface = SvgDocumentNode::Path(
        SvgPathArtifact::new(None, rounded_rect_path(frame, 30.0)?, true)
            .with_attr("fill", gallery.theme.tokens.surface.clone())
            .with_attr("fill-opacity", "0.82")
            .with_attr("stroke", gallery.theme.tokens.border.clone())
            .with_attr("stroke-width", format_num(gallery.theme.border_width, 2))
            .with_attr("filter", "url(#hero-gallery-shadow)"),
    );
    let inset = SvgRect::new(
        frame.x + 1.0,
        frame.y + 1.0,
        frame.width - 2.0,
        frame.height - 2.0,
    );
    let inner = SvgDocumentNode::Path(
        SvgPathArtifact::new(None, rounded_rect_path(inset, 29.0)?, true)
            .with_attr("fill", "none")
            .with_attr("stroke", gallery.theme.tokens.border_soft.clone())
            .with_attr("stroke-width", "1"),
    );

    let style_label = gallery_style_label(style);
    let style_caption = SvgDocumentNode::Text(
        SvgTextNode::new(frame.x + 24.0, frame.y + 32.0, style_label).with_style(
            SvgTextMetrics::caption(&gallery.theme)
                .to_style()
                .with_attr("font-size", "12")
                .with_attr("font-weight", "800")
                .with_attr("letter-spacing", "0.5")
                .with_attr("fill", gallery.theme.tokens.accent.clone()),
        ),
    );
    let preview = hero_gallery_preview(
        gallery,
        SvgRect::new(
            frame.x + 28.0,
            frame.y + 58.0,
            frame.width - 56.0,
            frame.height - 92.0,
        ),
        style,
    )?;

    Ok(SvgDocumentNode::Group(SvgGroupNode::new(vec![
        surface,
        inner,
        style_caption,
        preview,
    ])))
}

fn gallery_style_label(style: SvgHeroStyle) -> &'static str {
    match style {
        SvgHeroStyle::Spotlight => "Spotlight",
        SvgHeroStyle::SplitPanel => "Split panel",
        SvgHeroStyle::CenterStage => "Center stage",
        SvgHeroStyle::Editorial => "Editorial",
    }
}

fn gallery_preview_preset(
    gallery: &SvgHeroGalleryPreset,
    style: SvgHeroStyle,
    width: f32,
    height: f32,
) -> SvgHeroIllustrationPreset {
    let (eyebrow, title, subtitle, action) = match style {
        SvgHeroStyle::Spotlight => (
            Some("Launch flow"),
            "Bring product reveals into focus",
            "A layered hero with ambient depth, strong headline hierarchy, and direct CTAs.",
            "Preview kit",
        ),
        SvgHeroStyle::SplitPanel => (
            Some("Ops pulse"),
            "Pair copy with a living panel",
            "Strong for dashboards, launches, and data-backed stories where the proof sits beside the pitch.",
            "Ship the view",
        ),
        SvgHeroStyle::CenterStage => (
            Some("Campaign mode"),
            "Let the headline own the frame",
            "Centered composition for launches and statements where the message should feel calm and dominant.",
            "Open launch",
        ),
        SvgHeroStyle::Editorial => (
            Some("Narrative"),
            "Mix copy, framing, and contrast",
            "Editorial balance for thought pieces, docs, and showcases that need art direction without noise.",
            "Read story",
        ),
    };

    SvgHeroIllustrationPreset {
        title: title.to_string(),
        subtitle: subtitle.to_string(),
        eyebrow: eyebrow.map(str::to_string),
        theme: gallery.theme.clone(),
        width,
        height,
        animated: false,
        style,
        primary_action: SvgHeroButtonAction::new(action).with_size(136.0, 42.0),
        secondary_action: Some(SvgHeroLinkAction::new("Style notes", "/hero")),
    }
}

fn hero_gallery_preview(
    gallery: &SvgHeroGalleryPreset,
    frame: SvgRect,
    style: SvgHeroStyle,
) -> Result<SvgDocumentNode, SvgError> {
    let preview = gallery_preview_preset(gallery, style, frame.width, frame.height);
    match style {
        SvgHeroStyle::Spotlight => hero_gallery_spotlight(&preview, frame),
        SvgHeroStyle::SplitPanel => hero_gallery_split_panel(&preview, frame),
        SvgHeroStyle::CenterStage => hero_gallery_center_stage(&preview, frame),
        SvgHeroStyle::Editorial => hero_gallery_editorial(&preview, frame),
    }
}

fn hero_gallery_spotlight(
    preview: &SvgHeroIllustrationPreset,
    frame: SvgRect,
) -> Result<SvgDocumentNode, SvgError> {
    let button_x = frame.x + 12.0;
    let button_y = frame.y + frame.height - 48.0;
    let mut children = vec![
        blob_group(
            preview,
            frame.x + frame.width - 96.0,
            frame.y + frame.height * 0.48,
            0.48,
        )?,
        preview_copy_block(preview, frame.x + 12.0, frame.y + 18.0, 210.0),
        preview_cta_chip(
            button_x,
            button_y,
            134.0,
            preview,
            &preview.primary_action.label,
        )?,
    ];
    if let Some(secondary) = &preview.secondary_action {
        children.push(preview_link_label(
            button_x + 154.0,
            button_y + 20.0,
            preview,
            &secondary.label,
        ));
    }
    Ok(SvgDocumentNode::Group(SvgGroupNode::new(children)))
}

fn hero_gallery_split_panel(
    preview: &SvgHeroIllustrationPreset,
    frame: SvgRect,
) -> Result<SvgDocumentNode, SvgError> {
    let panel = SvgRect::new(frame.x + frame.width - 188.0, frame.y + 22.0, 176.0, 120.0);
    let panel_surface = SvgDocumentNode::Path(
        SvgPathArtifact::new(None, rounded_rect_path(panel, 22.0)?, true)
            .with_attr("fill", preview.theme.tokens.surface_alt.clone())
            .with_attr("fill-opacity", "0.88")
            .with_attr("stroke", preview.theme.tokens.border.clone())
            .with_attr("stroke-width", format_num(preview.theme.border_width, 2)),
    );
    let mut bars = vec![
        panel_surface,
        preview_copy_block(preview, frame.x + 12.0, frame.y + 18.0, 190.0),
    ];
    for (index, width) in [108.0_f32, 142.0, 92.0].into_iter().enumerate() {
        let row = SvgRect::new(
            panel.x + 18.0,
            panel.y + 34.0 + index as f32 * 24.0,
            width,
            10.0,
        );
        bars.push(SvgDocumentNode::Path(
            SvgPathArtifact::new(None, rounded_rect_path(row, 5.0)?, true)
                .with_attr("fill", preview.theme.tokens.accent.clone())
                .with_attr("fill-opacity", if index == 1 { "0.64" } else { "0.38" }),
        ));
    }
    bars.push(preview_stat_chip(
        panel.x + 18.0,
        panel.y + 88.0,
        preview.theme.tokens.success.clone(),
        "+14%",
    )?);
    bars.push(preview_cta_chip(
        frame.x + 12.0,
        frame.y + frame.height - 48.0,
        140.0,
        preview,
        &preview.primary_action.label,
    )?);
    Ok(SvgDocumentNode::Group(SvgGroupNode::new(bars)))
}

fn hero_gallery_center_stage(
    preview: &SvgHeroIllustrationPreset,
    frame: SvgRect,
) -> Result<SvgDocumentNode, SvgError> {
    let button_width = 144.0;
    let button_x = frame.center().x - button_width * 0.5;
    let button_y = frame.y + frame.height - 60.0;
    let mut children = vec![
        blob_group(
            preview,
            frame.x + frame.width * 0.5,
            frame.y + frame.height * 0.46,
            0.62,
        )?,
        preview_centered_copy_block(preview, frame.center().x, frame.y + 14.0, 248.0),
        preview_cta_chip(
            button_x,
            button_y,
            button_width,
            preview,
            &preview.primary_action.label,
        )?,
    ];
    if let Some(secondary) = &preview.secondary_action {
        let label_width = secondary_label_width(&secondary.label);
        children.push(preview_link_label(
            frame.center().x - label_width * 0.5,
            button_y + 48.0,
            preview,
            &secondary.label,
        ));
    }
    Ok(SvgDocumentNode::Group(SvgGroupNode::new(children)))
}

fn hero_gallery_editorial(
    preview: &SvgHeroIllustrationPreset,
    frame: SvgRect,
) -> Result<SvgDocumentNode, SvgError> {
    let panel = SvgRect::new(frame.x + frame.width - 184.0, frame.y + 16.0, 168.0, 144.0);
    let outer = SvgDocumentNode::Path(
        SvgPathArtifact::new(None, rounded_rect_path(panel, 20.0)?, true)
            .with_attr("fill", preview.theme.tokens.surface.clone())
            .with_attr("fill-opacity", "0.9")
            .with_attr("stroke", preview.theme.tokens.border.clone())
            .with_attr("stroke-width", format_num(preview.theme.border_width, 2)),
    );
    let band = SvgDocumentNode::Path(
        SvgPathArtifact::new(
            None,
            rounded_rect_path(
                SvgRect::new(panel.x + 14.0, panel.y + 14.0, panel.width - 28.0, 26.0),
                12.0,
            )?,
            true,
        )
        .with_attr("fill", preview.theme.tokens.accent.clone())
        .with_attr("fill-opacity", "0.18"),
    );
    let rail = SvgDocumentNode::Path(
        SvgPathArtifact::new(
            None,
            rounded_rect_path(
                SvgRect::new(
                    frame.x + frame.width - 12.0,
                    frame.y + 18.0,
                    6.0,
                    frame.height - 36.0,
                ),
                3.0,
            )?,
            true,
        )
        .with_attr("fill", preview.theme.tokens.accent_alt.clone())
        .with_attr("fill-opacity", "0.64"),
    );
    let body = text_block(
        panel.x + 18.0,
        panel.y + 62.0,
        panel.width - 36.0,
        "Typed motion, layered surfaces, and clear content framing.",
        &SvgTextMetrics::caption(&preview.theme).clone(),
        Some("hero-editorial-caption"),
    );
    let children = vec![
        preview_copy_block(preview, frame.x + 12.0, frame.y + 18.0, 184.0),
        outer,
        band,
        body,
        rail,
        preview_cta_chip(
            frame.x + 12.0,
            frame.y + frame.height - 46.0,
            132.0,
            preview,
            &preview.primary_action.label,
        )?,
    ];
    Ok(SvgDocumentNode::Group(SvgGroupNode::new(children)))
}

fn preview_copy_block(
    preview: &SvgHeroIllustrationPreset,
    x: f32,
    y: f32,
    subtitle_width: f32,
) -> SvgDocumentNode {
    let mut children = Vec::new();
    if let Some(eyebrow) = &preview.eyebrow {
        children.push(SvgDocumentNode::Text(
            SvgTextNode::new(x, y, eyebrow.clone()).with_style(
                SvgTextMetrics::caption(&preview.theme)
                    .to_style()
                    .with_attr("font-size", "10")
                    .with_attr("font-weight", "800")
                    .with_attr("letter-spacing", "0.45")
                    .with_attr("fill", preview.theme.tokens.accent.clone()),
            ),
        ));
    }
    children.push(SvgDocumentNode::Text(
        SvgTextNode::new(x, y + 24.0, preview.title.clone()).with_style(
            SvgTextMetrics::heading(&preview.theme)
                .to_style()
                .with_attr("font-size", "24")
                .with_attr("line-height", "28"),
        ),
    ));
    children.push(text_block(
        x,
        y + 52.0,
        subtitle_width,
        &preview.subtitle,
        &SvgTextMetrics::caption(&preview.theme).clone(),
        Some("hero-gallery-copy"),
    ));
    SvgDocumentNode::Group(SvgGroupNode::new(children))
}

fn preview_centered_copy_block(
    preview: &SvgHeroIllustrationPreset,
    center_x: f32,
    y: f32,
    subtitle_width: f32,
) -> SvgDocumentNode {
    let left = center_x - subtitle_width * 0.5;
    let mut group = SvgGroupNode::new(vec![preview_copy_block(preview, left, y, subtitle_width)]);
    group = group.with_style(SvgNodeStyle::new().with_attr("text-align", "center"));
    SvgDocumentNode::Group(group)
}

fn preview_cta_chip(
    x: f32,
    y: f32,
    width: f32,
    preview: &SvgHeroIllustrationPreset,
    label: &str,
) -> Result<SvgDocumentNode, SvgError> {
    let rect = SvgRect::new(x, y, width, 32.0);
    let surface = SvgDocumentNode::Path(
        SvgPathArtifact::new(None, rounded_rect_path(rect, 16.0)?, true)
            .with_attr("fill", preview.theme.tokens.accent.clone())
            .with_attr("fill-opacity", "0.88")
            .with_attr("stroke", preview.theme.tokens.border.clone())
            .with_attr("stroke-width", format_num(preview.theme.border_width, 2)),
    );
    let text = SvgDocumentNode::Text(
        SvgTextNode::new(x + width * 0.5, y + 20.0, label).with_style(
            SvgTextMetrics::caption(&preview.theme)
                .to_style()
                .with_attr("font-size", "11")
                .with_attr("font-weight", "800")
                .with_attr("fill", preview.theme.tokens.background.clone())
                .with_attr("text-anchor", "middle"),
        ),
    );
    Ok(SvgDocumentNode::Group(SvgGroupNode::new(vec![
        surface, text,
    ])))
}

fn preview_link_label(
    x: f32,
    y: f32,
    preview: &SvgHeroIllustrationPreset,
    label: &str,
) -> SvgDocumentNode {
    SvgDocumentNode::Text(
        SvgTextNode::new(x, y, label).with_style(
            SvgTextMetrics::caption(&preview.theme)
                .to_style()
                .with_attr("font-size", "11")
                .with_attr("font-weight", "700")
                .with_attr("fill", preview.theme.tokens.text_muted.clone()),
        ),
    )
}

fn secondary_label_width(label: &str) -> f32 {
    label.len() as f32 * 8.2
}

fn preview_stat_chip(
    x: f32,
    y: f32,
    fill: String,
    value: &str,
) -> Result<SvgDocumentNode, SvgError> {
    let rect = SvgRect::new(x, y, 56.0, 24.0);
    let surface = SvgDocumentNode::Path(
        SvgPathArtifact::new(None, rounded_rect_path(rect, 12.0)?, true)
            .with_attr("fill", fill)
            .with_attr("fill-opacity", "0.2"),
    );
    let text = SvgDocumentNode::Text(
        SvgTextNode::new(x + 28.0, y + 16.0, value).with_style(
            SvgNodeStyle::new()
                .with_attr("font-size", "11")
                .with_attr("font-weight", "800")
                .with_attr("text-anchor", "middle")
                .with_attr("fill", "#ffffff"),
        ),
    );
    Ok(SvgDocumentNode::Group(SvgGroupNode::new(vec![
        surface, text,
    ])))
}
