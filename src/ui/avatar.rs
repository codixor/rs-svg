use super::core::*;
use super::helpers::*;
use crate::SvgTheme;
use crate::{
    SvgDocument, SvgDocumentNode, SvgError, SvgPathArtifact, SvgPathCommand, SvgPathWriteCfg,
    SvgPoint, SvgTextAnchor, SvgTextNode, format_num, serialize_path_commands,
};

#[derive(Clone, Debug, PartialEq)]
pub struct SvgAvatarPreset {
    pub initials: String,
    pub theme: SvgTheme,
    pub size: f32,
    pub ring_progress: Option<f32>,
}

impl Default for SvgAvatarPreset {
    fn default() -> Self {
        Self {
            initials: "MG".to_string(),
            theme: SvgTheme::liquid(),
            size: 96.0,
            ring_progress: Some(0.72),
        }
    }
}

impl SvgAvatarPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let center = SvgPoint::new(self.size * 0.5, self.size * 0.5);
        let outer = SvgDocumentNode::Path(
            SvgPathArtifact::new(None, circle_path(center, self.size * 0.42)?, true)
                .with_attr("fill", self.theme.tokens.surface.clone())
                .with_attr("stroke", self.theme.tokens.accent.clone())
                .with_attr("stroke-width", "2"),
        );
        let text = SvgDocumentNode::Text(
            SvgTextNode::new(center.x, center.y + 10.0, self.initials.clone())
                .with_anchor(SvgTextAnchor::Middle)
                .with_style(
                    SvgTextMetrics::heading(&self.theme)
                        .to_style()
                        .with_attr("font-size", format_num(self.size * 0.28, 2)),
                ),
        );
        let mut scene = SvgComponentScene::new(self.size, self.size)?
            .with_node(outer)
            .with_node(text);
        if let Some(progress) = self.ring_progress {
            let arc = progress_ring_node(center, self.size * 0.48, progress, &self.theme)?;
            scene = scene.with_node(arc);
        }
        Ok(scene.to_document())
    }
}

fn progress_ring_node(
    center: SvgPoint,
    radius: f32,
    progress: f32,
    theme: &SvgTheme,
) -> Result<SvgDocumentNode, SvgError> {
    let steps = 40usize;
    let end = (progress.clamp(0.0, 1.0) * steps as f32).round() as usize;
    let mut points = Vec::new();
    for i in 0..=end.max(1) {
        let t = i as f32 / steps.max(1) as f32;
        let theta = std::f32::consts::TAU * t - std::f32::consts::FRAC_PI_2;
        points.push(SvgPoint::new(
            center.x + radius * theta.cos(),
            center.y + radius * theta.sin(),
        ));
    }
    let data = serialize_path_commands(
        &points
            .iter()
            .enumerate()
            .map(|(i, p)| {
                if i == 0 {
                    SvgPathCommand::MoveTo(*p)
                } else {
                    SvgPathCommand::LineTo(*p)
                }
            })
            .collect::<Vec<_>>(),
        SvgPathWriteCfg::default(),
    )?;
    Ok(SvgDocumentNode::Path(
        SvgPathArtifact::new(None, data, false)
            .with_attr("fill", "none")
            .with_attr("stroke", theme.tokens.accent.clone())
            .with_attr("stroke-width", "4")
            .with_attr("stroke-linecap", "round"),
    ))
}
