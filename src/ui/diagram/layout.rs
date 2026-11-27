use std::cmp::Ordering;

use crate::SvgError;

use super::model::{SvgDiagramLayoutDirection, SvgDiagramNode, SvgDiagramPreset};

impl SvgDiagramPreset {
    pub fn layouted_nodes(&self) -> Result<Vec<SvgDiagramNode>, SvgError> {
        layout_nodes(self)
    }
}

pub(super) fn layout_nodes(preset: &SvgDiagramPreset) -> Result<Vec<SvgDiagramNode>, SvgError> {
    validate_edges(preset)?;
    if !preset.layout.auto || preset.nodes.is_empty() {
        return Ok(preset.nodes.clone());
    }

    let ranks = compute_ranks(preset);
    let rank_count = ranks.iter().copied().max().map_or(0, |rank| rank + 1);
    let mut rank_buckets = vec![Vec::new(); rank_count];
    for (index, rank) in ranks.into_iter().enumerate() {
        rank_buckets[rank].push(index);
    }

    for bucket in &mut rank_buckets {
        bucket.sort_by(|left, right| cross_axis_cmp(*left, *right, &preset.nodes, preset));
    }

    let mut nodes = preset.nodes.clone();
    match preset.layout.direction {
        SvgDiagramLayoutDirection::LeftToRight => {
            layout_left_to_right(&mut nodes, &rank_buckets, preset);
        }
        SvgDiagramLayoutDirection::TopToBottom => {
            layout_top_to_bottom(&mut nodes, &rank_buckets, preset);
        }
    }

    Ok(nodes)
}

fn validate_edges(preset: &SvgDiagramPreset) -> Result<(), SvgError> {
    if preset
        .edges
        .iter()
        .any(|edge| edge.from >= preset.nodes.len() || edge.to >= preset.nodes.len())
    {
        return Err(SvgError::InvalidPreset("diagram"));
    }
    if preset.clusters.iter().any(|cluster| {
        cluster.nodes.is_empty()
            || cluster
                .nodes
                .iter()
                .any(|index| *index >= preset.nodes.len())
    }) {
        return Err(SvgError::InvalidPreset("diagram"));
    }
    Ok(())
}

fn compute_ranks(preset: &SvgDiagramPreset) -> Vec<usize> {
    let node_count = preset.nodes.len();
    let mut indegree = vec![0usize; node_count];
    let mut incoming = vec![Vec::new(); node_count];
    let mut outgoing = vec![Vec::new(); node_count];

    for edge in &preset.edges {
        indegree[edge.to] += 1;
        incoming[edge.to].push(edge.from);
        outgoing[edge.from].push(edge.to);
    }

    let mut queue = Vec::new();
    for (index, degree) in indegree.iter().enumerate() {
        if *degree == 0 {
            queue.push(index);
        }
    }
    sort_primary(&mut queue, &preset.nodes, preset.layout.direction);

    let mut processed = vec![false; node_count];
    let mut rank = vec![0usize; node_count];
    let mut processed_count = 0usize;

    while processed_count < node_count {
        while let Some(index) = pop_next(&mut queue) {
            if processed[index] {
                continue;
            }
            processed[index] = true;
            processed_count += 1;
            for &target in &outgoing[index] {
                if processed[target] {
                    continue;
                }
                rank[target] = rank[target].max(rank[index] + 1);
                indegree[target] = indegree[target].saturating_sub(1);
                if indegree[target] == 0 {
                    queue.push(target);
                }
            }
            sort_primary(&mut queue, &preset.nodes, preset.layout.direction);
        }

        if processed_count == node_count {
            break;
        }

        let mut remaining = (0..node_count)
            .filter(|index| !processed[*index])
            .collect::<Vec<_>>();
        sort_primary(&mut remaining, &preset.nodes, preset.layout.direction);
        let Some(next) = remaining.first().copied() else {
            break;
        };
        rank[next] = rank[next].max(
            incoming[next]
                .iter()
                .filter(|source| processed[**source])
                .map(|source| rank[*source] + 1)
                .max()
                .unwrap_or(0),
        );
        queue.push(next);
    }

    rank
}

fn pop_next(queue: &mut Vec<usize>) -> Option<usize> {
    if queue.is_empty() {
        None
    } else {
        Some(queue.remove(0))
    }
}

fn sort_primary(
    queue: &mut [usize],
    nodes: &[SvgDiagramNode],
    direction: SvgDiagramLayoutDirection,
) {
    queue.sort_by(|left, right| primary_axis_cmp(*left, *right, nodes, direction));
}

fn primary_axis_cmp(
    left: usize,
    right: usize,
    nodes: &[SvgDiagramNode],
    direction: SvgDiagramLayoutDirection,
) -> Ordering {
    let left_node = &nodes[left];
    let right_node = &nodes[right];
    match direction {
        SvgDiagramLayoutDirection::LeftToRight => left_node
            .x
            .total_cmp(&right_node.x)
            .then_with(|| left_node.y.total_cmp(&right_node.y))
            .then(left.cmp(&right)),
        SvgDiagramLayoutDirection::TopToBottom => left_node
            .y
            .total_cmp(&right_node.y)
            .then_with(|| left_node.x.total_cmp(&right_node.x))
            .then(left.cmp(&right)),
    }
}

fn cross_axis_cmp(
    left: usize,
    right: usize,
    nodes: &[SvgDiagramNode],
    preset: &SvgDiagramPreset,
) -> Ordering {
    let left_node = &nodes[left];
    let right_node = &nodes[right];
    match preset.layout.direction {
        SvgDiagramLayoutDirection::LeftToRight => left_node
            .y
            .total_cmp(&right_node.y)
            .then_with(|| left_node.x.total_cmp(&right_node.x))
            .then(left.cmp(&right)),
        SvgDiagramLayoutDirection::TopToBottom => left_node
            .x
            .total_cmp(&right_node.x)
            .then_with(|| left_node.y.total_cmp(&right_node.y))
            .then(left.cmp(&right)),
    }
}

fn layout_left_to_right(
    nodes: &mut [SvgDiagramNode],
    rank_buckets: &[Vec<usize>],
    preset: &SvgDiagramPreset,
) {
    let mut x = preset.layout.padding_x;
    for bucket in rank_buckets {
        if bucket.is_empty() {
            continue;
        }
        let rank_width = bucket
            .iter()
            .map(|index| nodes[*index].width)
            .fold(0.0_f32, f32::max);
        let total_height = bucket
            .iter()
            .enumerate()
            .fold(0.0_f32, |acc, (index, node)| {
                let gap = if index == 0 {
                    0.0
                } else {
                    preset.layout.node_gap
                };
                acc + gap + nodes[*node].height
            });
        let mut y = preset
            .layout
            .padding_y
            .max((preset.height - total_height) * 0.5);
        for index in bucket {
            nodes[*index].x = x;
            nodes[*index].y = y;
            y += nodes[*index].height + preset.layout.node_gap;
        }
        x += rank_width + preset.layout.rank_gap;
    }
}

fn layout_top_to_bottom(
    nodes: &mut [SvgDiagramNode],
    rank_buckets: &[Vec<usize>],
    preset: &SvgDiagramPreset,
) {
    let mut y = preset.layout.padding_y;
    for bucket in rank_buckets {
        if bucket.is_empty() {
            continue;
        }
        let rank_height = bucket
            .iter()
            .map(|index| nodes[*index].height)
            .fold(0.0_f32, f32::max);
        let total_width = bucket
            .iter()
            .enumerate()
            .fold(0.0_f32, |acc, (index, node)| {
                let gap = if index == 0 {
                    0.0
                } else {
                    preset.layout.node_gap
                };
                acc + gap + nodes[*node].width
            });
        let mut x = preset
            .layout
            .padding_x
            .max((preset.width - total_width) * 0.5);
        for index in bucket {
            nodes[*index].x = x;
            nodes[*index].y = y;
            x += nodes[*index].width + preset.layout.node_gap;
        }
        y += rank_height + preset.layout.rank_gap;
    }
}
