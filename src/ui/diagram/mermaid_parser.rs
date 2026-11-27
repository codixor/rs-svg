use std::collections::HashMap;

use crate::{SvgError, SvgTheme};

use super::model::{
    SvgDiagramCluster, SvgDiagramClusterClass, SvgDiagramClusterStyle, SvgDiagramEdge,
    SvgDiagramEdgeClass, SvgDiagramEdgeKind, SvgDiagramEdgeLabel, SvgDiagramEdgeStyle,
    SvgDiagramLayout, SvgDiagramLayoutDirection, SvgDiagramNode, SvgDiagramNodeClass,
    SvgDiagramNodeKind, SvgDiagramNodeStyle, SvgDiagramPreset, SvgDiagramStyleSheet,
};

#[derive(Clone, Debug, PartialEq)]
pub struct SvgMermaidParserCfg {
    pub theme: SvgTheme,
    pub width: f32,
    pub height: f32,
}

impl SvgMermaidParserCfg {
    #[must_use]
    pub fn new() -> Self {
        Self {
            theme: SvgTheme::flatish(),
            width: 760.0,
            height: 280.0,
        }
    }

    #[must_use]
    pub fn with_theme(mut self, theme: SvgTheme) -> Self {
        self.theme = theme;
        self
    }

    #[must_use]
    pub fn with_size(mut self, width: f32, height: f32) -> Self {
        self.width = width;
        self.height = height;
        self
    }
}

impl Default for SvgMermaidParserCfg {
    fn default() -> Self {
        Self::new()
    }
}

pub fn parse_mermaid_flowchart(
    source: &str,
    cfg: SvgMermaidParserCfg,
) -> Result<SvgDiagramPreset, SvgError> {
    let mut state = MermaidFlowchartState::new(cfg);
    let mut saw_header = false;

    for raw_line in source.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with("%%") {
            continue;
        }

        if !saw_header {
            state.set_direction(parse_header_direction(line)?)?;
            saw_header = true;
            continue;
        }

        state.parse_line(line)?;
    }

    if !saw_header {
        return Err(SvgError::InvalidMermaid("missing flowchart header"));
    }

    state.finish()
}

struct MermaidFlowchartState {
    cfg: SvgMermaidParserCfg,
    direction: SvgDiagramLayoutDirection,
    nodes: Vec<SvgDiagramNode>,
    node_indices: HashMap<String, usize>,
    edges: Vec<SvgDiagramEdge>,
    clusters: Vec<ClusterDraft>,
    cluster_indices: HashMap<String, usize>,
    open_cluster: Option<usize>,
    style_sheet: SvgDiagramStyleSheet,
    pending_class_assignments: Vec<(Vec<String>, String)>,
    pending_link_styles: Vec<(Vec<usize>, SvgDiagramEdgeStyle)>,
}

impl MermaidFlowchartState {
    fn new(cfg: SvgMermaidParserCfg) -> Self {
        Self {
            cfg,
            direction: SvgDiagramLayoutDirection::LeftToRight,
            nodes: Vec::new(),
            node_indices: HashMap::new(),
            edges: Vec::new(),
            clusters: Vec::new(),
            cluster_indices: HashMap::new(),
            open_cluster: None,
            style_sheet: SvgDiagramStyleSheet::default(),
            pending_class_assignments: Vec::new(),
            pending_link_styles: Vec::new(),
        }
    }

    fn set_direction(&mut self, direction: SvgDiagramLayoutDirection) -> Result<(), SvgError> {
        self.direction = direction;
        Ok(())
    }

    fn parse_line(&mut self, line: &str) -> Result<(), SvgError> {
        if let Some(rest) = line.strip_prefix("subgraph ") {
            return self.open_subgraph(rest);
        }
        if line == "end" {
            return self.close_subgraph();
        }
        if line.starts_with("direction ") {
            return Ok(());
        }
        if let Some(rest) = line.strip_prefix("classDef ") {
            return self.parse_class_def(rest);
        }
        if let Some(rest) = line.strip_prefix("class ") {
            return self.parse_class_assignment(rest);
        }
        if let Some(rest) = line.strip_prefix("linkStyle ") {
            return self.parse_link_style(rest);
        }
        if let Some((left, right, label, kind)) = parse_edge_statement(line)? {
            let from = self.resolve_node(left)?;
            let to = self.resolve_node(right)?;
            self.attach_open_cluster_node(from);
            self.attach_open_cluster_node(to);
            let mut edge = SvgDiagramEdge {
                from,
                to,
                label: None,
                kind,
                class_name: None,
            };
            if let Some(label) = label {
                edge.label = Some(SvgDiagramEdgeLabel::new(label));
            }
            self.edges.push(edge);
            return Ok(());
        }

        let node = parse_node_spec(line)?;
        let index = self.resolve_node(node)?;
        self.attach_open_cluster_node(index);
        Ok(())
    }

    fn open_subgraph(&mut self, rest: &str) -> Result<(), SvgError> {
        if self.open_cluster.is_some() {
            return Err(SvgError::UnsupportedMermaid("nested subgraphs"));
        }
        let cluster = parse_subgraph_header(rest)?;
        let index = self.clusters.len();
        self.cluster_indices.insert(cluster.id.clone(), index);
        self.clusters.push(cluster);
        self.open_cluster = Some(index);
        Ok(())
    }

    fn close_subgraph(&mut self) -> Result<(), SvgError> {
        if self.open_cluster.take().is_some() {
            Ok(())
        } else {
            Err(SvgError::InvalidMermaid("unexpected subgraph terminator"))
        }
    }

    fn parse_class_def(&mut self, rest: &str) -> Result<(), SvgError> {
        let Some((name, spec)) = split_once_whitespace(rest) else {
            return Err(SvgError::InvalidMermaid(
                "classDef requires a name and style",
            ));
        };
        let name = trim_statement(name);
        if name.is_empty() {
            return Err(SvgError::InvalidMermaid("classDef name"));
        }
        let (node_style, cluster_style) = parse_class_styles(spec);
        upsert_node_class(
            &mut self.style_sheet,
            SvgDiagramNodeClass::new(name, node_style),
        );
        upsert_cluster_class(
            &mut self.style_sheet,
            SvgDiagramClusterClass::new(name, cluster_style),
        );
        Ok(())
    }

    fn parse_class_assignment(&mut self, rest: &str) -> Result<(), SvgError> {
        let Some((targets, class_name)) = split_once_whitespace(rest) else {
            return Err(SvgError::InvalidMermaid(
                "class statement requires targets and class",
            ));
        };
        let class_name = trim_statement(class_name);
        if class_name.is_empty() {
            return Err(SvgError::InvalidMermaid("class name"));
        }
        let ids = targets
            .split(',')
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(ToOwned::to_owned)
            .collect::<Vec<_>>();
        if ids.is_empty() {
            return Err(SvgError::InvalidMermaid("class targets"));
        }
        self.pending_class_assignments
            .push((ids, class_name.to_string()));
        Ok(())
    }

    fn parse_link_style(&mut self, rest: &str) -> Result<(), SvgError> {
        let Some((targets, spec)) = split_once_whitespace(rest) else {
            return Err(SvgError::InvalidMermaid(
                "linkStyle requires targets and style",
            ));
        };
        let indices = targets
            .split(',')
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(|value| {
                value
                    .parse::<usize>()
                    .map_err(|_| SvgError::InvalidMermaid("linkStyle index"))
            })
            .collect::<Result<Vec<_>, _>>()?;
        if indices.is_empty() {
            return Err(SvgError::InvalidMermaid("linkStyle targets"));
        }
        self.pending_link_styles
            .push((indices, parse_edge_style(spec)));
        Ok(())
    }

    fn resolve_node(&mut self, spec: MermaidNodeSpec) -> Result<usize, SvgError> {
        if let Some(index) = self.node_indices.get(spec.id.as_str()).copied() {
            let node = self
                .nodes
                .get_mut(index)
                .ok_or(SvgError::InvalidMermaid("node index"))?;
            let should_upgrade = node.label == spec.id
                || (node.kind == SvgDiagramNodeKind::Process
                    && spec.kind != SvgDiagramNodeKind::Process);
            if should_upgrade {
                let (width, height) = node_size(&spec.label, spec.kind);
                node.label = spec.label;
                node.kind = spec.kind;
                node.width = width;
                node.height = height;
            }
            return Ok(index);
        }

        let (width, height) = node_size(&spec.label, spec.kind);
        let index = self.nodes.len();
        self.node_indices.insert(spec.id.clone(), index);
        self.nodes.push(SvgDiagramNode {
            label: spec.label,
            x: 0.0,
            y: 0.0,
            width,
            height,
            kind: spec.kind,
            class_name: None,
        });
        Ok(index)
    }

    fn attach_open_cluster_node(&mut self, node_index: usize) {
        let Some(cluster_index) = self.open_cluster else {
            return;
        };
        if let Some(cluster) = self.clusters.get_mut(cluster_index)
            && !cluster.nodes.contains(&node_index)
        {
            cluster.nodes.push(node_index);
        }
    }

    fn finish(mut self) -> Result<SvgDiagramPreset, SvgError> {
        if self.open_cluster.is_some() {
            return Err(SvgError::InvalidMermaid("unterminated subgraph"));
        }

        for (targets, class_name) in self.pending_class_assignments {
            for target in targets {
                if let Some(&node_index) = self.node_indices.get(target.as_str()) {
                    if let Some(node) = self.nodes.get_mut(node_index) {
                        node.class_name = Some(class_name.clone());
                        continue;
                    }
                }
                if let Some(&cluster_index) = self.cluster_indices.get(target.as_str()) {
                    if let Some(cluster) = self.clusters.get_mut(cluster_index) {
                        cluster.class_name = Some(class_name.clone());
                        continue;
                    }
                }
                return Err(SvgError::InvalidMermaid("class target"));
            }
        }

        for (style_index, (targets, style)) in self.pending_link_styles.into_iter().enumerate() {
            let class_name = format!("mermaid_link_style_{style_index}");
            self.style_sheet
                .edge_classes
                .push(SvgDiagramEdgeClass::new(class_name.clone(), style));
            for target in targets {
                let edge = self
                    .edges
                    .get_mut(target)
                    .ok_or(SvgError::InvalidMermaid("linkStyle target"))?;
                edge.class_name = Some(class_name.clone());
            }
        }

        let clusters = self
            .clusters
            .into_iter()
            .map(ClusterDraft::into_cluster)
            .collect::<Vec<_>>();
        Ok(SvgDiagramPreset {
            nodes: self.nodes,
            edges: self.edges,
            clusters,
            style_sheet: self.style_sheet,
            layout: SvgDiagramLayout::default().with_direction(self.direction),
            theme: self.cfg.theme,
            width: self.cfg.width,
            height: self.cfg.height,
        })
    }
}

#[derive(Clone, Debug)]
struct ClusterDraft {
    id: String,
    label: String,
    nodes: Vec<usize>,
    class_name: Option<String>,
}

impl ClusterDraft {
    fn into_cluster(self) -> SvgDiagramCluster {
        let mut cluster = SvgDiagramCluster::new(self.label, self.nodes);
        if let Some(class_name) = self.class_name {
            cluster = cluster.with_class(class_name);
        }
        cluster
    }
}

#[derive(Clone, Debug)]
struct MermaidNodeSpec {
    id: String,
    label: String,
    kind: SvgDiagramNodeKind,
}

fn parse_header_direction(line: &str) -> Result<SvgDiagramLayoutDirection, SvgError> {
    let Some((kind, rest)) = split_once_whitespace(line) else {
        return Err(SvgError::InvalidMermaid("missing flowchart direction"));
    };
    if kind != "flowchart" && kind != "graph" {
        return Err(SvgError::InvalidMermaid("expected flowchart header"));
    }
    match trim_statement(rest) {
        "LR" => Ok(SvgDiagramLayoutDirection::LeftToRight),
        "TD" | "TB" => Ok(SvgDiagramLayoutDirection::TopToBottom),
        "RL" | "BT" => Err(SvgError::UnsupportedMermaid("flowchart direction")),
        _ => Err(SvgError::InvalidMermaid("flowchart direction")),
    }
}

fn parse_subgraph_header(rest: &str) -> Result<ClusterDraft, SvgError> {
    let rest = trim_statement(rest);
    if rest.is_empty() {
        return Err(SvgError::InvalidMermaid("subgraph label"));
    }
    let spec = parse_node_spec(rest).unwrap_or_else(|_| MermaidNodeSpec {
        id: sanitize_identifier(rest),
        label: trim_label(rest),
        kind: SvgDiagramNodeKind::Process,
    });
    Ok(ClusterDraft {
        id: spec.id,
        label: spec.label,
        nodes: Vec::new(),
        class_name: None,
    })
}

type ParsedEdgeStatement = (
    MermaidNodeSpec,
    MermaidNodeSpec,
    Option<String>,
    SvgDiagramEdgeKind,
);

fn parse_edge_statement(line: &str) -> Result<Option<ParsedEdgeStatement>, SvgError> {
    let Some((left, rest, kind)) = find_edge_operator(line) else {
        return Ok(None);
    };
    let left = parse_node_spec(left)?;
    let (label, right_source) = parse_edge_label(rest)?;
    let right = parse_node_spec(right_source)?;
    Ok(Some((left, right, label, kind)))
}

fn find_edge_operator(line: &str) -> Option<(&str, &str, SvgDiagramEdgeKind)> {
    for marker in ["-->", "---"] {
        if let Some(index) = line.find(marker) {
            let left = line[..index].trim();
            let right = line[index + marker.len()..].trim();
            if !left.is_empty() && !right.is_empty() {
                return Some((left, right, SvgDiagramEdgeKind::Straight));
            }
        }
    }
    None
}

fn parse_edge_label(rest: &str) -> Result<(Option<String>, &str), SvgError> {
    if let Some(stripped) = rest.strip_prefix('|') {
        let Some(end) = stripped.find('|') else {
            return Err(SvgError::InvalidMermaid("edge label"));
        };
        let label = stripped[..end].trim();
        let right = stripped[end + 1..].trim();
        if right.is_empty() {
            return Err(SvgError::InvalidMermaid("edge target"));
        }
        return Ok((Some(label.to_string()), right));
    }
    Ok((None, rest))
}

fn parse_node_spec(source: &str) -> Result<MermaidNodeSpec, SvgError> {
    let source = trim_statement(source);
    if source.is_empty() {
        return Err(SvgError::InvalidMermaid("node token"));
    }
    let split = source.find(['[', '(', '{', '/']).unwrap_or(source.len());
    let id = source[..split].trim();
    if id.is_empty() {
        return Err(SvgError::InvalidMermaid("node id"));
    }
    let suffix = source[split..].trim();
    if suffix.is_empty() {
        return Ok(MermaidNodeSpec {
            id: id.to_string(),
            label: id.to_string(),
            kind: SvgDiagramNodeKind::Process,
        });
    }

    let (kind, label) = if suffix.starts_with("([") && suffix.ends_with("])") {
        (SvgDiagramNodeKind::StartEnd, &suffix[2..suffix.len() - 2])
    } else if suffix.starts_with("((") && suffix.ends_with("))") {
        (
            SvgDiagramNodeKind::DoubleCircle,
            &suffix[2..suffix.len() - 2],
        )
    } else if suffix.starts_with("[[") && suffix.ends_with("]]") {
        (SvgDiagramNodeKind::Subroutine, &suffix[2..suffix.len() - 2])
    } else if suffix.starts_with('{') && suffix.ends_with('}') {
        (SvgDiagramNodeKind::Decision, &suffix[1..suffix.len() - 1])
    } else if suffix.starts_with("[(") && suffix.ends_with(")]") {
        (SvgDiagramNodeKind::Database, &suffix[2..suffix.len() - 2])
    } else if suffix.starts_with("[/") && suffix.ends_with("/]") {
        (
            SvgDiagramNodeKind::Parallelogram,
            &suffix[2..suffix.len() - 2],
        )
    } else if suffix.starts_with("[\\") && suffix.ends_with("\\]") {
        (SvgDiagramNodeKind::Trapezoid, &suffix[2..suffix.len() - 2])
    } else if suffix.starts_with('[') && suffix.ends_with(']') {
        (SvgDiagramNodeKind::Process, &suffix[1..suffix.len() - 1])
    } else {
        return Err(SvgError::UnsupportedMermaid("node shape"));
    };

    Ok(MermaidNodeSpec {
        id: id.to_string(),
        label: trim_label(label),
        kind,
    })
}

fn parse_class_styles(spec: &str) -> (SvgDiagramNodeStyle, SvgDiagramClusterStyle) {
    let mut node_style = SvgDiagramNodeStyle::default();
    let mut cluster_style = SvgDiagramClusterStyle::default();
    for (key, value) in parse_style_pairs(spec) {
        match key.as_str() {
            "fill" => {
                node_style = node_style.with_fill(value.clone());
                cluster_style = cluster_style.with_fill(value);
            }
            "stroke" => {
                node_style = node_style.with_stroke(value.clone());
                cluster_style = cluster_style.with_stroke(value);
            }
            "stroke-width" => {
                if let Some(width) = parse_number(&value) {
                    node_style = node_style.with_stroke_width(width);
                    cluster_style = cluster_style.with_stroke_width(width);
                }
            }
            "stroke-dasharray" => {
                node_style = node_style.with_stroke_dasharray(value.clone());
                cluster_style = cluster_style.with_stroke_dasharray(value);
            }
            "color" => {
                node_style = node_style.with_text_fill(value.clone());
                cluster_style = cluster_style.with_label_fill(value);
            }
            "fill-opacity" => {
                if let Some(opacity) = parse_number(&value) {
                    node_style = node_style.with_fill_opacity(opacity);
                    cluster_style = cluster_style.with_fill_opacity(opacity);
                }
            }
            "font-weight" => {
                if let Ok(weight) = value.parse::<u16>() {
                    node_style = node_style.with_text_weight(weight);
                    cluster_style = cluster_style.with_label_weight(weight);
                }
            }
            _ => {}
        }
    }
    (node_style, cluster_style)
}

fn parse_edge_style(spec: &str) -> SvgDiagramEdgeStyle {
    let mut edge_style = SvgDiagramEdgeStyle::default();
    for (key, value) in parse_style_pairs(spec) {
        match key.as_str() {
            "stroke" => edge_style = edge_style.with_stroke(value),
            "stroke-width" => {
                if let Some(width) = parse_number(&value) {
                    edge_style = edge_style.with_stroke_width(width);
                }
            }
            "stroke-dasharray" => edge_style = edge_style.with_stroke_dasharray(value),
            "color" => edge_style = edge_style.with_label_fill(value),
            "font-weight" => {
                if let Ok(weight) = value.parse::<u16>() {
                    edge_style = edge_style.with_label_weight(weight);
                }
            }
            _ => {}
        }
    }
    edge_style
}

fn parse_style_pairs(spec: &str) -> Vec<(String, String)> {
    trim_statement(spec)
        .split(',')
        .map(str::trim)
        .filter(|entry| !entry.is_empty())
        .filter_map(|entry| {
            let (key, value) = entry.split_once(':')?;
            Some((key.trim().to_string(), trim_label(value)))
        })
        .collect()
}

fn trim_statement(value: &str) -> &str {
    value.trim().trim_end_matches(';').trim()
}

fn trim_label(value: &str) -> String {
    value
        .trim()
        .trim_matches('"')
        .trim_matches('\'')
        .to_string()
}

fn split_once_whitespace(value: &str) -> Option<(&str, &str)> {
    let split = value.find(char::is_whitespace)?;
    Some((&value[..split], value[split..].trim()))
}

fn sanitize_identifier(value: &str) -> String {
    let sanitized = value
        .chars()
        .map(|ch| if ch.is_ascii_alphanumeric() { ch } else { '_' })
        .collect::<String>()
        .trim_matches('_')
        .to_string();
    if sanitized.is_empty() {
        "subgraph".into()
    } else {
        sanitized
    }
}

fn parse_number(value: &str) -> Option<f32> {
    value.trim().trim_end_matches("px").parse::<f32>().ok()
}

fn node_size(label: &str, kind: SvgDiagramNodeKind) -> (f32, f32) {
    let text_width = (label.chars().count() as f32 * 7.4).clamp(54.0, 180.0);
    match kind {
        SvgDiagramNodeKind::Decision => (text_width + 52.0, 72.0),
        SvgDiagramNodeKind::Subroutine => (text_width + 56.0, 52.0),
        SvgDiagramNodeKind::Database => (text_width + 54.0, 60.0),
        SvgDiagramNodeKind::Circle | SvgDiagramNodeKind::DoubleCircle => {
            let diameter = (text_width + 32.0).clamp(78.0, 108.0);
            (diameter, diameter)
        }
        SvgDiagramNodeKind::Parallelogram | SvgDiagramNodeKind::Trapezoid => {
            (text_width + 58.0, 56.0)
        }
        SvgDiagramNodeKind::StartEnd => (text_width + 48.0, 46.0),
        SvgDiagramNodeKind::Hexagon => (text_width + 54.0, 50.0),
        SvgDiagramNodeKind::Process => (text_width + 44.0, 46.0),
    }
}

fn upsert_node_class(style_sheet: &mut SvgDiagramStyleSheet, class: SvgDiagramNodeClass) {
    if let Some(existing) = style_sheet
        .node_classes
        .iter_mut()
        .find(|existing| existing.name == class.name)
    {
        *existing = class;
    } else {
        style_sheet.node_classes.push(class);
    }
}

fn upsert_cluster_class(style_sheet: &mut SvgDiagramStyleSheet, class: SvgDiagramClusterClass) {
    if let Some(existing) = style_sheet
        .cluster_classes
        .iter_mut()
        .find(|existing| existing.name == class.name)
    {
        *existing = class;
    } else {
        style_sheet.cluster_classes.push(class);
    }
}
