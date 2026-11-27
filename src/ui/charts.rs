use super::core::*;
use super::helpers::*;
use crate::SvgTheme;
use crate::{
    SvgDocument, SvgDocumentNode, SvgError, SvgGroupNode, SvgPathArtifact, SvgPathCommand,
    SvgPathWriteCfg, SvgPoint, SvgTextAnchor, SvgTextNode, format_num, serialize_path_commands,
};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SvgBarChartLayout {
    #[default]
    Vertical,
    Horizontal,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SvgChartLegendLayout {
    #[default]
    Right,
    Bottom,
    Hidden,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgLineChartPreset {
    pub points: Vec<f32>,
    pub labels: Vec<String>,
    pub theme: SvgTheme,
    pub width: f32,
    pub height: f32,
}

impl Default for SvgLineChartPreset {
    fn default() -> Self {
        Self {
            points: vec![0.2, 0.48, 0.42, 0.68, 0.61, 0.82],
            labels: vec![
                "Jan".into(),
                "Feb".into(),
                "Mar".into(),
                "Apr".into(),
                "May".into(),
                "Jun".into(),
            ],
            theme: SvgTheme::glass(),
            width: 420.0,
            height: 220.0,
        }
    }
}

impl SvgLineChartPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        ensure_series("line", &self.points, Some(&self.labels), 2)?;

        let frame = SvgRect::new(32.0, 24.0, self.width - 56.0, self.height - 60.0);
        let points = normalized_points(frame, &self.points);
        let mut scene = chart_scene(self.width, self.height, &self.theme)?;
        scene = scene.with_node(horizontal_grid(frame, &self.theme, 4)?);
        scene = scene.with_node(line_path_node(&points, &self.theme.tokens.accent, 3.0)?);
        scene = scene.with_node(line_area_node(frame, &points, &self.theme)?);
        scene = scene.with_node(point_markers(&points, &self.theme)?);
        scene = scene.with_node(axis_labels(frame, &self.labels, &self.theme)?);
        Ok(scene.to_document())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgBarChartPreset {
    pub values: Vec<f32>,
    pub labels: Vec<String>,
    pub layout: SvgBarChartLayout,
    pub theme: SvgTheme,
    pub width: f32,
    pub height: f32,
}

impl Default for SvgBarChartPreset {
    fn default() -> Self {
        Self {
            values: vec![0.42, 0.68, 0.55, 0.81],
            labels: vec![
                "Alpha".into(),
                "Beta".into(),
                "Gamma".into(),
                "Delta".into(),
            ],
            layout: SvgBarChartLayout::Vertical,
            theme: SvgTheme::flatish(),
            width: 360.0,
            height: 220.0,
        }
    }
}

impl SvgBarChartPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        ensure_series("bar", &self.values, Some(&self.labels), 1)?;

        let mut group = SvgGroupNode::new(Vec::new());
        match self.layout {
            SvgBarChartLayout::Vertical => {
                let frame = SvgRect::new(28.0, 20.0, self.width - 56.0, self.height - 56.0);
                let slot = frame.width / self.values.len().max(1) as f32;

                group.children.push(horizontal_grid(frame, &self.theme, 4)?);

                for (index, value) in self.values.iter().copied().enumerate() {
                    let height = frame.height * value.clamp(0.0, 1.0);
                    let x = frame.x + slot * index as f32 + slot * 0.16;
                    let y = frame.y + frame.height - height;
                    let color = palette_color(&self.theme, index);
                    group.children.push(SvgDocumentNode::Path(
                        SvgPathArtifact::new(
                            None,
                            rounded_rect_path(SvgRect::new(x, y, slot * 0.68, height), 10.0)?,
                            true,
                        )
                        .with_attr("fill", color)
                        .with_attr("stroke", self.theme.tokens.border_soft.clone())
                        .with_attr("stroke-width", "1"),
                    ));
                }

                group
                    .children
                    .push(axis_labels(frame, &self.labels, &self.theme)?);
            }
            SvgBarChartLayout::Horizontal => {
                let frame = SvgRect::new(96.0, 20.0, self.width - 124.0, self.height - 44.0);
                let slot = frame.height / self.values.len().max(1) as f32;
                let label_style = SvgTextMetrics::caption(&self.theme).to_style();
                let value_style = SvgTextMetrics::caption(&self.theme)
                    .to_style()
                    .with_attr("font-weight", "600");

                group.children.push(vertical_grid(frame, &self.theme, 4)?);

                for (index, value) in self.values.iter().copied().enumerate() {
                    let y = frame.y + slot * index as f32 + slot * 0.16;
                    let bar_height = slot * 0.68;
                    let width = frame.width * value.clamp(0.0, 1.0);
                    let color = palette_color(&self.theme, index);

                    group.children.push(SvgDocumentNode::Text(
                        SvgTextNode::new(
                            frame.x - 12.0,
                            y + bar_height * 0.58,
                            self.labels[index].clone(),
                        )
                        .with_anchor(SvgTextAnchor::End)
                        .with_style(label_style.clone()),
                    ));

                    group.children.push(SvgDocumentNode::Path(
                        SvgPathArtifact::new(
                            None,
                            rounded_rect_path(
                                SvgRect::new(frame.x, y, frame.width, bar_height),
                                10.0,
                            )?,
                            true,
                        )
                        .with_attr("fill", self.theme.tokens.surface_alt.clone())
                        .with_attr("stroke", self.theme.tokens.border_soft.clone())
                        .with_attr("stroke-width", "1"),
                    ));

                    group.children.push(SvgDocumentNode::Path(
                        SvgPathArtifact::new(
                            None,
                            rounded_rect_path(
                                SvgRect::new(frame.x, y, width.max(8.0), bar_height),
                                10.0,
                            )?,
                            true,
                        )
                        .with_attr("fill", color),
                    ));

                    group.children.push(SvgDocumentNode::Text(
                        SvgTextNode::new(
                            (frame.x + width + 8.0).min(frame.x + frame.width),
                            y + bar_height * 0.58,
                            format!("{}%", format_num(value.clamp(0.0, 1.0) * 100.0, 0)),
                        )
                        .with_style(value_style.clone()),
                    ));
                }
            }
        }

        Ok(chart_scene(self.width, self.height, &self.theme)?
            .with_node(SvgDocumentNode::Group(group))
            .to_document())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgScatterPoint {
    pub x: f32,
    pub y: f32,
    pub label: Option<String>,
    pub color: Option<String>,
    pub radius: f32,
}

impl SvgScatterPoint {
    #[must_use]
    pub const fn new(x: f32, y: f32) -> Self {
        Self {
            x,
            y,
            label: None,
            color: None,
            radius: 5.0,
        }
    }

    #[must_use]
    pub fn with_label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    #[must_use]
    pub fn with_color(mut self, color: impl Into<String>) -> Self {
        self.color = Some(color.into());
        self
    }

    #[must_use]
    pub const fn with_radius(mut self, radius: f32) -> Self {
        self.radius = radius;
        self
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgScatterChartPreset {
    pub points: Vec<SvgScatterPoint>,
    pub x_label: Option<String>,
    pub y_label: Option<String>,
    pub theme: SvgTheme,
    pub width: f32,
    pub height: f32,
}

impl Default for SvgScatterChartPreset {
    fn default() -> Self {
        Self {
            points: vec![
                SvgScatterPoint::new(0.18, 0.32).with_label("Seed"),
                SvgScatterPoint::new(0.34, 0.58).with_label("Grow"),
                SvgScatterPoint::new(0.57, 0.41).with_label("Learn"),
                SvgScatterPoint::new(0.81, 0.78).with_label("Scale"),
            ],
            x_label: Some("Reach".into()),
            y_label: Some("Value".into()),
            theme: SvgTheme::glass(),
            width: 420.0,
            height: 260.0,
        }
    }
}

impl SvgScatterChartPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        ensure_scatter_points("scatter", &self.points)?;

        let frame = SvgRect::new(48.0, 24.0, self.width - 84.0, self.height - 72.0);
        let (x_min, x_max) = scatter_axis_bounds(self.points.iter().map(|point| point.x));
        let (y_min, y_max) = scatter_axis_bounds(self.points.iter().map(|point| point.y));
        let mut group = SvgGroupNode::new(Vec::new());
        let label_style = SvgTextMetrics::caption(&self.theme).to_style();

        group.children.push(horizontal_grid(frame, &self.theme, 4)?);
        group.children.push(vertical_grid(frame, &self.theme, 4)?);

        for (index, point) in self.points.iter().enumerate() {
            let marker = SvgPoint::new(
                normalize_scalar(point.x, x_min, x_max, frame.x, frame.x + frame.width),
                normalize_scalar(point.y, y_min, y_max, frame.y + frame.height, frame.y),
            );
            let color = point
                .color
                .clone()
                .unwrap_or_else(|| palette_color(&self.theme, index));

            group.children.push(SvgDocumentNode::Path(
                SvgPathArtifact::new(None, circle_path(marker, point.radius + 3.0)?, true)
                    .with_attr("fill", self.theme.tokens.surface.clone())
                    .with_attr("fill-opacity", "0.72")
                    .with_attr("stroke", "none"),
            ));
            group.children.push(SvgDocumentNode::Path(
                SvgPathArtifact::new(None, circle_path(marker, point.radius)?, true)
                    .with_attr("fill", color)
                    .with_attr("stroke", self.theme.tokens.surface.clone())
                    .with_attr("stroke-width", "1.5"),
            ));

            if let Some(label) = &point.label {
                group.children.push(SvgDocumentNode::Text(
                    SvgTextNode::new(marker.x + 8.0, marker.y - 8.0, label.clone())
                        .with_style(label_style.clone()),
                ));
            }
        }

        if let Some(x_label) = &self.x_label {
            group.children.push(SvgDocumentNode::Text(
                SvgTextNode::new(
                    frame.x + frame.width * 0.5,
                    self.height - 14.0,
                    x_label.clone(),
                )
                .with_anchor(SvgTextAnchor::Middle)
                .with_style(label_style.clone()),
            ));
        }

        if let Some(y_label) = &self.y_label {
            group.children.push(SvgDocumentNode::Text(
                SvgTextNode::new(18.0, frame.y - 8.0, y_label.clone()).with_style(label_style),
            ));
        }

        Ok(chart_scene(self.width, self.height, &self.theme)?
            .with_node(SvgDocumentNode::Group(group))
            .to_document())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgHeatmapChartPreset {
    pub row_labels: Vec<String>,
    pub column_labels: Vec<String>,
    pub values: Vec<Vec<f32>>,
    pub show_values: bool,
    pub theme: SvgTheme,
    pub width: f32,
    pub height: f32,
}

impl Default for SvgHeatmapChartPreset {
    fn default() -> Self {
        Self {
            row_labels: vec!["API".into(), "Jobs".into(), "Cache".into(), "UI".into()],
            column_labels: vec!["Mon".into(), "Tue".into(), "Wed".into(), "Thu".into()],
            values: vec![
                vec![0.28, 0.51, 0.73, 0.64],
                vec![0.14, 0.34, 0.46, 0.81],
                vec![0.72, 0.65, 0.39, 0.22],
                vec![0.45, 0.57, 0.66, 0.91],
            ],
            show_values: true,
            theme: SvgTheme::flatish(),
            width: 420.0,
            height: 280.0,
        }
    }
}

impl SvgHeatmapChartPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        ensure_heatmap(
            "heatmap",
            &self.row_labels,
            &self.column_labels,
            &self.values,
        )?;

        let frame = SvgRect::new(88.0, 36.0, self.width - 116.0, self.height - 68.0);
        let gap = 6.0;
        let cell_width = (frame.width - gap * (self.column_labels.len().saturating_sub(1) as f32))
            / self.column_labels.len() as f32;
        let cell_height = (frame.height - gap * (self.row_labels.len().saturating_sub(1) as f32))
            / self.row_labels.len() as f32;
        let mut group = SvgGroupNode::new(Vec::new());
        let label_style = SvgTextMetrics::caption(&self.theme).to_style();
        let value_style = SvgTextMetrics::caption(&self.theme)
            .to_style()
            .with_attr("font-size", "12")
            .with_attr("font-weight", "600");

        for (index, label) in self.column_labels.iter().enumerate() {
            let x = frame.x + index as f32 * (cell_width + gap) + cell_width * 0.5;
            group.children.push(SvgDocumentNode::Text(
                SvgTextNode::new(x, frame.y - 10.0, label.clone())
                    .with_anchor(SvgTextAnchor::Middle)
                    .with_style(label_style.clone()),
            ));
        }

        for (row_index, label) in self.row_labels.iter().enumerate() {
            let y = frame.y + row_index as f32 * (cell_height + gap) + cell_height * 0.58;
            group.children.push(SvgDocumentNode::Text(
                SvgTextNode::new(frame.x - 12.0, y, label.clone())
                    .with_anchor(SvgTextAnchor::End)
                    .with_style(label_style.clone()),
            ));
        }

        for (row_index, row) in self.values.iter().enumerate() {
            for (column_index, value) in row.iter().copied().enumerate() {
                let x = frame.x + column_index as f32 * (cell_width + gap);
                let y = frame.y + row_index as f32 * (cell_height + gap);
                let (fill, fill_opacity) = heatmap_fill(&self.theme, value);
                let text_color = heatmap_text_color(&self.theme, value);
                let mut path = SvgPathArtifact::new(
                    None,
                    rounded_rect_path(
                        SvgRect::new(x, y, cell_width, cell_height),
                        10.0_f32.min(cell_width.min(cell_height) * 0.18),
                    )?,
                    true,
                )
                .with_attr("fill", fill)
                .with_attr("stroke", self.theme.tokens.border_soft.clone())
                .with_attr("stroke-width", "1");
                if let Some(fill_opacity) = fill_opacity {
                    path = path.with_attr("fill-opacity", format_num(fill_opacity, 2));
                }
                group.children.push(SvgDocumentNode::Path(path));

                if self.show_values {
                    group.children.push(SvgDocumentNode::Text(
                        SvgTextNode::new(
                            x + cell_width * 0.5,
                            y + cell_height * 0.58,
                            format_num(value.clamp(0.0, 1.0) * 100.0, 0),
                        )
                        .with_anchor(SvgTextAnchor::Middle)
                        .with_style(value_style.clone().with_attr("fill", text_color.clone())),
                    ));
                }
            }
        }

        Ok(chart_scene(self.width, self.height, &self.theme)?
            .with_node(SvgDocumentNode::Group(group))
            .to_document())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgDonutSegment {
    pub label: String,
    pub value: f32,
    pub color: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgDonutChartPreset {
    pub segments: Vec<SvgDonutSegment>,
    pub center_label: Option<String>,
    pub legend_layout: SvgChartLegendLayout,
    pub theme: SvgTheme,
    pub width: f32,
    pub height: f32,
}

impl Default for SvgDonutChartPreset {
    fn default() -> Self {
        Self {
            segments: vec![
                SvgDonutSegment {
                    label: "A".into(),
                    value: 0.42,
                    color: None,
                },
                SvgDonutSegment {
                    label: "B".into(),
                    value: 0.31,
                    color: None,
                },
                SvgDonutSegment {
                    label: "C".into(),
                    value: 0.27,
                    color: None,
                },
            ],
            center_label: Some("Mix".into()),
            legend_layout: SvgChartLegendLayout::Right,
            theme: SvgTheme::flatish(),
            width: 280.0,
            height: 280.0,
        }
    }
}

impl SvgDonutChartPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        ensure_segments("donut", &self.segments)?;

        let (center, radius, legend_frame) = match self.legend_layout {
            SvgChartLegendLayout::Right => (
                SvgPoint::new(self.width * 0.38, self.height * 0.5),
                self.width.min(self.height) * 0.24,
                Some(SvgRect::new(
                    self.width * 0.62,
                    44.0,
                    self.width * 0.26,
                    self.height - 88.0,
                )),
            ),
            SvgChartLegendLayout::Bottom => (
                SvgPoint::new(self.width * 0.5, self.height * 0.35),
                self.width.min(self.height) * 0.2,
                Some(SvgRect::new(
                    24.0,
                    self.height - 76.0,
                    self.width - 48.0,
                    48.0,
                )),
            ),
            SvgChartLegendLayout::Hidden => (
                SvgPoint::new(self.width * 0.5, self.height * 0.5),
                self.width.min(self.height) * 0.24,
                None,
            ),
        };
        let stroke_width = radius * 0.34;
        let mut scene = chart_scene(self.width, self.height, &self.theme)?;
        let mut start = -std::f32::consts::FRAC_PI_2;

        for (index, segment) in self.segments.iter().enumerate() {
            let end = start + std::f32::consts::TAU * segment.value.clamp(0.0, 1.0);
            scene = scene.with_node(arc_stroke_node(
                center,
                radius,
                start,
                end,
                segment
                    .color
                    .clone()
                    .unwrap_or_else(|| palette_color(&self.theme, index)),
                stroke_width,
            )?);
            start = end;
        }

        scene = scene.with_node(SvgDocumentNode::Path(
            SvgPathArtifact::new(None, circle_path(center, radius * 0.48)?, true)
                .with_attr("fill", self.theme.tokens.surface.clone())
                .with_attr("stroke", self.theme.tokens.border_soft.clone()),
        ));

        if let Some(label) = &self.center_label {
            scene = scene.with_node(SvgDocumentNode::Text(
                SvgTextNode::new(center.x, center.y + 4.0, label.clone())
                    .with_anchor(SvgTextAnchor::Middle)
                    .with_style(
                        SvgTextMetrics::body(&self.theme)
                            .to_style()
                            .with_attr("font-size", "15")
                            .with_attr("font-weight", "700"),
                    ),
            ));
        }

        if let Some(frame) = legend_frame {
            scene = scene.with_node(match self.legend_layout {
                SvgChartLegendLayout::Right => donut_legend(frame, &self.segments, &self.theme)?,
                SvgChartLegendLayout::Bottom => {
                    donut_bottom_legend(frame, &self.segments, &self.theme)?
                }
                SvgChartLegendLayout::Hidden => unreachable!(),
            });
        }

        Ok(scene.to_document())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgRadarChartPreset {
    pub axes: Vec<String>,
    pub values: Vec<f32>,
    pub theme: SvgTheme,
    pub width: f32,
    pub height: f32,
}

impl Default for SvgRadarChartPreset {
    fn default() -> Self {
        Self {
            axes: vec![
                "Speed".into(),
                "Quality".into(),
                "Reach".into(),
                "Cost".into(),
                "Risk".into(),
            ],
            values: vec![0.82, 0.64, 0.73, 0.48, 0.57],
            theme: SvgTheme::glass(),
            width: 320.0,
            height: 320.0,
        }
    }
}

impl SvgRadarChartPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        ensure_series("radar", &self.values, Some(&self.axes), 3)?;

        let center = SvgPoint::new(self.width * 0.5, self.height * 0.54);
        let radius = self.width.min(self.height) * 0.28;
        let mut scene = chart_scene(self.width, self.height, &self.theme)?;

        for ring in 1..=4 {
            let ring_radius = radius * ring as f32 / 4.0;
            scene = scene.with_node(polygon_outline(
                radar_vertices(
                    center,
                    ring_radius,
                    self.axes.len(),
                    &vec![1.0; self.axes.len()],
                ),
                self.theme.tokens.border_soft.clone(),
                "1",
            )?);
        }

        let vertices = radar_vertices(center, radius, self.axes.len(), &self.values);
        let outline = serialize_path_commands(
            &vertices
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

        scene = scene.with_node(SvgDocumentNode::Path(
            SvgPathArtifact::new(None, outline, true)
                .with_attr("fill", format!("{}66", self.theme.tokens.accent))
                .with_attr("stroke", self.theme.tokens.accent.clone())
                .with_attr("stroke-width", "2.5"),
        ));

        scene = scene.with_node(radar_axes(center, radius, &self.axes, &self.theme)?);
        Ok(scene.to_document())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgPolarChartSegment {
    pub label: String,
    pub value: f32,
    pub color: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgPolarChartPreset {
    pub segments: Vec<SvgPolarChartSegment>,
    pub theme: SvgTheme,
    pub width: f32,
    pub height: f32,
}

impl Default for SvgPolarChartPreset {
    fn default() -> Self {
        Self {
            segments: vec![
                SvgPolarChartSegment {
                    label: "North".into(),
                    value: 0.72,
                    color: None,
                },
                SvgPolarChartSegment {
                    label: "East".into(),
                    value: 0.54,
                    color: None,
                },
                SvgPolarChartSegment {
                    label: "South".into(),
                    value: 0.84,
                    color: None,
                },
                SvgPolarChartSegment {
                    label: "West".into(),
                    value: 0.41,
                    color: None,
                },
            ],
            theme: SvgTheme::liquid(),
            width: 320.0,
            height: 320.0,
        }
    }
}

impl SvgPolarChartPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        ensure_segments("polar", &self.segments)?;

        let center = SvgPoint::new(self.width * 0.5, self.height * 0.5);
        let inner_radius = self.width.min(self.height) * 0.11;
        let outer_radius = self.width.min(self.height) * 0.34;
        let sweep = std::f32::consts::TAU / self.segments.len() as f32;
        let mut scene = chart_scene(self.width, self.height, &self.theme)?;

        for ring in 1..=4 {
            scene = scene.with_node(SvgDocumentNode::Path(
                SvgPathArtifact::new(
                    None,
                    circle_path(center, outer_radius * ring as f32 / 4.0)?,
                    true,
                )
                .with_attr("fill", "none")
                .with_attr("stroke", self.theme.tokens.border_soft.clone())
                .with_attr("stroke-width", "1"),
            ));
        }

        for (index, segment) in self.segments.iter().enumerate() {
            let start = -std::f32::consts::FRAC_PI_2 + sweep * index as f32;
            let end = start + sweep * 0.78;
            let radius =
                inner_radius + (outer_radius - inner_radius) * segment.value.clamp(0.0, 1.0);
            let color = segment
                .color
                .clone()
                .unwrap_or_else(|| palette_color(&self.theme, index));
            scene = scene.with_node(radial_bar_node(
                center,
                inner_radius,
                radius,
                start,
                end,
                color,
            )?);
            scene = scene.with_node(polar_label_node(
                center,
                outer_radius + 18.0,
                start + sweep * 0.39,
                &segment.label,
                &self.theme,
            )?);
        }

        Ok(scene.to_document())
    }
}

fn chart_scene(width: f32, height: f32, theme: &SvgTheme) -> Result<SvgComponentScene, SvgError> {
    Ok(SvgComponentScene::new(width, height)?
        .with_attr("data-svg-surface", "chart")
        .with_attr("data-svg-theme", theme.name.clone()))
}

fn ensure_series(
    component: &'static str,
    values: &[f32],
    labels: Option<&[String]>,
    min_len: usize,
) -> Result<(), SvgError> {
    if values.len() < min_len || values.iter().any(|value| !value.is_finite()) {
        return Err(SvgError::InvalidPreset(component));
    }
    if let Some(labels) = labels
        && !labels.is_empty()
        && labels.len() != values.len()
    {
        return Err(SvgError::InvalidPreset(component));
    }
    Ok(())
}

fn ensure_segments<T>(component: &'static str, segments: &[T]) -> Result<(), SvgError> {
    if segments.is_empty() {
        Err(SvgError::InvalidPreset(component))
    } else {
        Ok(())
    }
}

fn normalized_points(frame: SvgRect, values: &[f32]) -> Vec<SvgPoint> {
    let step = if values.len() <= 1 {
        0.0
    } else {
        frame.width / (values.len() - 1) as f32
    };
    values
        .iter()
        .enumerate()
        .map(|(index, value)| {
            SvgPoint::new(
                frame.x + step * index as f32,
                frame.y + frame.height - frame.height * value.clamp(0.0, 1.0),
            )
        })
        .collect()
}

fn horizontal_grid(
    frame: SvgRect,
    theme: &SvgTheme,
    rows: usize,
) -> Result<SvgDocumentNode, SvgError> {
    let mut group = SvgGroupNode::new(Vec::new());
    for index in 0..=rows {
        let y = frame.y + frame.height * index as f32 / rows as f32;
        let data = serialize_path_commands(
            &[
                SvgPathCommand::MoveTo(SvgPoint::new(frame.x, y)),
                SvgPathCommand::LineTo(SvgPoint::new(frame.x + frame.width, y)),
            ],
            SvgPathWriteCfg::default(),
        )?;
        group.children.push(SvgDocumentNode::Path(
            SvgPathArtifact::new(None, data, false)
                .with_attr("fill", "none")
                .with_attr("stroke", theme.tokens.border_soft.clone())
                .with_attr("stroke-width", "1"),
        ));
    }
    Ok(SvgDocumentNode::Group(group))
}

fn vertical_grid(
    frame: SvgRect,
    theme: &SvgTheme,
    columns: usize,
) -> Result<SvgDocumentNode, SvgError> {
    let mut group = SvgGroupNode::new(Vec::new());
    for index in 0..=columns {
        let x = frame.x + frame.width * index as f32 / columns as f32;
        let data = serialize_path_commands(
            &[
                SvgPathCommand::MoveTo(SvgPoint::new(x, frame.y)),
                SvgPathCommand::LineTo(SvgPoint::new(x, frame.y + frame.height)),
            ],
            SvgPathWriteCfg::default(),
        )?;
        group.children.push(SvgDocumentNode::Path(
            SvgPathArtifact::new(None, data, false)
                .with_attr("fill", "none")
                .with_attr("stroke", theme.tokens.border_soft.clone())
                .with_attr("stroke-width", "1"),
        ));
    }
    Ok(SvgDocumentNode::Group(group))
}

fn line_path_node(
    points: &[SvgPoint],
    stroke: &str,
    width: f32,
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
            .collect::<Vec<_>>(),
        SvgPathWriteCfg::default(),
    )?;
    Ok(SvgDocumentNode::Path(
        SvgPathArtifact::new(None, data, false)
            .with_attr("fill", "none")
            .with_attr("stroke", stroke.to_string())
            .with_attr("stroke-width", format_num(width, 2))
            .with_attr("stroke-linejoin", "round")
            .with_attr("stroke-linecap", "round"),
    ))
}

fn line_area_node(
    frame: SvgRect,
    points: &[SvgPoint],
    theme: &SvgTheme,
) -> Result<SvgDocumentNode, SvgError> {
    let mut commands = Vec::with_capacity(points.len() + 3);
    commands.push(SvgPathCommand::MoveTo(SvgPoint::new(
        points[0].x,
        frame.y + frame.height,
    )));
    commands.extend(points.iter().enumerate().map(|(index, point)| {
        if index == 0 {
            SvgPathCommand::LineTo(*point)
        } else {
            SvgPathCommand::LineTo(*point)
        }
    }));
    let last = *points.last().ok_or(SvgError::InvalidPreset("line"))?;
    commands.push(SvgPathCommand::LineTo(SvgPoint::new(
        last.x,
        frame.y + frame.height,
    )));
    commands.push(SvgPathCommand::ClosePath);
    let data = serialize_path_commands(&commands, SvgPathWriteCfg::default())?;
    Ok(SvgDocumentNode::Path(
        SvgPathArtifact::new(None, data, true)
            .with_attr("fill", format!("{}22", theme.tokens.accent))
            .with_attr("stroke", "none"),
    ))
}

fn point_markers(points: &[SvgPoint], theme: &SvgTheme) -> Result<SvgDocumentNode, SvgError> {
    let mut group = SvgGroupNode::new(Vec::new());
    for point in points {
        group.children.push(SvgDocumentNode::Path(
            SvgPathArtifact::new(None, circle_path(*point, 4.5)?, true)
                .with_attr("fill", theme.tokens.surface.clone())
                .with_attr("stroke", theme.tokens.accent.clone())
                .with_attr("stroke-width", "2"),
        ));
    }
    Ok(SvgDocumentNode::Group(group))
}

fn axis_labels(
    frame: SvgRect,
    labels: &[String],
    theme: &SvgTheme,
) -> Result<SvgDocumentNode, SvgError> {
    let mut group = SvgGroupNode::new(Vec::new());
    let metrics = SvgTextMetrics::caption(theme);
    let step = if labels.len() <= 1 {
        0.0
    } else {
        frame.width / (labels.len() - 1) as f32
    };
    for (index, label) in labels.iter().enumerate() {
        group.children.push(SvgDocumentNode::Text(
            SvgTextNode::new(
                frame.x + step * index as f32,
                frame.y + frame.height + 22.0,
                label.clone(),
            )
            .with_anchor(SvgTextAnchor::Middle)
            .with_style(metrics.to_style()),
        ));
    }
    Ok(SvgDocumentNode::Group(group))
}

fn arc_stroke_node(
    center: SvgPoint,
    radius: f32,
    start: f32,
    end: f32,
    stroke: String,
    stroke_width: f32,
) -> Result<SvgDocumentNode, SvgError> {
    let points = arc_points(center, radius, start, end);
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
            .with_attr("stroke", stroke)
            .with_attr("stroke-width", format_num(stroke_width, 2))
            .with_attr("stroke-linecap", "round"),
    ))
}

fn arc_points(center: SvgPoint, radius: f32, start: f32, end: f32) -> Vec<SvgPoint> {
    let steps = 24usize;
    (0..=steps)
        .map(|index| {
            let t = start + (end - start) * index as f32 / steps as f32;
            SvgPoint::new(center.x + radius * t.cos(), center.y + radius * t.sin())
        })
        .collect()
}

fn donut_legend(
    frame: SvgRect,
    segments: &[SvgDonutSegment],
    theme: &SvgTheme,
) -> Result<SvgDocumentNode, SvgError> {
    let mut group = SvgGroupNode::new(Vec::new());
    let text_style = SvgTextMetrics::body(theme)
        .to_style()
        .with_attr("font-size", "13")
        .with_attr("font-weight", "600");
    let caption_style = SvgTextMetrics::caption(theme).to_style();
    for (index, segment) in segments.iter().enumerate() {
        let y = frame.y + index as f32 * 38.0;
        let color = segment
            .color
            .clone()
            .unwrap_or_else(|| palette_color(theme, index));
        group.children.push(SvgDocumentNode::Path(
            SvgPathArtifact::new(
                None,
                rounded_rect_path(SvgRect::new(frame.x, y, 14.0, 14.0), 4.0)?,
                true,
            )
            .with_attr("fill", color),
        ));
        group.children.push(SvgDocumentNode::Text(
            SvgTextNode::new(frame.x + 24.0, y + 11.0, segment.label.clone())
                .with_style(text_style.clone()),
        ));
        group.children.push(SvgDocumentNode::Text(
            SvgTextNode::new(
                frame.x + frame.width,
                y + 11.0,
                format!("{}%", format_num(segment.value * 100.0, 0)),
            )
            .with_anchor(SvgTextAnchor::End)
            .with_style(caption_style.clone()),
        ));
    }
    Ok(SvgDocumentNode::Group(group))
}

fn donut_bottom_legend(
    frame: SvgRect,
    segments: &[SvgDonutSegment],
    theme: &SvgTheme,
) -> Result<SvgDocumentNode, SvgError> {
    let mut group = SvgGroupNode::new(Vec::new());
    let slot = frame.width / segments.len().max(1) as f32;
    let label_style = SvgTextMetrics::caption(theme)
        .to_style()
        .with_attr("font-weight", "600");
    let value_style = SvgTextMetrics::caption(theme).to_style();

    for (index, segment) in segments.iter().enumerate() {
        let x = frame.x + slot * index as f32;
        let color = segment
            .color
            .clone()
            .unwrap_or_else(|| palette_color(theme, index));

        group.children.push(SvgDocumentNode::Path(
            SvgPathArtifact::new(
                None,
                rounded_rect_path(SvgRect::new(x + 4.0, frame.y + 4.0, 14.0, 14.0), 4.0)?,
                true,
            )
            .with_attr("fill", color),
        ));
        group.children.push(SvgDocumentNode::Text(
            SvgTextNode::new(x + 26.0, frame.y + 14.0, segment.label.clone())
                .with_style(label_style.clone()),
        ));
        group.children.push(SvgDocumentNode::Text(
            SvgTextNode::new(
                x + 26.0,
                frame.y + 31.0,
                format!("{}%", format_num(segment.value.clamp(0.0, 1.0) * 100.0, 0)),
            )
            .with_style(value_style.clone()),
        ));
    }

    Ok(SvgDocumentNode::Group(group))
}

fn radar_vertices(center: SvgPoint, radius: f32, sides: usize, values: &[f32]) -> Vec<SvgPoint> {
    let start = -std::f32::consts::FRAC_PI_2;
    (0..sides)
        .map(|index| {
            let angle = start + std::f32::consts::TAU * index as f32 / sides as f32;
            let value = values.get(index).copied().unwrap_or(1.0).clamp(0.0, 1.0);
            SvgPoint::new(
                center.x + radius * value * angle.cos(),
                center.y + radius * value * angle.sin(),
            )
        })
        .collect()
}

fn polygon_outline(
    points: Vec<SvgPoint>,
    stroke: String,
    width: &str,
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
        SvgPathArtifact::new(None, data, false)
            .with_attr("fill", "none")
            .with_attr("stroke", stroke)
            .with_attr("stroke-width", width),
    ))
}

fn radar_axes(
    center: SvgPoint,
    radius: f32,
    axes: &[String],
    theme: &SvgTheme,
) -> Result<SvgDocumentNode, SvgError> {
    let mut group = SvgGroupNode::new(Vec::new());
    let label_style = SvgTextMetrics::caption(theme).to_style();
    let start = -std::f32::consts::FRAC_PI_2;

    for (index, label) in axes.iter().enumerate() {
        let angle = start + std::f32::consts::TAU * index as f32 / axes.len() as f32;
        let end = SvgPoint::new(
            center.x + radius * angle.cos(),
            center.y + radius * angle.sin(),
        );
        let label_point = SvgPoint::new(
            center.x + (radius + 18.0) * angle.cos(),
            center.y + (radius + 18.0) * angle.sin(),
        );
        let data = serialize_path_commands(
            &[SvgPathCommand::MoveTo(center), SvgPathCommand::LineTo(end)],
            SvgPathWriteCfg::default(),
        )?;
        group.children.push(SvgDocumentNode::Path(
            SvgPathArtifact::new(None, data, false)
                .with_attr("fill", "none")
                .with_attr("stroke", theme.tokens.border_soft.clone())
                .with_attr("stroke-width", "1"),
        ));
        group.children.push(SvgDocumentNode::Text(
            SvgTextNode::new(label_point.x, label_point.y, label.clone())
                .with_anchor(SvgTextAnchor::Middle)
                .with_style(label_style.clone()),
        ));
    }
    Ok(SvgDocumentNode::Group(group))
}

fn radial_bar_node(
    center: SvgPoint,
    inner_radius: f32,
    outer_radius: f32,
    start: f32,
    end: f32,
    fill: String,
) -> Result<SvgDocumentNode, SvgError> {
    let outer = arc_points(center, outer_radius, start, end);
    let inner = arc_points(center, inner_radius, end, start);
    let mut commands = Vec::with_capacity(outer.len() + inner.len() + 2);
    for (index, point) in outer.iter().enumerate() {
        commands.push(if index == 0 {
            SvgPathCommand::MoveTo(*point)
        } else {
            SvgPathCommand::LineTo(*point)
        });
    }
    for point in inner {
        commands.push(SvgPathCommand::LineTo(point));
    }
    commands.push(SvgPathCommand::ClosePath);
    let data = serialize_path_commands(&commands, SvgPathWriteCfg::default())?;
    Ok(SvgDocumentNode::Path(
        SvgPathArtifact::new(None, data, true)
            .with_attr("fill", fill)
            .with_attr("stroke", "none"),
    ))
}

fn polar_label_node(
    center: SvgPoint,
    radius: f32,
    angle: f32,
    label: &str,
    theme: &SvgTheme,
) -> Result<SvgDocumentNode, SvgError> {
    let point = SvgPoint::new(
        center.x + radius * angle.cos(),
        center.y + radius * angle.sin(),
    );
    Ok(SvgDocumentNode::Text(
        SvgTextNode::new(point.x, point.y, label.to_string())
            .with_anchor(SvgTextAnchor::Middle)
            .with_style(SvgTextMetrics::caption(theme).to_style()),
    ))
}

fn ensure_scatter_points(
    component: &'static str,
    points: &[SvgScatterPoint],
) -> Result<(), SvgError> {
    if points.is_empty()
        || points
            .iter()
            .any(|point| !point.x.is_finite() || !point.y.is_finite() || !point.radius.is_finite())
    {
        return Err(SvgError::InvalidPreset(component));
    }
    Ok(())
}

fn ensure_heatmap(
    component: &'static str,
    rows: &[String],
    columns: &[String],
    values: &[Vec<f32>],
) -> Result<(), SvgError> {
    if rows.is_empty()
        || columns.is_empty()
        || values.len() != rows.len()
        || values
            .iter()
            .any(|row| row.len() != columns.len() || row.iter().any(|value| !value.is_finite()))
    {
        return Err(SvgError::InvalidPreset(component));
    }
    Ok(())
}

fn scatter_axis_bounds(values: impl Iterator<Item = f32>) -> (f32, f32) {
    let mut min = f32::INFINITY;
    let mut max = f32::NEG_INFINITY;
    for value in values {
        min = min.min(value);
        max = max.max(value);
    }
    if (max - min).abs() <= f32::EPSILON {
        (min - 0.5, max + 0.5)
    } else {
        (min, max)
    }
}

fn normalize_scalar(value: f32, min: f32, max: f32, start: f32, end: f32) -> f32 {
    let span = (max - min).max(f32::EPSILON);
    start + (end - start) * ((value - min) / span).clamp(0.0, 1.0)
}

fn heatmap_fill(theme: &SvgTheme, value: f32) -> (String, Option<f32>) {
    let value = value.clamp(0.0, 1.0);
    if value < 0.12 {
        (theme.tokens.surface_alt.clone(), None)
    } else {
        (theme.tokens.accent.clone(), Some(0.18 + value * 0.72))
    }
}

fn heatmap_text_color(theme: &SvgTheme, value: f32) -> String {
    if value > 0.58 {
        theme.tokens.background.clone()
    } else {
        theme.tokens.text.clone()
    }
}

fn palette_color(theme: &SvgTheme, index: usize) -> String {
    let palette = [
        theme.tokens.accent.clone(),
        theme.tokens.accent_alt.clone(),
        theme.tokens.success.clone(),
        theme.tokens.warning.clone(),
        theme.tokens.danger.clone(),
    ];
    palette[index % palette.len()].clone()
}
