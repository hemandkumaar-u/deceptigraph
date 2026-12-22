use std::collections::{HashMap, HashSet};

use chrono::Utc;
use ndarray::Array2;
use petgraph::algo::dijkstra;
use petgraph::graph::{DiGraph, NodeIndex};
use petgraph::visit::EdgeRef;
use shared_core::{
    CriticalPath, DecoyStatus, DecoyTask, DecoyTemplate, EdgeRelation, NodeRole, Result,
    TopologyEdge, TopologyNode, TopologySnapshot,
};
use uuid::Uuid;

use super::RiskScorer;

#[derive(Clone)]
struct EdgeSeed {
    source_idx: usize,
    target_idx: usize,
    relation: EdgeRelation,
    protocol: String,
    protocol_risk: f32,
}

fn pick_protocol(target: &TopologyNode) -> (&'static str, f32) {
    if target.open_ports.contains(&5432) {
        ("postgresql", 0.85)
    } else if target.open_ports.contains(&2375) {
        ("docker", 0.95)
    } else if target.open_ports.contains(&8080) || target.open_ports.contains(&8443) {
        ("http", 0.78)
    } else if target.open_ports.contains(&445) {
        ("smb", 0.82)
    } else if target.open_ports.contains(&3389) {
        ("rdp", 0.76)
    } else if target.open_ports.contains(&22) {
        ("ssh", 0.68)
    } else if target.open_ports.contains(&443) {
        ("https", 0.55)
    } else {
        ("tcp", 0.40)
    }
}

fn infer_relation(src: &TopologyNode, dst: &TopologyNode) -> EdgeRelation {
    if dst.max_cvss >= 7.5 {
        return EdgeRelation::ExploitableVia;
    }
    match (src.role, dst.role) {
        (NodeRole::JumpHost, NodeRole::CrownJewel) => EdgeRelation::HasAdminOn,
        (NodeRole::Workstation, NodeRole::JumpHost) => EdgeRelation::StoresCredsFor,
        (NodeRole::Perimeter, NodeRole::JumpHost) => EdgeRelation::ExploitableVia,
        (NodeRole::JumpHost, NodeRole::JumpHost) => EdgeRelation::StoresCredsFor,
        _ => EdgeRelation::CanReach,
    }
}

fn build_edge_seeds(nodes: &[TopologyNode]) -> Vec<EdgeSeed> {
    let mut seeds = Vec::new();
    let mut seen = HashSet::new();

    let mut push_edge = |u: usize, v: usize| {
        if u == v || !seen.insert((u, v)) {
            return;
        }
        let relation = infer_relation(&nodes[u], &nodes[v]);
        let (protocol, proto_risk) = pick_protocol(&nodes[v]);
        let adjusted_risk = match relation {
            EdgeRelation::ExploitableVia => (proto_risk + 0.12).clamp(0.0, 1.0),
            EdgeRelation::HasAdminOn => (proto_risk + 0.08).clamp(0.0, 1.0),
            EdgeRelation::StoresCredsFor => (proto_risk + 0.05).clamp(0.0, 1.0),
            EdgeRelation::CanReach => (proto_risk * 0.75).clamp(0.0, 1.0),
        };
        seeds.push(EdgeSeed {
            source_idx: u,
            target_idx: v,
            relation,
            protocol: protocol.to_string(),
            protocol_risk: adjusted_risk,
        });
    };

    for (u, src) in nodes.iter().enumerate() {
        for (v, dst) in nodes.iter().enumerate() {
            if u == v {
                continue;
            }
            match (src.role, dst.role) {
                (NodeRole::Perimeter, NodeRole::Workstation)
                | (NodeRole::Perimeter, NodeRole::JumpHost)
                | (NodeRole::Workstation, NodeRole::JumpHost)
                | (NodeRole::JumpHost, NodeRole::CrownJewel) => push_edge(u, v),
                (NodeRole::Workstation, NodeRole::Workstation)
                | (NodeRole::JumpHost, NodeRole::JumpHost) => {
                    if u < v {
                        push_edge(u, v);
                    }
                }
                _ => {}
            }
        }
    }

    drop(push_edge);

    if seeds.is_empty() && nodes.len() >= 2 {
        let relation = infer_relation(&nodes[0], &nodes[nodes.len() - 1]);
        let (protocol, proto_risk) = pick_protocol(&nodes[nodes.len() - 1]);
        seeds.push(EdgeSeed {
            source_idx: 0,
            target_idx: nodes.len() - 1,
            relation,
            protocol: protocol.to_string(),
            protocol_risk: proto_risk,
        });
    }

    seeds
}

fn edge_weight(prob: f32) -> f32 {
    -prob.max(1e-6).ln()
}

fn shortest_path_excluding(
    graph: &DiGraph<usize, f32>,
    start: NodeIndex,
    goal: NodeIndex,
    blocked_nodes: &HashSet<NodeIndex>,
    blocked_edges: &HashSet<(NodeIndex, NodeIndex)>,
) -> Option<(Vec<NodeIndex>, f32)> {
    if blocked_nodes.contains(&start) || blocked_nodes.contains(&goal) {
        return None;
    }

    let mut filtered = DiGraph::<NodeIndex, f32>::new();
    let mut map_to_filtered = HashMap::new();
    let mut map_from_filtered = HashMap::new();

    for idx in graph.node_indices() {
        if blocked_nodes.contains(&idx) {
            continue;
        }
        let fi = filtered.add_node(idx);
        map_to_filtered.insert(idx, fi);
        map_from_filtered.insert(fi, idx);
    }

    for edge in graph.edge_references() {
        let u = edge.source();
        let v = edge.target();
        if blocked_edges.contains(&(u, v)) {
            continue;
        }
        if let (Some(&fu), Some(&fv)) = (map_to_filtered.get(&u), map_to_filtered.get(&v)) {
            filtered.add_edge(fu, fv, *edge.weight());
        }
    }

    let f_start = *map_to_filtered.get(&start)?;
    let f_goal = *map_to_filtered.get(&goal)?;
    let dists = dijkstra(&filtered, f_start, Some(f_goal), |e| *e.weight());
    let total_cost = *dists.get(&f_goal)?;

    let mut path = vec![f_goal];
    let mut cursor = f_goal;
    while cursor != f_start {
        let current_dist = *dists.get(&cursor)?;
        let prev = filtered
            .edges_directed(cursor, petgraph::Direction::Incoming)
            .find(|edge| {
                if let Some(&src_dist) = dists.get(&edge.source()) {
                    (src_dist + *edge.weight() - current_dist).abs() < 1e-4
                } else {
                    false
                }
            })
            .map(|edge| edge.source())?;
        path.push(prev);
        cursor = prev;
    }
    path.reverse();
    let mapped = path.into_iter().map(|fi| map_from_filtered[&fi]).collect();
    Some((mapped, total_cost))
}

fn path_cost(graph: &DiGraph<usize, f32>, path: &[NodeIndex]) -> Option<f32> {
    let mut sum = 0.0_f32;
    for pair in path.windows(2) {
        let edge = graph.find_edge(pair[0], pair[1])?;
        sum += *graph.edge_weight(edge)?;
    }
    Some(sum)
}

fn yen_k_shortest(
    graph: &DiGraph<usize, f32>,
    start: NodeIndex,
    goal: NodeIndex,
    k: usize,
) -> Vec<(Vec<NodeIndex>, f32)> {
    if k == 0 {
        return Vec::new();
    }
    let Some(first) = shortest_path_excluding(graph, start, goal, &HashSet::new(), &HashSet::new())
    else {
        return Vec::new();
    };

    let mut accepted: Vec<(Vec<NodeIndex>, f32)> = vec![first];
    let mut candidates: Vec<(Vec<NodeIndex>, f32)> = Vec::new();

    for i in 1..k {
        let prev_path = &accepted[i - 1].0;
        if prev_path.len() < 2 {
            break;
        }
        for spur_idx in 0..prev_path.len() - 1 {
            let spur_node = prev_path[spur_idx];
            let root_path = &prev_path[..=spur_idx];

            let mut blocked_edges = HashSet::new();
            for (existing_path, _) in &accepted {
                if existing_path.len() > spur_idx + 1 && existing_path[..=spur_idx] == *root_path {
                    blocked_edges.insert((existing_path[spur_idx], existing_path[spur_idx + 1]));
                }
            }

            let mut blocked_nodes = HashSet::new();
            for &node in &root_path[..spur_idx] {
                blocked_nodes.insert(node);
            }

            if let Some((spur_path, _)) =
                shortest_path_excluding(graph, spur_node, goal, &blocked_nodes, &blocked_edges)
            {
                let mut total_path = root_path[..spur_idx].to_vec();
                total_path.extend(spur_path);
                if let Some(cost) = path_cost(graph, &total_path) {
                    let exists = accepted.iter().any(|(p, _)| *p == total_path)
                        || candidates.iter().any(|(p, _)| *p == total_path);
                    if !exists {
                        candidates.push((total_path, cost));
                    }
                }
            }
        }

        if candidates.is_empty() {
            break;
        }
        candidates.sort_by(|a, b| a.1.total_cmp(&b.1));
        accepted.push(candidates.remove(0));
    }

    accepted
}

pub fn build_scored_topology(
    nodes: Vec<TopologyNode>,
    scorer: &RiskScorer,
    top_k: usize,
) -> Result<TopologySnapshot> {
    let seeds = build_edge_seeds(&nodes);

    let mut x = Array2::<f32>::zeros((nodes.len(), 6));
    for (row, node) in nodes.iter().enumerate() {
        x[[row, 0]] = node.role.is_perimeter();
        x[[row, 1]] = node.role.is_crown_jewel();
        x[[row, 2]] = (node.open_ports.len() as f32 / 10.0).clamp(0.1, 1.0);
        x[[row, 3]] = (node.max_cvss / 10.0).clamp(0.0, 1.0);
        x[[row, 4]] = node.role.privilege_tier();
        x[[row, 5]] = node.criticality.clamp(0.0, 1.0);
    }

    let mut edge_index = Array2::<i64>::zeros((2, seeds.len()));
    let mut edge_attr = Array2::<f32>::zeros((seeds.len(), 4));
    for (col, seed) in seeds.iter().enumerate() {
        edge_index[[0, col]] = seed.source_idx as i64;
        edge_index[[1, col]] = seed.target_idx as i64;
        let flags = seed.relation.feature_flags();
        edge_attr[[col, 0]] = flags[0];
        edge_attr[[col, 1]] = flags[1];
        edge_attr[[col, 2]] = flags[2];
        edge_attr[[col, 3]] = seed.protocol_risk;
    }

    let scores = scorer.score_edges(x, edge_index, edge_attr)?;

    let mut graph = DiGraph::<usize, f32>::new();
    let node_indices: Vec<NodeIndex> = (0..nodes.len()).map(|i| graph.add_node(i)).collect();
    for (seed, &prob) in seeds.iter().zip(scores.iter()) {
        graph.add_edge(
            node_indices[seed.source_idx],
            node_indices[seed.target_idx],
            edge_weight(prob),
        );
    }

    let perimeters: Vec<NodeIndex> = nodes
        .iter()
        .enumerate()
        .filter(|(_, n)| matches!(n.role, NodeRole::Perimeter))
        .map(|(i, _)| node_indices[i])
        .collect();

    let crown_jewels: Vec<NodeIndex> = nodes
        .iter()
        .enumerate()
        .filter(|(_, n)| matches!(n.role, NodeRole::CrownJewel))
        .map(|(i, _)| node_indices[i])
        .collect();

    let mut raw_paths: Vec<(Vec<NodeIndex>, f32)> = Vec::new();
    for &start in &perimeters {
        for &goal in &crown_jewels {
            raw_paths.extend(yen_k_shortest(&graph, start, goal, top_k));
        }
    }
    raw_paths.sort_by(|a, b| a.1.total_cmp(&b.1));
    raw_paths.truncate(top_k);

    let mut critical_edge_pairs: HashSet<(String, String)> = HashSet::new();
    let mut critical_paths = Vec::new();
    for (idx, (path, cost)) in raw_paths.into_iter().enumerate() {
        let node_ids: Vec<String> = path.iter().map(|ni| nodes[ni.index()].id.clone()).collect();
        for pair in node_ids.windows(2) {
            critical_edge_pairs.insert((pair[0].clone(), pair[1].clone()));
        }
        let aggregate_risk = ((-cost).exp()).clamp(0.0, 1.0);
        critical_paths.push(CriticalPath {
            path_id: format!("path-{}", idx + 1),
            node_ids,
            aggregate_risk: (aggregate_risk * 1000.0).round() / 1000.0,
        });
    }

    let edges = seeds
        .into_iter()
        .zip(scores)
        .map(|(seed, risk)| {
            let source = nodes[seed.source_idx].id.clone();
            let target = nodes[seed.target_idx].id.clone();
            let is_critical_path = critical_edge_pairs.contains(&(source.clone(), target.clone()));
            TopologyEdge {
                id: format!("edge-{source}-to-{target}"),
                source,
                target,
                relation: seed.relation,
                protocol: seed.protocol,
                risk_score: (risk * 1000.0).round() / 1000.0,
                is_critical_path,
            }
        })
        .collect();

    Ok(TopologySnapshot {
        updated_at: Utc::now(),
        nodes,
        edges,
        critical_paths,
    })
}

fn choose_template(node: &TopologyNode) -> DecoyTemplate {
    if node.open_ports.contains(&5432) {
        DecoyTemplate::FakePostgres
    } else if node.open_ports.contains(&8080)
        || node.open_ports.contains(&8443)
        || node.open_ports.contains(&443)
    {
        DecoyTemplate::MockAdminApi
    } else {
        DecoyTemplate::SshCowrie
    }
}

pub fn select_decoy_tasks(
    snapshot: &TopologySnapshot,
    threshold: f32,
    bind_host: &str,
) -> Vec<DecoyTask> {
    let node_map: HashMap<&str, &TopologyNode> = snapshot
        .nodes
        .iter()
        .map(|n| (n.id.as_str(), n))
        .collect();

    let mut candidate_ids = Vec::new();
    let mut seen = HashSet::new();

    for path in &snapshot.critical_paths {
        if path.aggregate_risk < threshold && !candidate_ids.is_empty() {
            continue;
        }
        for id in &path.node_ids {
            if let Some(node) = node_map.get(id.as_str()) {
                if !matches!(node.role, NodeRole::Perimeter) && seen.insert(id.clone()) {
                    candidate_ids.push(id.clone());
                }
            }
        }
    }

    if candidate_ids.is_empty() {
        for edge in &snapshot.edges {
            if edge.risk_score >= threshold && seen.insert(edge.target.clone()) {
                candidate_ids.push(edge.target.clone());
            }
        }
    }

    let mut used_ports: HashSet<u16> = HashSet::new();
    let mut tasks = Vec::new();

    for node_id in candidate_ids.into_iter().take(3) {
        let Some(node) = node_map.get(node_id.as_str()) else {
            continue;
        };
        let template = choose_template(node);
        let mut port = template.default_port();
        while !used_ports.insert(port) {
            port += 1;
        }
        tasks.push(DecoyTask {
            decoy_id: format!("decoy-{}", &Uuid::new_v4().to_string()[..8]),
            template,
            target_choke_node_id: node.id.clone(),
            bind_host: bind_host.to_string(),
            bind_port: port,
            status: DecoyStatus::PendingDeploy,
            container_id: None,
            created_at: Utc::now(),
        });
    }

    tasks
}
