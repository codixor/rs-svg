use super::core::*;
use crate::SvgTheme;
use crate::{
    SvgDocument, SvgDocumentNode, SvgError, SvgGroupNode, SvgPathArtifact, SvgPathCommand,
    SvgPathWriteCfg, SvgPoint, serialize_path_commands,
};

#[derive(Clone, Debug, PartialEq)]
pub struct SvgMapPreset {
    pub regions: Vec<Vec<SvgPoint>>,
    pub theme: SvgTheme,
    pub width: f32,
    pub height: f32,
}
impl Default for SvgMapPreset {
    fn default() -> Self {
        Self {
            regions: vec![
                vec![
                    SvgPoint::new(30.0, 30.0),
                    SvgPoint::new(140.0, 40.0),
                    SvgPoint::new(132.0, 122.0),
                    SvgPoint::new(38.0, 114.0),
                ],
                vec![
                    SvgPoint::new(154.0, 52.0),
                    SvgPoint::new(266.0, 38.0),
                    SvgPoint::new(292.0, 126.0),
                    SvgPoint::new(176.0, 146.0),
                ],
            ],
            theme: SvgTheme::flatish(),
            width: 320.0,
            height: 220.0,
        }
    }
}
impl SvgMapPreset {
    pub fn to_document(&self) -> Result<SvgDocument, SvgError> {
        let mut group = SvgGroupNode::new(Vec::new());
        for (index, region) in self.regions.iter().enumerate() {
            let commands = region
                .iter()
                .enumerate()
                .map(|(i, p)| {
                    if i == 0 {
                        SvgPathCommand::MoveTo(*p)
                    } else {
                        SvgPathCommand::LineTo(*p)
                    }
                })
                .chain(std::iter::once(SvgPathCommand::ClosePath))
                .collect::<Vec<_>>();
            let data = serialize_path_commands(&commands, SvgPathWriteCfg::default())?;
            let color = if index % 2 == 0 {
                self.theme.tokens.accent.clone()
            } else {
                self.theme.tokens.accent_alt.clone()
            };
            group.children.push(SvgDocumentNode::Path(
                SvgPathArtifact::new(None, data, true)
                    .with_attr("fill", color)
                    .with_attr("opacity", "0.88")
                    .with_attr("stroke", "#ffffff")
                    .with_attr("stroke-width", "2"),
            ));
        }
        Ok(SvgComponentScene::new(self.width, self.height)?
            .with_node(SvgDocumentNode::Group(group))
            .to_document())
    }
}
