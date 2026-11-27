use super::core::*;
use super::helpers::*;
use crate::SvgTheme;
use crate::{
    SvgAnimation, SvgAnimationRepeat, SvgDocumentNode, SvgError, SvgGroupNode, SvgNodeStyle,
    SvgPathArtifact, SvgPathCommand, SvgPathWriteCfg, SvgPoint, format_num,
    serialize_path_commands,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SvgDecorativeBackgroundKind {
    Orbs,
    Aurora,
    Waves,
    Mesh,
    GridGlow,
    Rings,
    Topography,
    Constellation,
    Beams,
    Facets,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgDecorativeBackgroundPreset {
    pub theme: SvgTheme,
    pub width: f32,
    pub height: f32,
    pub animated: bool,
    pub kind: SvgDecorativeBackgroundKind,
}

impl Default for SvgDecorativeBackgroundPreset {
    fn default() -> Self {
        Self {
            theme: SvgTheme::glass(),
            width: 960.0,
            height: 420.0,
            animated: true,
            kind: SvgDecorativeBackgroundKind::Orbs,
        }
    }
}

impl SvgDecorativeBackgroundPreset {
    #[must_use]
    pub fn with_kind(mut self, kind: SvgDecorativeBackgroundKind) -> Self {
        self.kind = kind;
        self
    }

    pub fn to_node(&self) -> Result<SvgDocumentNode, SvgError> {
        let bg = SvgPathArtifact::new(
            None,
            rounded_rect_path(SvgRect::new(0.0, 0.0, self.width, self.height), 0.0)?,
            true,
        )
        .with_attr("fill", self.theme.tokens.background.clone());

        let mut children = vec![SvgDocumentNode::Path(bg)];
        children.extend(match self.kind {
            SvgDecorativeBackgroundKind::Orbs => self.orb_layers()?,
            SvgDecorativeBackgroundKind::Aurora => self.aurora_layers()?,
            SvgDecorativeBackgroundKind::Waves => self.wave_layers()?,
            SvgDecorativeBackgroundKind::Mesh => self.mesh_layers()?,
            SvgDecorativeBackgroundKind::GridGlow => self.grid_glow_layers()?,
            SvgDecorativeBackgroundKind::Rings => self.ring_layers()?,
            SvgDecorativeBackgroundKind::Topography => self.topography_layers()?,
            SvgDecorativeBackgroundKind::Constellation => self.constellation_layers()?,
            SvgDecorativeBackgroundKind::Beams => self.beam_layers()?,
            SvgDecorativeBackgroundKind::Facets => self.facet_layers()?,
        });

        let mut group = SvgGroupNode::new(children).with_style(SvgNodeStyle::new().with_attr(
            "data-decorative-kind",
            format!("{:?}", self.kind).to_lowercase(),
        ));
        if self.animated {
            group = group.with_style(animated_style(self.kind));
        }
        Ok(SvgDocumentNode::Group(group))
    }

    fn orb_layers(&self) -> Result<Vec<SvgDocumentNode>, SvgError> {
        Ok(vec![
            orb_node(
                SvgPoint::new(self.width * 0.82, self.height * 0.24),
                94.0,
                &self.theme.tokens.accent,
                0.12,
            )?,
            orb_node(
                SvgPoint::new(self.width * 0.68, self.height * 0.72),
                126.0,
                &self.theme.tokens.accent_alt,
                0.10,
            )?,
        ])
    }

    fn aurora_layers(&self) -> Result<Vec<SvgDocumentNode>, SvgError> {
        Ok(vec![
            wave_band_node(
                self.width,
                self.height,
                self.height * 0.18,
                self.height * 0.20,
                &self.theme.tokens.accent,
                0.14,
            )?,
            wave_band_node(
                self.width,
                self.height,
                self.height * 0.34,
                self.height * 0.18,
                &self.theme.tokens.accent_alt,
                0.12,
            )?,
            wave_band_node(
                self.width,
                self.height,
                self.height * 0.50,
                self.height * 0.16,
                &self.theme.tokens.success,
                0.10,
            )?,
        ])
    }

    fn wave_layers(&self) -> Result<Vec<SvgDocumentNode>, SvgError> {
        Ok(vec![
            bottom_wave_node(
                self.width,
                self.height,
                self.height * 0.68,
                self.height * 0.12,
                &self.theme.tokens.accent_alt,
                0.14,
            )?,
            bottom_wave_node(
                self.width,
                self.height,
                self.height * 0.76,
                self.height * 0.10,
                &self.theme.tokens.accent,
                0.12,
            )?,
            bottom_wave_node(
                self.width,
                self.height,
                self.height * 0.84,
                self.height * 0.08,
                &self.theme.tokens.surface_alt,
                0.22,
            )?,
        ])
    }

    fn mesh_layers(&self) -> Result<Vec<SvgDocumentNode>, SvgError> {
        Ok(vec![
            grid_lines(
                self.width,
                self.height,
                7,
                5,
                &self.theme.tokens.border_soft,
                0.38,
            )?,
            orb_node(
                SvgPoint::new(self.width * 0.28, self.height * 0.32),
                54.0,
                &self.theme.tokens.accent,
                0.10,
            )?,
            orb_node(
                SvgPoint::new(self.width * 0.72, self.height * 0.62),
                72.0,
                &self.theme.tokens.accent_alt,
                0.09,
            )?,
        ])
    }

    fn grid_glow_layers(&self) -> Result<Vec<SvgDocumentNode>, SvgError> {
        Ok(vec![
            grid_lines(
                self.width,
                self.height,
                12,
                6,
                &self.theme.tokens.border_soft,
                0.48,
            )?,
            orb_node(
                SvgPoint::new(self.width * 0.24, self.height * 0.24),
                38.0,
                &self.theme.tokens.accent,
                0.16,
            )?,
            orb_node(
                SvgPoint::new(self.width * 0.78, self.height * 0.34),
                28.0,
                &self.theme.tokens.warning,
                0.12,
            )?,
            orb_node(
                SvgPoint::new(self.width * 0.62, self.height * 0.76),
                46.0,
                &self.theme.tokens.accent_alt,
                0.11,
            )?,
        ])
    }

    fn ring_layers(&self) -> Result<Vec<SvgDocumentNode>, SvgError> {
        let center = SvgPoint::new(self.width * 0.72, self.height * 0.44);
        Ok(vec![
            ring_node(
                center,
                self.height.min(self.width) * 0.16,
                &self.theme.tokens.border_soft,
                0.55,
                1.8,
            )?,
            ring_node(
                center,
                self.height.min(self.width) * 0.24,
                &self.theme.tokens.accent,
                0.24,
                3.0,
            )?,
            ring_node(
                center,
                self.height.min(self.width) * 0.31,
                &self.theme.tokens.accent_alt,
                0.18,
                3.0,
            )?,
            arc_node(
                center,
                self.height.min(self.width) * 0.27,
                -1.2,
                0.4,
                &self.theme.tokens.success,
                4.0,
            )?,
        ])
    }

    fn topography_layers(&self) -> Result<Vec<SvgDocumentNode>, SvgError> {
        let mut nodes = Vec::new();
        for (index, offset) in [0.18_f32, 0.30, 0.42, 0.56, 0.70].into_iter().enumerate() {
            let amplitude = self.height * (0.04 + index as f32 * 0.01);
            nodes.push(contour_line_node(
                self.width,
                self.height,
                self.height * offset,
                amplitude,
                if index % 2 == 0 {
                    &self.theme.tokens.border_soft
                } else {
                    &self.theme.tokens.accent
                },
                if index % 2 == 0 { 0.42 } else { 0.22 },
            )?);
        }
        Ok(nodes)
    }

    fn constellation_layers(&self) -> Result<Vec<SvgDocumentNode>, SvgError> {
        let points = [
            SvgPoint::new(self.width * 0.18, self.height * 0.28),
            SvgPoint::new(self.width * 0.34, self.height * 0.18),
            SvgPoint::new(self.width * 0.52, self.height * 0.34),
            SvgPoint::new(self.width * 0.70, self.height * 0.24),
            SvgPoint::new(self.width * 0.78, self.height * 0.54),
            SvgPoint::new(self.width * 0.56, self.height * 0.70),
            SvgPoint::new(self.width * 0.30, self.height * 0.62),
        ];
        Ok(vec![
            constellation_links(
                &points,
                &[0, 1, 2, 3, 4, 5, 6],
                &self.theme.tokens.border_soft,
                0.52,
            )?,
            constellation_links(&points, &[1, 3, 5], &self.theme.tokens.accent, 0.28)?,
            constellation_points(
                &points,
                &self.theme.tokens.accent,
                &self.theme.tokens.surface,
            )?,
        ])
    }

    fn beam_layers(&self) -> Result<Vec<SvgDocumentNode>, SvgError> {
        Ok(vec![
            beam_node(
                self.width,
                self.height,
                self.width * 0.10,
                self.width * 0.28,
                &self.theme.tokens.accent,
                0.10,
            )?,
            beam_node(
                self.width,
                self.height,
                self.width * 0.36,
                self.width * 0.18,
                &self.theme.tokens.accent_alt,
                0.12,
            )?,
            beam_node(
                self.width,
                self.height,
                self.width * 0.68,
                self.width * 0.22,
                &self.theme.tokens.success,
                0.08,
            )?,
        ])
    }

    fn facet_layers(&self) -> Result<Vec<SvgDocumentNode>, SvgError> {
        let facets = [
            (
                vec![
                    SvgPoint::new(self.width * 0.08, self.height * 0.16),
                    SvgPoint::new(self.width * 0.34, self.height * 0.08),
                    SvgPoint::new(self.width * 0.26, self.height * 0.34),
                ],
                &self.theme.tokens.accent,
                0.10,
            ),
            (
                vec![
                    SvgPoint::new(self.width * 0.42, self.height * 0.10),
                    SvgPoint::new(self.width * 0.70, self.height * 0.20),
                    SvgPoint::new(self.width * 0.54, self.height * 0.42),
                ],
                &self.theme.tokens.accent_alt,
                0.09,
            ),
            (
                vec![
                    SvgPoint::new(self.width * 0.62, self.height * 0.56),
                    SvgPoint::new(self.width * 0.90, self.height * 0.46),
                    SvgPoint::new(self.width * 0.84, self.height * 0.82),
                ],
                &self.theme.tokens.success,
                0.08,
            ),
            (
                vec![
                    SvgPoint::new(self.width * 0.18, self.height * 0.58),
                    SvgPoint::new(self.width * 0.38, self.height * 0.78),
                    SvgPoint::new(self.width * 0.10, self.height * 0.88),
                ],
                &self.theme.tokens.warning,
                0.07,
            ),
        ];

        facets
            .into_iter()
            .map(|(points, fill, opacity)| polygon_fill_node(points, fill, opacity))
            .collect()
    }
}

fn animated_style(kind: SvgDecorativeBackgroundKind) -> SvgNodeStyle {
    match kind {
        SvgDecorativeBackgroundKind::Orbs
        | SvgDecorativeBackgroundKind::Aurora
        | SvgDecorativeBackgroundKind::Waves => SvgNodeStyle::new().with_animation(
            SvgAnimation::transform("translate", "12s")
                .with_values(["0 0", "-8 -6", "0 0"])
                .with_repeat(SvgAnimationRepeat::Indefinite),
        ),
        SvgDecorativeBackgroundKind::Mesh
        | SvgDecorativeBackgroundKind::GridGlow
        | SvgDecorativeBackgroundKind::Rings => SvgNodeStyle::new().with_animation(
            SvgAnimation::transform("rotate", "18s")
                .with_values(["0 480 210", "2 480 210", "0 480 210"])
                .with_repeat(SvgAnimationRepeat::Indefinite),
        ),
        SvgDecorativeBackgroundKind::Topography
        | SvgDecorativeBackgroundKind::Constellation
        | SvgDecorativeBackgroundKind::Beams
        | SvgDecorativeBackgroundKind::Facets => SvgNodeStyle::new().with_animation(
            SvgAnimation::transform("translate", "16s")
                .with_values(["0 0", "6 -4", "0 0"])
                .with_repeat(SvgAnimationRepeat::Indefinite),
        ),
    }
}

fn orb_node(
    center: SvgPoint,
    radius: f32,
    fill: &str,
    opacity: f32,
) -> Result<SvgDocumentNode, SvgError> {
    Ok(SvgDocumentNode::Path(
        SvgPathArtifact::new(None, circle_path(center, radius)?, true)
            .with_attr("fill", fill.to_string())
            .with_attr("opacity", format_num(opacity, 2)),
    ))
}

fn wave_band_node(
    width: f32,
    height: f32,
    baseline: f32,
    amplitude: f32,
    fill: &str,
    opacity: f32,
) -> Result<SvgDocumentNode, SvgError> {
    let data = band_path(
        width,
        height,
        baseline,
        amplitude,
        baseline - amplitude * 0.34,
    )?;
    Ok(SvgDocumentNode::Path(
        SvgPathArtifact::new(None, data, true)
            .with_attr("fill", fill.to_string())
            .with_attr("opacity", format_num(opacity, 2)),
    ))
}

fn bottom_wave_node(
    width: f32,
    height: f32,
    baseline: f32,
    amplitude: f32,
    fill: &str,
    opacity: f32,
) -> Result<SvgDocumentNode, SvgError> {
    let data = band_path(width, height, baseline, amplitude, height)?;
    Ok(SvgDocumentNode::Path(
        SvgPathArtifact::new(None, data, true)
            .with_attr("fill", fill.to_string())
            .with_attr("opacity", format_num(opacity, 2)),
    ))
}

fn band_path(
    width: f32,
    height: f32,
    baseline: f32,
    amplitude: f32,
    bottom_y: f32,
) -> Result<crate::SvgPathData, SvgError> {
    let y = baseline.min(height);
    let commands = vec![
        SvgPathCommand::MoveTo(SvgPoint::new(0.0, y)),
        SvgPathCommand::CubicTo {
            c1: SvgPoint::new(width * 0.18, y - amplitude),
            c2: SvgPoint::new(width * 0.34, y + amplitude * 0.85),
            point: SvgPoint::new(width * 0.50, y - amplitude * 0.12),
        },
        SvgPathCommand::CubicTo {
            c1: SvgPoint::new(width * 0.68, y - amplitude * 1.1),
            c2: SvgPoint::new(width * 0.84, y + amplitude),
            point: SvgPoint::new(width, y - amplitude * 0.18),
        },
        SvgPathCommand::LineTo(SvgPoint::new(width, bottom_y)),
        SvgPathCommand::LineTo(SvgPoint::new(0.0, height)),
        SvgPathCommand::ClosePath,
    ];
    serialize_path_commands(&commands, SvgPathWriteCfg::default())
}

fn grid_lines(
    width: f32,
    height: f32,
    columns: usize,
    rows: usize,
    stroke: &str,
    opacity: f32,
) -> Result<SvgDocumentNode, SvgError> {
    let mut group = SvgGroupNode::new(Vec::new());
    for col in 0..=columns {
        let x = width * col as f32 / columns.max(1) as f32;
        let data = serialize_path_commands(
            &[
                SvgPathCommand::MoveTo(SvgPoint::new(x, 0.0)),
                SvgPathCommand::LineTo(SvgPoint::new(x, height)),
            ],
            SvgPathWriteCfg::default(),
        )?;
        group.children.push(SvgDocumentNode::Path(
            SvgPathArtifact::new(None, data, false)
                .with_attr("fill", "none")
                .with_attr("stroke", stroke.to_string())
                .with_attr("stroke-width", "1")
                .with_attr("opacity", format_num(opacity, 2)),
        ));
    }
    for row in 0..=rows {
        let y = height * row as f32 / rows.max(1) as f32;
        let data = serialize_path_commands(
            &[
                SvgPathCommand::MoveTo(SvgPoint::new(0.0, y)),
                SvgPathCommand::LineTo(SvgPoint::new(width, y)),
            ],
            SvgPathWriteCfg::default(),
        )?;
        group.children.push(SvgDocumentNode::Path(
            SvgPathArtifact::new(None, data, false)
                .with_attr("fill", "none")
                .with_attr("stroke", stroke.to_string())
                .with_attr("stroke-width", "1")
                .with_attr("opacity", format_num(opacity, 2)),
        ));
    }
    Ok(SvgDocumentNode::Group(group))
}

fn ring_node(
    center: SvgPoint,
    radius: f32,
    stroke: &str,
    opacity: f32,
    width: f32,
) -> Result<SvgDocumentNode, SvgError> {
    Ok(SvgDocumentNode::Path(
        SvgPathArtifact::new(None, circle_path(center, radius)?, true)
            .with_attr("fill", "none")
            .with_attr("stroke", stroke.to_string())
            .with_attr("stroke-width", format_num(width, 2))
            .with_attr("opacity", format_num(opacity, 2)),
    ))
}

fn arc_node(
    center: SvgPoint,
    radius: f32,
    start: f32,
    end: f32,
    stroke: &str,
    width: f32,
) -> Result<SvgDocumentNode, SvgError> {
    let points = (0..=18)
        .map(|index| {
            let t = start + (end - start) * index as f32 / 18.0;
            SvgPoint::new(center.x + radius * t.cos(), center.y + radius * t.sin())
        })
        .collect::<Vec<_>>();
    let data = serialize_path_commands(
        &points
            .iter()
            .enumerate()
            .map(|(index, point)| {
                if index == 0 {
                    SvgPathCommand::MoveTo(*point)
                } else {
                    SvgPathCommand::LineTo(*point)
                }
            })
            .collect::<Vec<_>>(),
        SvgPathWriteCfg::default(),
    )?;
    Ok(SvgDocumentNode::Path(
        SvgPathArtifact::new(None, data, false)
            .with_attr("fill", "none")
            .with_attr("stroke", stroke.to_string())
            .with_attr("stroke-width", format_num(width, 2))
            .with_attr("stroke-linecap", "round"),
    ))
}

fn contour_line_node(
    width: f32,
    height: f32,
    baseline: f32,
    amplitude: f32,
    stroke: &str,
    opacity: f32,
) -> Result<SvgDocumentNode, SvgError> {
    let y = baseline.min(height);
    let data = serialize_path_commands(
        &[
            SvgPathCommand::MoveTo(SvgPoint::new(0.0, y)),
            SvgPathCommand::CubicTo {
                c1: SvgPoint::new(width * 0.16, y - amplitude),
                c2: SvgPoint::new(width * 0.34, y + amplitude * 0.7),
                point: SvgPoint::new(width * 0.50, y - amplitude * 0.24),
            },
            SvgPathCommand::CubicTo {
                c1: SvgPoint::new(width * 0.68, y - amplitude * 0.9),
                c2: SvgPoint::new(width * 0.84, y + amplitude * 0.68),
                point: SvgPoint::new(width, y - amplitude * 0.12),
            },
        ],
        SvgPathWriteCfg::default(),
    )?;
    Ok(SvgDocumentNode::Path(
        SvgPathArtifact::new(None, data, false)
            .with_attr("fill", "none")
            .with_attr("stroke", stroke.to_string())
            .with_attr("stroke-width", "1.6")
            .with_attr("opacity", format_num(opacity, 2))
            .with_attr("stroke-linecap", "round"),
    ))
}

fn constellation_links(
    points: &[SvgPoint],
    indices: &[usize],
    stroke: &str,
    opacity: f32,
) -> Result<SvgDocumentNode, SvgError> {
    let data = serialize_path_commands(
        &indices
            .iter()
            .enumerate()
            .map(|(index, point_index)| {
                let point = points[*point_index];
                if index == 0 {
                    SvgPathCommand::MoveTo(point)
                } else {
                    SvgPathCommand::LineTo(point)
                }
            })
            .collect::<Vec<_>>(),
        SvgPathWriteCfg::default(),
    )?;
    Ok(SvgDocumentNode::Path(
        SvgPathArtifact::new(None, data, false)
            .with_attr("fill", "none")
            .with_attr("stroke", stroke.to_string())
            .with_attr("stroke-width", "1.5")
            .with_attr("opacity", format_num(opacity, 2))
            .with_attr("stroke-linecap", "round")
            .with_attr("stroke-linejoin", "round"),
    ))
}

fn constellation_points(
    points: &[SvgPoint],
    stroke: &str,
    fill: &str,
) -> Result<SvgDocumentNode, SvgError> {
    let mut group = SvgGroupNode::new(Vec::new());
    for point in points {
        group.children.push(SvgDocumentNode::Path(
            SvgPathArtifact::new(None, circle_path(*point, 4.2)?, true)
                .with_attr("fill", fill.to_string())
                .with_attr("stroke", stroke.to_string())
                .with_attr("stroke-width", "1.8"),
        ));
    }
    Ok(SvgDocumentNode::Group(group))
}

fn beam_node(
    width: f32,
    height: f32,
    start_x: f32,
    beam_width: f32,
    fill: &str,
    opacity: f32,
) -> Result<SvgDocumentNode, SvgError> {
    let x0 = start_x;
    let x1 = (start_x + beam_width).min(width);
    let data = serialize_path_commands(
        &[
            SvgPathCommand::MoveTo(SvgPoint::new(x0, 0.0)),
            SvgPathCommand::LineTo(SvgPoint::new(x1, 0.0)),
            SvgPathCommand::LineTo(SvgPoint::new(x1 - beam_width * 0.28, height)),
            SvgPathCommand::LineTo(SvgPoint::new(x0 - beam_width * 0.28, height)),
            SvgPathCommand::ClosePath,
        ],
        SvgPathWriteCfg::default(),
    )?;
    Ok(SvgDocumentNode::Path(
        SvgPathArtifact::new(None, data, true)
            .with_attr("fill", fill.to_string())
            .with_attr("opacity", format_num(opacity, 2)),
    ))
}

fn polygon_fill_node(
    points: Vec<SvgPoint>,
    fill: &str,
    opacity: f32,
) -> Result<SvgDocumentNode, SvgError> {
    let data = serialize_path_commands(
        &points
            .iter()
            .enumerate()
            .map(|(index, point)| {
                if index == 0 {
                    SvgPathCommand::MoveTo(*point)
                } else {
                    SvgPathCommand::LineTo(*point)
                }
            })
            .chain(std::iter::once(SvgPathCommand::ClosePath))
            .collect::<Vec<_>>(),
        SvgPathWriteCfg::default(),
    )?;
    Ok(SvgDocumentNode::Path(
        SvgPathArtifact::new(None, data, true)
            .with_attr("fill", fill.to_string())
            .with_attr("opacity", format_num(opacity, 2)),
    ))
}
