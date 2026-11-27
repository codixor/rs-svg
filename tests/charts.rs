use std::{fs, path::PathBuf};

use rs_svg::{
    SvgBarChartLayout, SvgBarChartPreset, SvgChartLegendLayout, SvgDocumentWriteCfg,
    SvgDonutChartPreset, SvgHeatmapChartPreset, SvgLineChartPreset, SvgPolarChartPreset,
    SvgRadarChartPreset, SvgScatterChartPreset, SvgScatterPoint, lower_document,
};

fn golden_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("golden")
        .join(name)
}

fn assert_golden(name: &str, actual: &str) {
    let path = golden_path(name);
    if std::env::var_os("UPDATE_GOLDENS").is_some() {
        fs::create_dir_all(path.parent().expect("golden parent should exist"))
            .expect("golden directory should build");
        fs::write(&path, actual).expect("golden should write");
    }
    let expected = fs::read_to_string(&path).expect("golden should exist");
    assert_eq!(actual, expected, "golden mismatch for {name}");
}

fn lower_markup(document: &rs_svg::SvgDocument) -> String {
    lower_document(document, SvgDocumentWriteCfg::default())
        .expect("chart should lower")
        .markup
}

#[test]
fn horizontal_bar_chart_lowers_with_category_labels_and_values() {
    let chart = SvgBarChartPreset {
        layout: SvgBarChartLayout::Horizontal,
        ..SvgBarChartPreset::default()
    };

    let document = chart.to_document().expect("bar chart should build");
    let markup = lower_markup(&document);
    assert!(markup.starts_with("<svg "));
    assert!(markup.contains("data-svg-surface=\"chart\""));
    assert!(markup.contains("Alpha"));
    assert!(markup.contains("81%"));
}

#[test]
fn donut_chart_supports_bottom_legend_layout() {
    let chart = SvgDonutChartPreset {
        legend_layout: SvgChartLegendLayout::Bottom,
        ..SvgDonutChartPreset::default()
    };

    let document = chart.to_document().expect("donut chart should build");
    let markup = lower_markup(&document);
    assert!(markup.contains("Mix"));
    assert!(markup.contains('A'));
    assert!(markup.contains("42%"));
}

#[test]
fn scatter_chart_lowers_labels_and_axis_captions() {
    let chart = SvgScatterChartPreset {
        points: vec![
            SvgScatterPoint::new(14.0, 28.0).with_label("Seed"),
            SvgScatterPoint::new(42.0, 66.0).with_label("Grow"),
            SvgScatterPoint::new(78.0, 84.0).with_label("Scale"),
        ],
        x_label: Some("Reach".into()),
        y_label: Some("Value".into()),
        ..SvgScatterChartPreset::default()
    };

    let markup = lower_markup(&chart.to_document().expect("scatter chart should build"));
    assert!(markup.contains("Seed"));
    assert!(markup.contains("Scale"));
    assert!(markup.contains("Reach"));
    assert!(markup.contains("Value"));
}

#[test]
fn heatmap_chart_lowers_grid_labels_and_cell_values() {
    let chart = SvgHeatmapChartPreset {
        row_labels: vec!["API".into(), "Cache".into()],
        column_labels: vec!["Mon".into(), "Tue".into(), "Wed".into()],
        values: vec![vec![0.12, 0.44, 0.91], vec![0.63, 0.28, 0.57]],
        ..SvgHeatmapChartPreset::default()
    };

    let markup = lower_markup(&chart.to_document().expect("heatmap chart should build"));
    assert!(markup.contains("API"));
    assert!(markup.contains("Wed"));
    assert!(markup.contains(">91<"));
    assert!(markup.contains(">57<"));
}

#[test]
fn heatmap_chart_rejects_shape_mismatch() {
    let chart = SvgHeatmapChartPreset {
        row_labels: vec!["API".into(), "Cache".into()],
        column_labels: vec!["Mon".into(), "Tue".into()],
        values: vec![vec![0.1], vec![0.2, 0.3]],
        ..SvgHeatmapChartPreset::default()
    };

    assert!(chart.to_document().is_err());
}

#[test]
fn chart_golden_variants_match() {
    let fixtures = [
        (
            "charts/line_default.svg",
            lower_markup(
                &SvgLineChartPreset::default()
                    .to_document()
                    .expect("line chart should build"),
            ),
        ),
        (
            "charts/bar_horizontal.svg",
            lower_markup(
                &SvgBarChartPreset {
                    layout: SvgBarChartLayout::Horizontal,
                    ..SvgBarChartPreset::default()
                }
                .to_document()
                .expect("bar chart should build"),
            ),
        ),
        (
            "charts/donut_bottom.svg",
            lower_markup(
                &SvgDonutChartPreset {
                    legend_layout: SvgChartLegendLayout::Bottom,
                    ..SvgDonutChartPreset::default()
                }
                .to_document()
                .expect("donut chart should build"),
            ),
        ),
        (
            "charts/radar_default.svg",
            lower_markup(
                &SvgRadarChartPreset::default()
                    .to_document()
                    .expect("radar chart should build"),
            ),
        ),
        (
            "charts/polar_default.svg",
            lower_markup(
                &SvgPolarChartPreset::default()
                    .to_document()
                    .expect("polar chart should build"),
            ),
        ),
        (
            "charts/scatter_growth.svg",
            lower_markup(
                &SvgScatterChartPreset {
                    points: vec![
                        SvgScatterPoint::new(14.0, 28.0).with_label("Seed"),
                        SvgScatterPoint::new(42.0, 66.0).with_label("Grow"),
                        SvgScatterPoint::new(78.0, 84.0).with_label("Scale"),
                    ],
                    x_label: Some("Reach".into()),
                    y_label: Some("Value".into()),
                    ..SvgScatterChartPreset::default()
                }
                .to_document()
                .expect("scatter chart should build"),
            ),
        ),
        (
            "charts/heatmap_ops.svg",
            lower_markup(
                &SvgHeatmapChartPreset {
                    row_labels: vec!["API".into(), "Cache".into()],
                    column_labels: vec!["Mon".into(), "Tue".into(), "Wed".into()],
                    values: vec![vec![0.12, 0.44, 0.91], vec![0.63, 0.28, 0.57]],
                    ..SvgHeatmapChartPreset::default()
                }
                .to_document()
                .expect("heatmap chart should build"),
            ),
        ),
    ];

    for (path, markup) in fixtures {
        assert_golden(path, &markup);
    }
}
