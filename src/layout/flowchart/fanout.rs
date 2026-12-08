//! Bundle a node's outgoing fan-out into a shared drop.
//!
//! Dagre (and therefore Mermaid) routes a hub with many outgoing edges as a bus:
//! every branch leaves the source side spread across its width, drops straight
//! along the flow axis in its own lane, and only turns out to its target on the
//! band just above that target's rank. The branches read as one bundle instead of
//! N independent diagonals that cross each other.
//!
//! mmdr routes each edge on its own, so a hub like `graphql-gateway` with eight
//! `federation` branches produced eight diagonals criss-crossing the cluster.
//! This pass rewrites those branches as `drop → across → drop` polylines.
//!
//! It is deliberately conservative: lanes are spread across the hub's flow side in
//! target order (so lanes never cross), and a branch is only rewritten when every
//! segment of its new route stays clear of unrelated node boxes. Branches that
//! fail a check keep exactly the route the router chose.

use std::collections::BTreeMap;

use crate::config::LayoutConfig;
use crate::ir::{Direction, Graph};

use super::super::geometry::segment_intersects_rect_bounds;
use super::super::routing::{EdgePortInfo, EdgeSide, anchor_point_for_node, is_horizontal};
use super::super::{NodeLayout, SubgraphLayout};

/// Minimum number of outgoing edges before a node's fan-out is worth bundling.
const MIN_FANOUT_BRANCHES: usize = 3;

/// Clearance kept between a rewritten branch and any unrelated node box.
const FANOUT_NODE_CLEARANCE: f32 = 6.0;

struct Branch {
    edge_idx: usize,
    /// Cross-axis coordinate of the target port: the lane this branch wants.
    target_cross: f32,
    /// Flow-axis coordinate of the target port.
    target_flow: f32,
}

/// Flow side of a node, and the sign of travel along the flow axis.
fn flow_frame(direction: Direction) -> (EdgeSide, f32) {
    match direction {
        Direction::TopDown => (EdgeSide::Bottom, 1.0),
        Direction::BottomTop => (EdgeSide::Top, -1.0),
        Direction::LeftRight => (EdgeSide::Right, 1.0),
        Direction::RightLeft => (EdgeSide::Left, -1.0),
    }
}

/// Rewrite fan-outs from a single source as `drop → across → drop` polylines.
pub(in crate::layout) fn bundle_flowchart_fanouts(
    graph: &Graph,
    nodes: &BTreeMap<String, NodeLayout>,
    subgraphs: &[SubgraphLayout],
    edge_ports: &mut [EdgePortInfo],
    routed_points: &mut [Vec<(f32, f32)>],
    config: &LayoutConfig,
) {
    if graph.edges.len() < MIN_FANOUT_BRANCHES {
        return;
    }
    let horizontal = is_horizontal(graph.direction);
    let (flow_side, flow_sign) = flow_frame(graph.direction);
    let approach_gap = (config.rank_spacing * 0.2).clamp(8.0, 24.0);
    let node_boxes: Vec<(&str, (f32, f32, f32, f32))> = nodes
        .values()
        .filter(|node| !node.hidden && node.anchor_subgraph.is_none())
        .map(|node| (node.id.as_str(), (node.x, node.y, node.width, node.height)))
        .collect();

    // Deterministic hub order.
    let mut hubs: Vec<&String> = nodes.keys().collect();
    hubs.sort();

    for hub_id in hubs {
        let Some(hub) = nodes.get(hub_id) else {
            continue;
        };
        if hub.hidden || hub.anchor_subgraph.is_some() {
            continue;
        }

        let mut branches: Vec<Branch> = Vec::new();
        for (idx, edge) in graph.edges.iter().enumerate() {
            if edge.from != *hub_id || edge.to == *hub_id {
                continue;
            }
            let Some(points) = routed_points.get(idx) else {
                continue;
            };
            if points.len() < 2 {
                continue;
            }
            let target = *points.last().unwrap();
            let (target_flow, target_cross) = if horizontal {
                (target.0, target.1)
            } else {
                (target.1, target.0)
            };
            branches.push(Branch {
                edge_idx: idx,
                target_cross,
                target_flow,
            });
        }
        if branches.len() < MIN_FANOUT_BRANCHES {
            continue;
        }

        let hub_edge = if horizontal {
            if flow_sign > 0.0 {
                hub.x + hub.width
            } else {
                hub.x
            }
        } else if flow_sign > 0.0 {
            hub.y + hub.height
        } else {
            hub.y
        };

        // Every branch must be heading away from that side with room for a band.
        branches.retain(|branch| {
            let approach = branch.target_flow - flow_sign * approach_gap;
            (approach - hub_edge) * flow_sign > approach_gap
        });
        if branches.len() < MIN_FANOUT_BRANCHES {
            continue;
        }

        // Lane order follows target order, which is what keeps lanes crossing-free.
        branches.sort_by(|a, b| {
            a.target_cross
                .partial_cmp(&b.target_cross)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.edge_idx.cmp(&b.edge_idx))
        });

        // Targets that sit on the same rank share one band, like dagre's per-rank
        // routing; a fan-out that spans several ranks keeps one band per target so
        // a branch never has to cross an intervening row.
        let (min_target_flow, max_target_flow) = branches
            .iter()
            .fold((f32::INFINITY, f32::NEG_INFINITY), |(min, max), branch| {
                (min.min(branch.target_flow), max.max(branch.target_flow))
            });
        let same_rank = (max_target_flow - min_target_flow).abs() <= 48.0;
        let shared_band = same_rank.then_some(min_target_flow - flow_sign * approach_gap);

        let (cross_start, cross_size) = if horizontal {
            (hub.y, hub.height)
        } else {
            (hub.x, hub.width)
        };
        let inset = (cross_size * 0.1).clamp(2.0, 10.0);
        let usable = (cross_size - inset * 2.0).max(1.0);
        let count = branches.len();
        let mut rewrites: Vec<(usize, Vec<(f32, f32)>, f32)> = Vec::new();
        for (rank, branch) in branches.iter().enumerate() {
            let t = if count <= 1 {
                0.5
            } else {
                rank as f32 / (count - 1) as f32
            };
            let lane = cross_start + inset + usable * t;
            let approach = shared_band.unwrap_or(branch.target_flow - flow_sign * approach_gap);
            // Ports sit on the shape boundary, not the bounding box, so diamonds
            // and circles keep their endpoints on the outline.
            let offset = lane - cross_start - cross_size * 0.5;
            let port = anchor_point_for_node(hub, flow_side, offset);
            let path = if horizontal {
                vec![
                    port,
                    (approach, port.1),
                    (approach, branch.target_cross),
                    (branch.target_flow, branch.target_cross),
                ]
            } else {
                vec![
                    port,
                    (port.0, approach),
                    (branch.target_cross, approach),
                    (branch.target_cross, branch.target_flow),
                ]
            };
            let to_id = &graph.edges[branch.edge_idx].to;
            if path_blocks(&path, hub_id, to_id, &node_boxes)
                || path_intrudes_foreign_subgraph(&path, hub_id, to_id, subgraphs)
            {
                continue;
            }
            rewrites.push((branch.edge_idx, path, offset));
        }
        if rewrites.is_empty() {
            continue;
        }

        for (edge_idx, path, offset) in rewrites {
            routed_points[edge_idx] = path;
            if let Some(port) = edge_ports.get_mut(edge_idx) {
                port.start_side = flow_side;
                port.start_offset = offset;
            }
        }
    }
}

/// True when a rewritten branch cuts through a subgraph that contains neither of
/// its endpoints. Clusters the branch legitimately enters (its own source or
/// target cluster) are exempt, matching the routing containment pass.
fn path_intrudes_foreign_subgraph(
    path: &[(f32, f32)],
    from: &str,
    to: &str,
    subgraphs: &[SubgraphLayout],
) -> bool {
    for sub in subgraphs {
        if sub.nodes.iter().any(|id| id == from || id == to) {
            continue;
        }
        if sub.width <= 0.0 || sub.height <= 0.0 {
            continue;
        }
        let rect = (
            sub.x - FANOUT_NODE_CLEARANCE,
            sub.y - FANOUT_NODE_CLEARANCE,
            sub.width + FANOUT_NODE_CLEARANCE * 2.0,
            sub.height + FANOUT_NODE_CLEARANCE * 2.0,
        );
        if path
            .windows(2)
            .any(|segment| segment_intersects_rect_bounds(segment[0], segment[1], rect))
        {
            return true;
        }
    }
    false
}

fn path_blocks(
    path: &[(f32, f32)],
    from: &str,
    to: &str,
    node_boxes: &[(&str, (f32, f32, f32, f32))],
) -> bool {
    for (id, rect) in node_boxes {
        if *id == from || *id == to {
            continue;
        }
        let expanded = (
            rect.0 - FANOUT_NODE_CLEARANCE,
            rect.1 - FANOUT_NODE_CLEARANCE,
            rect.2 + FANOUT_NODE_CLEARANCE * 2.0,
            rect.3 + FANOUT_NODE_CLEARANCE * 2.0,
        );
        if path
            .windows(2)
            .any(|segment| segment_intersects_rect_bounds(segment[0], segment[1], expanded))
        {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use crate::layout::{LayoutConfig, Theme, compute_layout};
    use crate::parser::parse_mermaid;

    #[test]
    fn hub_fanout_drops_in_parallel_lanes_then_turns_at_one_band() {
        let input = "\
graph TD
    GW[gateway]
    GQL[graphql-gateway]
    A[a-dds]
    B[b-dds]
    C[c-dds]
    D[d-dds]
    GW --> GQL
    GQL -->|federation| A
    GQL -->|federation| B
    GQL -->|federation| C
    GQL -->|federation| D
";
        let parsed = parse_mermaid(input).expect("parse failed");
        let config = LayoutConfig {
            flowchart: crate::config::FlowchartLayoutConfig {
                bundle_fanouts: true,
                ..Default::default()
            },
            ..LayoutConfig::default()
        };
        let layout = compute_layout(&parsed.graph, &Theme::modern(), &config);
        let hub = layout.nodes.get("GQL").expect("hub node");
        let hub_bottom = hub.y + hub.height;
        let branches: Vec<_> = layout
            .edges
            .iter()
            .filter(|edge| edge.from == "GQL")
            .collect();
        assert_eq!(branches.len(), 4);

        let mut bands: Vec<f32> = Vec::new();
        let mut lanes: Vec<f32> = Vec::new();
        for edge in &branches {
            assert!(
                edge.points.len() >= 4,
                "GQL->{} should be a bundled drop, got {:?}",
                edge.to,
                edge.points
            );
            let port = edge.points[0];
            let drop_end = edge.points[1];
            let turn_end = edge.points[2];
            let entry = *edge.points.last().unwrap();
            assert!(
                (port.0 - drop_end.0).abs() < 0.5,
                "GQL->{} should drop straight from its port before turning",
                edge.to
            );
            assert!(
                port.1 >= hub_bottom - 0.5,
                "GQL->{} should leave below the hub",
                edge.to
            );
            assert!(
                drop_end.1 > hub_bottom && drop_end.1 < entry.1,
                "GQL->{} should turn on a band between the hub and its target",
                edge.to
            );
            assert!(
                (drop_end.1 - turn_end.1).abs() < 0.5,
                "GQL->{} should cross on the band it turned onto",
                edge.to
            );
            assert!(
                (turn_end.0 - entry.0).abs() < 0.5,
                "GQL->{} should drop into its target column",
                edge.to
            );
            bands.push(drop_end.1);
            lanes.push(drop_end.0);
        }
        let first = bands[0];
        assert!(
            bands.iter().all(|y| (y - first).abs() < 0.5),
            "all branches should turn on one band, got {bands:?}"
        );
        let mut sorted = lanes.clone();
        sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
        sorted.dedup_by(|a, b| (*a - *b).abs() < 0.5);
        assert_eq!(
            sorted.len(),
            lanes.len(),
            "each branch needs its own lane, got {lanes:?}"
        );
    }
}
