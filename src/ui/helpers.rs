use crate::{SvgComponentState, SvgTheme};
use crate::{
    SvgDocumentNode, SvgError, SvgFilterDef, SvgFilterPrimitive, SvgGradientStop,
    SvgLinearGradientDef, SvgPathArtifact, SvgPathCommand, SvgPathData, SvgPathWriteCfg, SvgPoint,
    SvgSize, SvgSymbolDef, SvgViewBox, emit_cubic_path_data, format_num, serialize_path_commands,
    symbol_from_nodes,
};

use super::core::SvgRect;

pub fn rounded_rect_path(rect: SvgRect, radius: f32) -> Result<SvgPathData, SvgError> {
    let r = radius.min(rect.width * 0.5).min(rect.height * 0.5).max(0.0);
    let c = 0.552_284_8 * r;
    serialize_path_commands(
        &[
            SvgPathCommand::MoveTo(SvgPoint::new(rect.x + r, rect.y)),
            SvgPathCommand::LineTo(SvgPoint::new(rect.x + rect.width - r, rect.y)),
            SvgPathCommand::CubicTo {
                c1: SvgPoint::new(rect.x + rect.width - r + c, rect.y),
                c2: SvgPoint::new(rect.x + rect.width, rect.y + r - c),
                point: SvgPoint::new(rect.x + rect.width, rect.y + r),
            },
            SvgPathCommand::LineTo(SvgPoint::new(rect.x + rect.width, rect.y + rect.height - r)),
            SvgPathCommand::CubicTo {
                c1: SvgPoint::new(rect.x + rect.width, rect.y + rect.height - r + c),
                c2: SvgPoint::new(rect.x + rect.width - r + c, rect.y + rect.height),
                point: SvgPoint::new(rect.x + rect.width - r, rect.y + rect.height),
            },
            SvgPathCommand::LineTo(SvgPoint::new(rect.x + r, rect.y + rect.height)),
            SvgPathCommand::CubicTo {
                c1: SvgPoint::new(rect.x + r - c, rect.y + rect.height),
                c2: SvgPoint::new(rect.x, rect.y + rect.height - r + c),
                point: SvgPoint::new(rect.x, rect.y + rect.height - r),
            },
            SvgPathCommand::LineTo(SvgPoint::new(rect.x, rect.y + r)),
            SvgPathCommand::CubicTo {
                c1: SvgPoint::new(rect.x, rect.y + r - c),
                c2: SvgPoint::new(rect.x + r - c, rect.y),
                point: SvgPoint::new(rect.x + r, rect.y),
            },
            SvgPathCommand::ClosePath,
        ],
        SvgPathWriteCfg::default(),
    )
}

pub(super) fn circle_path(center: SvgPoint, radius: f32) -> Result<SvgPathData, SvgError> {
    let rect = SvgRect::new(
        center.x - radius,
        center.y - radius,
        radius * 2.0,
        radius * 2.0,
    );
    rounded_rect_path(rect, radius)
}

pub fn surface_gradient(
    id: &str,
    theme: &SvgTheme,
    state: SvgComponentState,
) -> SvgLinearGradientDef {
    SvgLinearGradientDef::new(id)
        .with_coords("0%", "0%", "100%", "100%")
        .with_stop(SvgGradientStop::new("0%", theme.surface_fill(state)))
        .with_stop(SvgGradientStop::new(
            "100%",
            theme.tokens.surface_alt.clone(),
        ))
}

pub fn outer_shadow_filter(id: &str, theme: &SvgTheme) -> SvgFilterDef {
    SvgFilterDef::new(id)
        .with_region("-30%", "-30%", "160%", "160%")
        .with_primitive(
            SvgFilterPrimitive::drop_shadow()
                .with_attr("dx", format_num(-theme.shadow_offset, 2))
                .with_attr("dy", format_num(-theme.shadow_offset, 2))
                .with_attr("stdDeviation", format_num(theme.shadow_blur, 2))
                .with_attr("flood-color", theme.tokens.shadow_light.clone())
                .with_attr("flood-opacity", "0.65"),
        )
        .with_primitive(
            SvgFilterPrimitive::drop_shadow()
                .with_attr("dx", format_num(theme.shadow_offset, 2))
                .with_attr("dy", format_num(theme.shadow_offset, 2))
                .with_attr("stdDeviation", format_num(theme.shadow_blur, 2))
                .with_attr("flood-color", theme.tokens.shadow_dark.clone())
                .with_attr("flood-opacity", "0.55"),
        )
}

pub(super) fn soft_blur_filter(id: &str, std_dev: f32) -> SvgFilterDef {
    SvgFilterDef::new(id)
        .with_region("-30%", "-30%", "160%", "160%")
        .with_primitive(
            SvgFilterPrimitive::gaussian_blur().with_attr("stdDeviation", format_num(std_dev, 2)),
        )
}

pub(super) fn surface_path(
    rect: SvgRect,
    radius: f32,
    theme: &SvgTheme,
    state: SvgComponentState,
    fill: &str,
    filter: Option<&str>,
) -> Result<SvgPathArtifact, SvgError> {
    let mut path = SvgPathArtifact::new(None, rounded_rect_path(rect, radius)?, true)
        .with_attr("fill", fill)
        .with_attr("stroke", theme.tokens.border.clone())
        .with_attr("stroke-width", format_num(theme.border_width, 2));
    if let Some(filter) = filter {
        path = path.with_attr("filter", filter.to_string());
    }
    if matches!(state, SvgComponentState::Focused) {
        path = path.with_attr("stroke", theme.accent_for_state(state));
    }
    Ok(path)
}

pub(super) fn icon_plus_paths(theme: &SvgTheme) -> Result<Vec<SvgDocumentNode>, SvgError> {
    let bar_h = SvgRect::new(7.0, 11.0, 10.0, 2.0);
    let bar_v = SvgRect::new(11.0, 7.0, 2.0, 10.0);
    let fill = theme.tokens.text.clone();
    Ok(vec![
        SvgDocumentNode::Path(
            SvgPathArtifact::new(None, rounded_rect_path(bar_h, 1.0)?, true)
                .with_attr("fill", fill.clone()),
        ),
        SvgDocumentNode::Path(
            SvgPathArtifact::new(None, rounded_rect_path(bar_v, 1.0)?, true)
                .with_attr("fill", fill),
        ),
    ])
}

pub(super) fn sparkline_node(
    frame: SvgRect,
    values: &[f32],
    theme: &SvgTheme,
) -> Result<SvgDocumentNode, SvgError> {
    let count = values.len().max(2);
    let mut points = Vec::new();
    for (index, value) in values.iter().copied().enumerate() {
        let x = frame.x + frame.width * index as f32 / (count as f32 - 1.0);
        let y = frame.y + frame.height * (1.0 - value.clamp(0.0, 1.0));
        points.push(SvgPoint::new(x, y));
    }
    let data = emit_cubic_path_data(&points, false, 0.5)?;
    Ok(SvgDocumentNode::Path(
        SvgPathArtifact::new(None, data, false)
            .with_attr("fill", "none")
            .with_attr("stroke", theme.tokens.accent.clone())
            .with_attr("stroke-width", "3")
            .with_attr("stroke-linecap", "round")
            .with_attr("stroke-linejoin", "round"),
    ))
}

pub fn reusable_symbols(theme: &SvgTheme) -> Result<Vec<SvgSymbolDef>, SvgError> {
    let plus = symbol_from_nodes(
        "icon-plus",
        &icon_plus_paths(theme)?,
        Some(SvgViewBox::new(0.0, 0.0, 24.0, 24.0)?),
        Some(SvgSize::new(24.0, 24.0)?),
    )?;

    let spark = {
        let points = [
            SvgPoint::new(2.0, 17.0),
            SvgPoint::new(8.0, 12.0),
            SvgPoint::new(12.0, 14.0),
            SvgPoint::new(19.0, 5.0),
            SvgPoint::new(22.0, 8.0),
        ];
        let data = serialize_path_commands(
            &[
                SvgPathCommand::MoveTo(points[0]),
                SvgPathCommand::LineTo(points[1]),
                SvgPathCommand::LineTo(points[2]),
                SvgPathCommand::LineTo(points[3]),
                SvgPathCommand::LineTo(points[4]),
            ],
            SvgPathWriteCfg::default(),
        )?;
        symbol_from_nodes(
            "icon-spark",
            &[SvgDocumentNode::Path(
                SvgPathArtifact::new(None, data, false)
                    .with_attr("fill", "none")
                    .with_attr("stroke", theme.tokens.accent.clone())
                    .with_attr("stroke-width", "2")
                    .with_attr("stroke-linecap", "round")
                    .with_attr("stroke-linejoin", "round"),
            )],
            Some(SvgViewBox::new(0.0, 0.0, 24.0, 24.0)?),
            Some(SvgSize::new(24.0, 24.0)?),
        )?
    };

    Ok(vec![plus, spark])
}

pub fn button_surface_gradient(
    id: &str,
    theme: &SvgTheme,
    state: SvgComponentState,
    width: f32,
    height: f32,
) -> SvgLinearGradientDef {
    let spec = theme.button_theme_spec(state, width, height);
    SvgLinearGradientDef::new(id)
        .with_coords("0%", "0%", "100%", "100%")
        .with_stop(SvgGradientStop::new("0%", spec.fill_start))
        .with_stop(SvgGradientStop::new("100%", spec.fill_end))
}

pub fn button_overlay_gradient(
    id: &str,
    theme: &SvgTheme,
    state: SvgComponentState,
    width: f32,
    height: f32,
) -> SvgLinearGradientDef {
    let spec = theme.button_theme_spec(state, width, height);
    SvgLinearGradientDef::new(id)
        .with_coords("0%", "0%", "0%", "100%")
        .with_stop(SvgGradientStop::new("0%", spec.overlay_start))
        .with_stop(SvgGradientStop::new("48%", spec.overlay_end.clone()))
        .with_stop(SvgGradientStop::new("100%", spec.overlay_end))
}

pub fn button_outer_shadow_filter(
    id: &str,
    theme: &SvgTheme,
    state: SvgComponentState,
    width: f32,
    height: f32,
) -> SvgFilterDef {
    let spec = theme.button_theme_spec(state, width, height);
    let mut filter = SvgFilterDef::new(id);
    if !spec.use_outer_shadow {
        return filter;
    }

    filter = filter.with_region("-30%", "-30%", "160%", "160%");
    if spec.shadow_light_opacity > 0.0 {
        filter = filter.with_primitive(
            SvgFilterPrimitive::drop_shadow()
                .with_attr("dx", format_num(-spec.shadow_offset, 2))
                .with_attr("dy", format_num(-spec.shadow_offset, 2))
                .with_attr("stdDeviation", format_num(spec.shadow_blur, 2))
                .with_attr("flood-color", theme.tokens.shadow_light.clone())
                .with_attr("flood-opacity", format_num(spec.shadow_light_opacity, 2)),
        );
    }
    if spec.shadow_dark_opacity > 0.0 {
        filter = filter.with_primitive(
            SvgFilterPrimitive::drop_shadow()
                .with_attr("dx", format_num(spec.shadow_offset, 2))
                .with_attr("dy", format_num(spec.shadow_offset, 2))
                .with_attr("stdDeviation", format_num(spec.shadow_blur, 2))
                .with_attr("flood-color", theme.tokens.shadow_dark.clone())
                .with_attr("flood-opacity", format_num(spec.shadow_dark_opacity, 2)),
        );
    }
    filter
}

pub fn button_surface_path(
    rect: SvgRect,
    theme: &SvgTheme,
    state: SvgComponentState,
    fill: &str,
    filter: Option<&str>,
) -> Result<SvgPathArtifact, SvgError> {
    let spec = theme.button_theme_spec(state, rect.width + 28.0, rect.height + 28.0);
    let mut path = SvgPathArtifact::new(None, rounded_rect_path(rect, spec.radius)?, true)
        .with_attr("fill", fill)
        .with_attr("stroke", spec.border)
        .with_attr("stroke-width", format_num(theme.border_width, 2));
    if let Some(filter) = filter {
        path = path.with_attr("filter", filter.to_string());
    }
    Ok(path)
}

pub fn button_overlay_path(
    rect: SvgRect,
    theme: &SvgTheme,
    state: SvgComponentState,
) -> Result<SvgPathArtifact, SvgError> {
    let spec = theme.button_theme_spec(state, rect.width + 28.0, rect.height + 28.0);
    Ok(
        SvgPathArtifact::new(None, rounded_rect_path(rect, spec.radius)?, true)
            .with_attr("fill", "url(#button-overlay)")
            .with_attr("pointer-events", "none"),
    )
}
