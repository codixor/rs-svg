use crate::document::{
    SvgDefs, SvgDocument, SvgDocumentNode, SvgFilterDef, SvgFilterPrimitive, SvgGradientStop,
    SvgGroupNode, SvgLinearGradientDef, SvgNodeStyle, SvgRadialGradientDef, path_set_to_group,
};
use crate::{
    SvgAffine, SvgArtifact, SvgDocumentWriteCfg, SvgError, SvgMarkup, SvgPathArtifact,
    SvgPathCommand, SvgPathId, SvgPathSet, SvgPathWriteCfg, SvgPoint, SvgSize, SvgSourceName,
    SvgTransformList, SvgTransformOp, SvgViewBox, emit_cubic_path_data, lower_document,
    new_path_with_meta, rewrite_path_set, rotate_path_set, scale_path_set, serialize_path_commands,
    simplify_points, transform_path_set, translate_path_set,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SvgNeumorphismKind {
    Raised,
    Inset,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgNeumorphicShadowPreset {
    pub width: f32,
    pub height: f32,
    pub radius: f32,
    pub background: String,
    pub surface_fill: String,
    pub light_shadow: String,
    pub dark_shadow: String,
    pub distance: f32,
    pub blur: f32,
    pub opacity: f32,
    pub kind: SvgNeumorphismKind,
}

impl SvgNeumorphicShadowPreset {
    #[must_use]
    pub fn new(width: f32, height: f32) -> Self {
        Self {
            width,
            height,
            radius: 24.0,
            background: "#e6e9ef".to_string(),
            surface_fill: "#e6e9ef".to_string(),
            light_shadow: "#ffffff".to_string(),
            dark_shadow: "#c2c8d0".to_string(),
            distance: 10.0,
            blur: 18.0,
            opacity: 0.8,
            kind: SvgNeumorphismKind::Raised,
        }
    }

    #[must_use]
    pub fn with_radius(mut self, radius: f32) -> Self {
        self.radius = radius;
        self
    }

    #[must_use]
    pub fn with_kind(mut self, kind: SvgNeumorphismKind) -> Self {
        self.kind = kind;
        self
    }

    pub fn build_document(&self) -> Result<SvgDocument, SvgError> {
        validate_size(self.width, self.height)?;
        let defs = neumorphic_defs(self)?;
        let background = rounded_rect_path(0.0, 0.0, self.width, self.height, self.radius)?
            .with_class("preset-bg")
            .with_attr("fill", self.background.clone());
        let surface = rounded_rect_path(0.0, 0.0, self.width, self.height, self.radius)?
            .with_class("preset-surface")
            .with_attr("fill", self.surface_fill.clone());
        let mut nodes = vec![SvgDocumentNode::Path(background)];
        let surface_group = path_set_to_group(
            &typed_path_set(vec![surface])?,
            match self.kind {
                SvgNeumorphismKind::Raised => SvgNodeStyle::new()
                    .with_class("neumorph-surface")
                    .with_attr("filter", "url(#neu-shadow)")
                    .with_attr("opacity", format_float(self.opacity)),
                SvgNeumorphismKind::Inset => SvgNodeStyle::new()
                    .with_class("neumorph-surface")
                    .with_attr("filter", "url(#neu-inset)"),
            },
        );
        nodes.push(surface_group);

        Ok(base_doc(self.width, self.height)?
            .with_attr("data-preset", "neumorphism")
            .with_defs(defs)
            .with_node(nodes.remove(0))
            .with_node(nodes.remove(0)))
    }

    pub fn build_markup(&self) -> Result<String, SvgError> {
        Ok(lower_document(&self.build_document()?, preset_write_cfg())?.markup)
    }

    pub fn build_artifact(&self, source_name: impl AsRef<str>) -> Result<SvgArtifact, SvgError> {
        artifact_from_markup(source_name, self.width, self.height, self.build_markup()?)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgGlassMorphPreset {
    pub width: f32,
    pub height: f32,
    pub radius: f32,
    pub background: String,
    pub shadow: String,
    pub tint_start: String,
    pub tint_end: String,
    pub border: String,
    pub blur: f32,
    pub opacity: f32,
}

impl SvgGlassMorphPreset {
    #[must_use]
    pub fn new(width: f32, height: f32) -> Self {
        Self {
            width,
            height,
            radius: 26.0,
            background: "#0f172a".to_string(),
            shadow: "#020617".to_string(),
            tint_start: "rgba(255,255,255,0.30)".to_string(),
            tint_end: "rgba(255,255,255,0.08)".to_string(),
            border: "rgba(255,255,255,0.45)".to_string(),
            blur: 14.0,
            opacity: 1.0,
        }
    }

    #[must_use]
    pub fn with_radius(mut self, radius: f32) -> Self {
        self.radius = radius;
        self
    }

    pub fn build_document(&self) -> Result<SvgDocument, SvgError> {
        validate_size(self.width, self.height)?;
        let defs = glass_defs(self)?;

        let background = rounded_rect_path(0.0, 0.0, self.width, self.height, self.radius)?
            .with_class("preset-bg")
            .with_attr("fill", self.background.clone());

        let panel = rounded_rect_path(0.0, 0.0, self.width, self.height, self.radius)?
            .with_class("glass-panel")
            .with_attr("fill", "url(#glass-fill)")
            .with_attr("stroke", self.border.clone())
            .with_attr("stroke-width", "1.25");

        let highlight = cubic_curve_path(
            SvgPoint::new(self.radius * 0.8, self.radius * 0.8),
            SvgPoint::new(self.width * 0.25, self.radius * 0.15),
            SvgPoint::new(self.width * 0.55, self.height * 0.18),
            SvgPoint::new(self.width * 0.8, self.height * 0.2),
        )?
        .with_class("glass-highlight")
        .with_attr("fill", "none")
        .with_attr("stroke", "rgba(255,255,255,0.45)")
        .with_attr("stroke-width", "2")
        .with_attr("stroke-linecap", "round");
        let highlight_set = typed_path_set(vec![highlight])?;
        let rotated = rotate_path_set(
            &highlight_set,
            5.0,
            SvgPoint::new(self.width * 0.5, self.height * 0.5),
            preset_path_write_cfg(),
        )?;
        let rotated_paths = restyle_path_set(rotated, |path| {
            path.with_class("glass-highlight-soft")
                .with_attr("fill", "none")
                .with_attr("stroke", "rgba(255,255,255,0.16)")
                .with_attr("stroke-width", "1.25")
                .with_attr("stroke-linecap", "round")
                .with_attr("opacity", "0.75")
        })?;
        let glass_paths = merge_path_sets(typed_path_set(vec![panel])?, rotated_paths)?;
        let glass_group = SvgDocumentNode::Group(
            SvgGroupNode::new(path_nodes_from_set(&glass_paths)).with_style(
                SvgNodeStyle::new()
                    .with_class("glass-surface")
                    .with_attr("filter", "url(#glass-shadow)")
                    .with_attr("opacity", format_float(self.opacity)),
            ),
        );

        Ok(base_doc(self.width, self.height)?
            .with_attr("data-preset", "glass-morph")
            .with_defs(defs)
            .with_node(SvgDocumentNode::Path(background))
            .with_node(glass_group)
            .with_node(path_set_to_group(&highlight_set, SvgNodeStyle::new())))
    }

    pub fn build_markup(&self) -> Result<String, SvgError> {
        Ok(lower_document(&self.build_document()?, preset_write_cfg())?.markup)
    }

    pub fn build_artifact(&self, source_name: impl AsRef<str>) -> Result<SvgArtifact, SvgError> {
        artifact_from_markup(source_name, self.width, self.height, self.build_markup()?)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgLiquidMorphPreset {
    pub width: f32,
    pub height: f32,
    pub background: String,
    pub fill_start: String,
    pub fill_end: String,
    pub glow: String,
    pub blur: f32,
}

impl SvgLiquidMorphPreset {
    #[must_use]
    pub fn new(width: f32, height: f32) -> Self {
        Self {
            width,
            height,
            background: "#020617".to_string(),
            fill_start: "#38bdf8".to_string(),
            fill_end: "#a855f7".to_string(),
            glow: "#67e8f9".to_string(),
            blur: 18.0,
        }
    }

    pub fn build_document(&self) -> Result<SvgDocument, SvgError> {
        validate_size(self.width, self.height)?;
        let defs = liquid_defs(self)?;
        let background = rounded_rect_path(
            0.0,
            0.0,
            self.width,
            self.height,
            self.height.min(self.width) * 0.18,
        )?
        .with_class("preset-bg")
        .with_attr("fill", self.background.clone());

        let blob_points =
            simplify_points(&liquid_blob_points(self.width, self.height, 28), 2.5, true);
        let blob_data = emit_cubic_path_data(&blob_points, true, 0.55)?;
        let blob = SvgPathArtifact::new(None, blob_data, true)
            .with_class("liquid-blob")
            .with_attr("fill", "url(#liquid-fill)")
            .with_attr("opacity", "0.96");

        let droplet_base = ellipse_path(
            self.width * 0.36,
            self.height * 0.34,
            self.width.min(self.height) * 0.08,
            self.width.min(self.height) * 0.08,
        )?
        .with_class("liquid-accent")
        .with_attr("fill", "rgba(255,255,255,0.22)");
        let accent_base = typed_path_set(vec![droplet_base])?;
        let accent_shifted = translate_path_set(
            &accent_base,
            self.width * 0.27,
            self.height * 0.24,
            preset_path_write_cfg(),
        )?;
        let accent_shifted = restyle_path_set(accent_shifted, |path| {
            path.with_attr("fill", "rgba(255,255,255,0.16)")
                .with_attr("opacity", "0.9")
        })?;

        let liquid_group = SvgDocumentNode::Group(
            SvgGroupNode::new(path_nodes_from_set(&merge_path_sets(
                typed_path_set(vec![blob])?,
                accent_shifted,
            )?))
            .with_style(
                SvgNodeStyle::new()
                    .with_class("liquid-layer")
                    .with_attr("filter", "url(#liquid-glow)"),
            ),
        );

        Ok(base_doc(self.width, self.height)?
            .with_attr("data-preset", "liquid-morph")
            .with_defs(defs)
            .with_node(SvgDocumentNode::Path(background))
            .with_node(liquid_group)
            .with_node(path_set_to_group(&accent_base, SvgNodeStyle::new())))
    }

    pub fn build_markup(&self) -> Result<String, SvgError> {
        Ok(lower_document(&self.build_document()?, preset_write_cfg())?.markup)
    }

    pub fn build_artifact(&self, source_name: impl AsRef<str>) -> Result<SvgArtifact, SvgError> {
        artifact_from_markup(source_name, self.width, self.height, self.build_markup()?)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgSkeuomorphPreset {
    pub width: f32,
    pub height: f32,
    pub radius: f32,
    pub base: String,
    pub shade: String,
    pub light: String,
    pub accent: String,
}

impl SvgSkeuomorphPreset {
    #[must_use]
    pub fn new(width: f32, height: f32) -> Self {
        Self {
            width,
            height,
            radius: 28.0,
            base: "#8b5cf6".to_string(),
            shade: "#5b21b6".to_string(),
            light: "#ddd6fe".to_string(),
            accent: "#faf5ff".to_string(),
        }
    }

    pub fn build_document(&self) -> Result<SvgDocument, SvgError> {
        validate_size(self.width, self.height)?;
        let defs = skeuo_defs(self)?;

        let body = rounded_rect_path(0.0, 0.0, self.width, self.height, self.radius)?
            .with_class("skeuo-body")
            .with_attr("fill", "url(#skeuo-fill)")
            .with_attr("stroke", "rgba(255,255,255,0.24)")
            .with_attr("stroke-width", "1.5");
        let body_set = typed_path_set(vec![body])?;
        let center = SvgPoint::new(self.width * 0.5, self.height * 0.5);
        let inset_affine = SvgAffine::translate(-center.x, -center.y)
            .then(SvgAffine::scale(0.94, 0.9))
            .then(SvgAffine::translate(
                center.x,
                center.y + self.height * 0.01,
            ));
        let inset = transform_path_set(&body_set, inset_affine, preset_path_write_cfg())?;
        let inset = restyle_path_set(inset, |path| {
            path.with_class("skeuo-inset")
                .with_attr("fill", "none")
                .with_attr("stroke", "rgba(255,255,255,0.16)")
                .with_attr("stroke-width", "1")
        })?;
        let bevel_transform = SvgTransformList::new(vec![SvgTransformOp::Translate {
            tx: 0.0,
            ty: self.height * 0.01,
        }]);
        let bevel = line_path(
            SvgPoint::new(self.radius * 0.9, self.radius * 0.85),
            SvgPoint::new(self.width - self.radius * 0.9, self.radius * 0.85),
        )?
        .with_class("skeuo-bevel")
        .with_transform(bevel_transform.to_svg_string(3))
        .with_attr("fill", "none")
        .with_attr("stroke", self.accent.clone())
        .with_attr("stroke-width", "2.5")
        .with_attr("stroke-linecap", "round")
        .with_attr("opacity", "0.6");

        let surface_group = SvgDocumentNode::Group(
            SvgGroupNode::new(path_nodes_from_set(&merge_path_sets(body_set, inset)?)).with_style(
                SvgNodeStyle::new()
                    .with_class("skeuo-surface")
                    .with_attr("filter", "url(#skeuo-depth)"),
            ),
        );

        Ok(base_doc(self.width, self.height)?
            .with_attr("data-preset", "skeuomorph")
            .with_defs(defs)
            .with_node(surface_group)
            .with_node(SvgDocumentNode::Path(bevel)))
    }

    pub fn build_markup(&self) -> Result<String, SvgError> {
        Ok(lower_document(&self.build_document()?, preset_write_cfg())?.markup)
    }

    pub fn build_artifact(&self, source_name: impl AsRef<str>) -> Result<SvgArtifact, SvgError> {
        artifact_from_markup(source_name, self.width, self.height, self.build_markup()?)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgFlatishPreset {
    pub width: f32,
    pub height: f32,
    pub radius: f32,
    pub start: String,
    pub end: String,
    pub shadow: String,
}

impl SvgFlatishPreset {
    #[must_use]
    pub fn new(width: f32, height: f32) -> Self {
        Self {
            width,
            height,
            radius: 22.0,
            start: "#22c55e".to_string(),
            end: "#16a34a".to_string(),
            shadow: "#052e16".to_string(),
        }
    }

    pub fn build_document(&self) -> Result<SvgDocument, SvgError> {
        validate_size(self.width, self.height)?;
        let defs = flatish_defs(self)?;
        let body = rounded_rect_path(0.0, 0.0, self.width, self.height, self.radius)?
            .with_class("flatish-body")
            .with_attr("fill", "url(#flatish-fill)");
        let body_set = typed_path_set(vec![body])?;
        let shadow_set = translate_path_set(&body_set, 0.0, 4.0, preset_path_write_cfg())?;
        let shadow_set = restyle_path_set(shadow_set, |path| {
            path.with_class("flatish-shadow")
                .with_attr("fill", self.shadow.clone())
                .with_attr("opacity", "0.22")
        })?;
        let inner_scale = 0.985_f32;
        let inner_set =
            scale_path_set(&body_set, inner_scale, inner_scale, preset_path_write_cfg())?;
        let inner_set = translate_path_set(
            &inner_set,
            self.width * (1.0 - inner_scale) * 0.5,
            self.height * (1.0 - inner_scale) * 0.5,
            preset_path_write_cfg(),
        )?;
        let inner_set = restyle_path_set(inner_set, |path| {
            path.with_class("flatish-inner")
                .with_attr("fill", "none")
                .with_attr("stroke", "rgba(255,255,255,0.18)")
                .with_attr("stroke-width", "1")
        })?;

        Ok(base_doc(self.width, self.height)?
            .with_attr("data-preset", "flatish")
            .with_defs(defs)
            .with_node(path_set_to_group(&shadow_set, SvgNodeStyle::new()))
            .with_node(path_set_to_group(
                &merge_path_sets(body_set, inner_set)?,
                SvgNodeStyle::new().with_class("flatish-surface"),
            )))
    }

    pub fn build_markup(&self) -> Result<String, SvgError> {
        Ok(lower_document(&self.build_document()?, preset_write_cfg())?.markup)
    }

    pub fn build_artifact(&self, source_name: impl AsRef<str>) -> Result<SvgArtifact, SvgError> {
        artifact_from_markup(source_name, self.width, self.height, self.build_markup()?)
    }
}

fn base_doc(width: f32, height: f32) -> Result<SvgDocument, SvgError> {
    Ok(SvgDocument::new()
        .with_view_box(SvgViewBox::new(0.0, 0.0, width, height)?)
        .with_size(SvgSize::new(width, height)?))
}

fn validate_size(width: f32, height: f32) -> Result<(), SvgError> {
    if width.is_finite() && height.is_finite() && width > 0.0 && height > 0.0 {
        Ok(())
    } else {
        Err(SvgError::InvalidPreset("non-positive size"))
    }
}

fn artifact_from_markup(
    source_name: impl AsRef<str>,
    width: f32,
    height: f32,
    markup: String,
) -> Result<SvgArtifact, SvgError> {
    Ok(SvgArtifact::new(
        SvgSourceName::new(source_name)?,
        SvgMarkup::new(markup)?,
        Some(SvgViewBox::new(0.0, 0.0, width, height)?),
        Some(SvgSize::new(width, height)?),
    ))
}

fn preset_write_cfg() -> SvgDocumentWriteCfg {
    SvgDocumentWriteCfg::default()
        .with_path_write(preset_path_write_cfg())
        .with_minify(true)
}

fn preset_path_write_cfg() -> SvgPathWriteCfg {
    SvgPathWriteCfg::new().with_precision(3).with_minify(true)
}

fn typed_path_set(paths: Vec<SvgPathArtifact>) -> Result<SvgPathSet, SvgError> {
    let path_set = SvgPathSet::new(paths)?;
    rewrite_path_set(&path_set, preset_path_write_cfg())
}

fn merge_path_sets(lhs: SvgPathSet, rhs: SvgPathSet) -> Result<SvgPathSet, SvgError> {
    let mut paths = lhs.into_vec();
    paths.extend(rhs.into_vec());
    typed_path_set(paths)
}

fn restyle_path_set<F>(paths: SvgPathSet, f: F) -> Result<SvgPathSet, SvgError>
where
    F: FnMut(SvgPathArtifact) -> SvgPathArtifact,
{
    typed_path_set(paths.into_vec().into_iter().map(f).collect())
}

fn path_nodes_from_set(paths: &SvgPathSet) -> Vec<SvgDocumentNode> {
    paths
        .as_slice()
        .iter()
        .cloned()
        .map(SvgDocumentNode::Path)
        .collect()
}

fn rounded_rect_path(
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    radius: f32,
) -> Result<SvgPathArtifact, SvgError> {
    let r = radius.min(width * 0.5).min(height * 0.5).max(0.0);
    let k = 0.552_284_8_f32;
    let rx = r * k;
    let ry = r * k;
    let commands = vec![
        SvgPathCommand::MoveTo(SvgPoint::new(x + r, y)),
        SvgPathCommand::LineTo(SvgPoint::new(x + width - r, y)),
        SvgPathCommand::CubicTo {
            c1: SvgPoint::new(x + width - r + rx, y),
            c2: SvgPoint::new(x + width, y + r - ry),
            point: SvgPoint::new(x + width, y + r),
        },
        SvgPathCommand::LineTo(SvgPoint::new(x + width, y + height - r)),
        SvgPathCommand::CubicTo {
            c1: SvgPoint::new(x + width, y + height - r + ry),
            c2: SvgPoint::new(x + width - r + rx, y + height),
            point: SvgPoint::new(x + width - r, y + height),
        },
        SvgPathCommand::LineTo(SvgPoint::new(x + r, y + height)),
        SvgPathCommand::CubicTo {
            c1: SvgPoint::new(x + r - rx, y + height),
            c2: SvgPoint::new(x, y + height - r + ry),
            point: SvgPoint::new(x, y + height - r),
        },
        SvgPathCommand::LineTo(SvgPoint::new(x, y + r)),
        SvgPathCommand::CubicTo {
            c1: SvgPoint::new(x, y + r - ry),
            c2: SvgPoint::new(x + r - rx, y),
            point: SvgPoint::new(x + r, y),
        },
        SvgPathCommand::ClosePath,
    ];
    artifact_from_commands(commands, true)
}

fn ellipse_path(cx: f32, cy: f32, rx: f32, ry: f32) -> Result<SvgPathArtifact, SvgError> {
    let k = 0.552_284_8_f32;
    let ox = rx * k;
    let oy = ry * k;
    artifact_from_commands(
        vec![
            SvgPathCommand::MoveTo(SvgPoint::new(cx, cy - ry)),
            SvgPathCommand::CubicTo {
                c1: SvgPoint::new(cx + ox, cy - ry),
                c2: SvgPoint::new(cx + rx, cy - oy),
                point: SvgPoint::new(cx + rx, cy),
            },
            SvgPathCommand::CubicTo {
                c1: SvgPoint::new(cx + rx, cy + oy),
                c2: SvgPoint::new(cx + ox, cy + ry),
                point: SvgPoint::new(cx, cy + ry),
            },
            SvgPathCommand::CubicTo {
                c1: SvgPoint::new(cx - ox, cy + ry),
                c2: SvgPoint::new(cx - rx, cy + oy),
                point: SvgPoint::new(cx - rx, cy),
            },
            SvgPathCommand::CubicTo {
                c1: SvgPoint::new(cx - rx, cy - oy),
                c2: SvgPoint::new(cx - ox, cy - ry),
                point: SvgPoint::new(cx, cy - ry),
            },
            SvgPathCommand::ClosePath,
        ],
        true,
    )
}

fn line_path(start: SvgPoint, end: SvgPoint) -> Result<SvgPathArtifact, SvgError> {
    artifact_from_commands(
        vec![SvgPathCommand::MoveTo(start), SvgPathCommand::LineTo(end)],
        false,
    )
}

fn cubic_curve_path(
    start: SvgPoint,
    c1: SvgPoint,
    c2: SvgPoint,
    end: SvgPoint,
) -> Result<SvgPathArtifact, SvgError> {
    artifact_from_commands(
        vec![
            SvgPathCommand::MoveTo(start),
            SvgPathCommand::CubicTo { c1, c2, point: end },
        ],
        false,
    )
}

fn artifact_from_commands(
    commands: Vec<SvgPathCommand>,
    closed: bool,
) -> Result<SvgPathArtifact, SvgError> {
    let data = serialize_path_commands(&commands, preset_path_write_cfg())?;
    Ok(new_path_with_meta(
        None::<SvgPathId>,
        data,
        closed,
        crate::SvgNodeMeta::default(),
    ))
}

fn liquid_blob_points(width: f32, height: f32, samples: usize) -> Vec<SvgPoint> {
    let count = samples.max(8);
    let cx = width * 0.5;
    let cy = height * 0.5;
    let rx = width * 0.28;
    let ry = height * 0.32;
    let mut points = Vec::with_capacity(count + 1);
    for index in 0..count {
        let t = index as f32 / count as f32;
        let angle = t * std::f32::consts::TAU;
        let wave = 1.0 + 0.12 * (angle * 3.0).sin() + 0.07 * (angle * 5.0 + 0.8).cos();
        points.push(SvgPoint::new(
            cx + rx * wave * angle.cos(),
            cy + ry * wave * angle.sin(),
        ));
    }
    points.push(points[0]);
    points
}

fn neumorphic_defs(preset: &SvgNeumorphicShadowPreset) -> Result<SvgDefs, SvgError> {
    let dx = preset.distance;
    let dy = preset.distance;
    let filter = match preset.kind {
        SvgNeumorphismKind::Raised => SvgFilterDef::new("neu-shadow")
            .with_region("-40%", "-40%", "180%", "180%")
            .with_primitive(
                SvgFilterPrimitive::drop_shadow()
                    .with_attr("dx", format_float(-dx))
                    .with_attr("dy", format_float(-dy))
                    .with_attr("stdDeviation", format_float(preset.blur))
                    .with_attr("flood-color", preset.light_shadow.clone())
                    .with_attr("flood-opacity", format_float(preset.opacity)),
            )
            .with_primitive(
                SvgFilterPrimitive::drop_shadow()
                    .with_attr("dx", format_float(dx))
                    .with_attr("dy", format_float(dy))
                    .with_attr("stdDeviation", format_float(preset.blur))
                    .with_attr("flood-color", preset.dark_shadow.clone())
                    .with_attr("flood-opacity", format_float(preset.opacity)),
            ),
        SvgNeumorphismKind::Inset => SvgFilterDef::new("neu-inset")
            .with_region("-40%", "-40%", "180%", "180%")
            .with_primitive(
                SvgFilterPrimitive::offset()
                    .with_attr("dx", format_float(-dx))
                    .with_attr("dy", format_float(-dy))
                    .with_attr("in", "SourceAlpha")
                    .with_attr("result", "off1"),
            )
            .with_primitive(
                SvgFilterPrimitive::gaussian_blur()
                    .with_attr("in", "off1")
                    .with_attr("stdDeviation", format_float(preset.blur * 0.5))
                    .with_attr("result", "blur1"),
            )
            .with_primitive(
                SvgFilterPrimitive::flood()
                    .with_attr("flood-color", preset.light_shadow.clone())
                    .with_attr("flood-opacity", format_float(preset.opacity))
                    .with_attr("result", "flood1"),
            )
            .with_primitive(
                SvgFilterPrimitive::composite()
                    .with_attr("in", "flood1")
                    .with_attr("in2", "blur1")
                    .with_attr("operator", "in")
                    .with_attr("result", "inner1"),
            )
            .with_primitive(
                SvgFilterPrimitive::offset()
                    .with_attr("dx", format_float(dx))
                    .with_attr("dy", format_float(dy))
                    .with_attr("in", "SourceAlpha")
                    .with_attr("result", "off2"),
            )
            .with_primitive(
                SvgFilterPrimitive::gaussian_blur()
                    .with_attr("in", "off2")
                    .with_attr("stdDeviation", format_float(preset.blur * 0.45))
                    .with_attr("result", "blur2"),
            )
            .with_primitive(
                SvgFilterPrimitive::flood()
                    .with_attr("flood-color", preset.dark_shadow.clone())
                    .with_attr("flood-opacity", format_float(preset.opacity))
                    .with_attr("result", "flood2"),
            )
            .with_primitive(
                SvgFilterPrimitive::composite()
                    .with_attr("in", "flood2")
                    .with_attr("in2", "blur2")
                    .with_attr("operator", "in")
                    .with_attr("result", "inner2"),
            )
            .with_primitive(
                SvgFilterPrimitive::merge()
                    .with_child(SvgFilterPrimitive::merge_node().with_attr("in", "SourceGraphic"))
                    .with_child(SvgFilterPrimitive::merge_node().with_attr("in", "inner1"))
                    .with_child(SvgFilterPrimitive::merge_node().with_attr("in", "inner2")),
            ),
    };
    Ok(SvgDefs {
        filters: vec![filter],
        ..SvgDefs::default()
    })
}

fn glass_defs(preset: &SvgGlassMorphPreset) -> Result<SvgDefs, SvgError> {
    let gradient_transform = SvgTransformList::new(vec![SvgTransformOp::Rotate {
        degrees: -18.0,
        center: None,
    }]);
    Ok(SvgDefs {
        linear_gradients: vec![
            SvgLinearGradientDef::new("glass-fill")
                .with_coords("0%", "0%", "100%", "100%")
                .with_transform(gradient_transform.to_svg_string(3))
                .with_stop(SvgGradientStop::new("0%", preset.tint_start.clone()))
                .with_stop(SvgGradientStop::new("100%", preset.tint_end.clone())),
        ],
        filters: vec![
            SvgFilterDef::new("glass-shadow")
                .with_region("-40%", "-40%", "180%", "180%")
                .with_primitive(
                    SvgFilterPrimitive::drop_shadow()
                        .with_attr("dx", "0")
                        .with_attr("dy", "10")
                        .with_attr("stdDeviation", format_float(preset.blur * 0.65))
                        .with_attr("flood-color", preset.shadow.clone())
                        .with_attr("flood-opacity", "0.35"),
                ),
        ],
        ..SvgDefs::default()
    })
}

fn liquid_defs(preset: &SvgLiquidMorphPreset) -> Result<SvgDefs, SvgError> {
    Ok(SvgDefs {
        radial_gradients: vec![
            SvgRadialGradientDef::new("liquid-fill")
                .with_center("50%", "40%", "70%")
                .with_focus("35%", "25%", None)
                .with_stop(SvgGradientStop::new("0%", preset.fill_start.clone()))
                .with_stop(SvgGradientStop::new("100%", preset.fill_end.clone())),
        ],
        filters: vec![
            SvgFilterDef::new("liquid-glow")
                .with_region("-60%", "-60%", "220%", "220%")
                .with_primitive(
                    SvgFilterPrimitive::drop_shadow()
                        .with_attr("dx", "0")
                        .with_attr("dy", "0")
                        .with_attr("stdDeviation", format_float(preset.blur))
                        .with_attr("flood-color", preset.glow.clone())
                        .with_attr("flood-opacity", "0.55"),
                ),
        ],
        ..SvgDefs::default()
    })
}

fn skeuo_defs(preset: &SvgSkeuomorphPreset) -> Result<SvgDefs, SvgError> {
    let gradient_transform =
        SvgTransformList::new(vec![SvgTransformOp::Translate { tx: 0.0, ty: 0.0 }]);
    Ok(SvgDefs {
        linear_gradients: vec![
            SvgLinearGradientDef::new("skeuo-fill")
                .with_coords("0%", "0%", "0%", "100%")
                .with_transform(gradient_transform.to_svg_string(3))
                .with_stop(SvgGradientStop::new("0%", preset.light.clone()))
                .with_stop(SvgGradientStop::new("45%", preset.base.clone()))
                .with_stop(SvgGradientStop::new("100%", preset.shade.clone())),
        ],
        filters: vec![
            SvgFilterDef::new("skeuo-depth")
                .with_region("-50%", "-50%", "200%", "220%")
                .with_primitive(
                    SvgFilterPrimitive::offset()
                        .with_attr("dx", "0")
                        .with_attr("dy", "3")
                        .with_attr("in", "SourceAlpha")
                        .with_attr("result", "off"),
                )
                .with_primitive(
                    SvgFilterPrimitive::gaussian_blur()
                        .with_attr("in", "off")
                        .with_attr("stdDeviation", "6")
                        .with_attr("result", "blur"),
                )
                .with_primitive(
                    SvgFilterPrimitive::flood()
                        .with_attr("flood-color", "#12052b")
                        .with_attr("flood-opacity", "0.35")
                        .with_attr("result", "shadow"),
                )
                .with_primitive(
                    SvgFilterPrimitive::composite()
                        .with_attr("in", "shadow")
                        .with_attr("in2", "blur")
                        .with_attr("operator", "in")
                        .with_attr("result", "shadow"),
                )
                .with_primitive(
                    SvgFilterPrimitive::merge()
                        .with_child(SvgFilterPrimitive::merge_node().with_attr("in", "shadow"))
                        .with_child(
                            SvgFilterPrimitive::merge_node().with_attr("in", "SourceGraphic"),
                        ),
                ),
        ],
        ..SvgDefs::default()
    })
}

fn flatish_defs(preset: &SvgFlatishPreset) -> Result<SvgDefs, SvgError> {
    Ok(SvgDefs {
        linear_gradients: vec![
            SvgLinearGradientDef::new("flatish-fill")
                .with_coords("0%", "0%", "0%", "100%")
                .with_stop(SvgGradientStop::new("0%", preset.start.clone()))
                .with_stop(SvgGradientStop::new("100%", preset.end.clone())),
        ],
        ..SvgDefs::default()
    })
}

fn format_float(value: f32) -> String {
    let mut s = format!("{value:.3}");
    if let Some(dot) = s.find('.') {
        let mut end = s.len();
        while end > dot + 1 && s.as_bytes()[end - 1] == b'0' {
            end -= 1;
        }
        if end > dot && s.as_bytes()[end - 1] == b'.' {
            end -= 1;
        }
        s.truncate(end);
    }
    if s == "-0" {
        s.clear();
        s.push('0');
    }
    s
}
