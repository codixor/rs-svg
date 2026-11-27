use super::badge::SvgBadgePreset;
use super::card::SvgCardPreset;
use super::core::*;
use super::helpers::*;
use crate::{SvgComponentState, SvgTheme};
use crate::{SvgDocument, SvgDocumentNode, SvgError, SvgTextNode};

#[derive(Clone, Debug, PartialEq)]
pub struct SvgDashboardWidgetPreset {
    pub title: String,
    pub value: String,
    pub delta: String,
    pub points: Vec<f32>,
    pub theme: SvgTheme,
    pub width: f32,
    pub height: f32,
}

impl Default for SvgDashboardWidgetPreset {
    fn default() -> Self {
        Self {
            title: "MRR".to_string(),
            value: "$128.4k".to_string(),
            delta: "+8.4%".to_string(),
            points: vec![0.25, 0.42, 0.36, 0.58, 0.52, 0.74, 0.82],
            theme: SvgTheme::glass(),
            width: 340.0,
            height: 220.0,
        }
    }
}

impl SvgDashboardWidgetPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let mut doc = SvgCardPreset {
            title: self.title.clone(),
            body: String::new(),
            theme: self.theme.clone(),
            width: self.width,
            height: self.height,
            ..Default::default()
        }
        .to_document()?;
        let spark = sparkline_node(
            SvgRect::new(28.0, self.height - 90.0, self.width - 56.0, 58.0),
            &self.points,
            &self.theme,
        )?;
        doc.nodes.push(SvgDocumentNode::Text(
            SvgTextNode::new(40.0, 108.0, self.value.clone()).with_style(
                SvgTextMetrics::heading(&self.theme)
                    .to_style()
                    .with_attr("font-size", "34"),
            ),
        ));
        doc.nodes.push(
            SvgBadgePreset {
                text: self.delta.clone(),
                theme: self.theme.clone(),
                state: SvgComponentState::Selected,
                width: 92.0,
                height: 28.0,
            }
            .to_node()
            .map(|n| translated_node(n, self.width - 122.0, 88.0))?,
        );
        doc.nodes.push(spark);
        Ok(doc)
    }
}
