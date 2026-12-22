from dataclasses import dataclass
import math
import numpy as np
import torch


@dataclass
class SyntheticGraph:
    x: torch.Tensor
    edge_index: torch.Tensor
    edge_attr: torch.Tensor
    y: torch.Tensor


def _sigmoid(val: float) -> float:
    return 1.0 / (1.0 + math.exp(-val))


def generate_enterprise_graph(rng: np.random.Generator) -> SyntheticGraph:
    n_perimeter = int(rng.integers(2, 5))
    n_workstation = int(rng.integers(4, 10))
    n_jump = int(rng.integers(2, 5))
    n_crown = int(rng.integers(2, 4))

    tiers = (
        [("perimeter", 0.25, 0.45)] * n_perimeter
        + [("workstation", 0.35, 0.50)] * n_workstation
        + [("jump_host", 0.72, 0.76)] * n_jump
        + [("crown_jewel", 0.90, 0.95)] * n_crown
    )
    num_nodes = len(tiers)

    node_feats = np.zeros((num_nodes, 6), dtype=np.float32)
    node_roles = []
    for idx, (role, base_priv, base_crit) in enumerate(tiers):
        node_roles.append(role)
        is_perimeter = 1.0 if role == "perimeter" else 0.0
        is_crown = 1.0 if role == "crown_jewel" else 0.0
        open_ports = float(np.clip(rng.integers(1, 9) / 10.0, 0.1, 1.0))
        if role == "perimeter":
            max_cvss = float(np.clip(rng.normal(7.2, 1.8) / 10.0, 0.2, 1.0))
        elif role == "jump_host":
            max_cvss = float(np.clip(rng.normal(6.5, 1.9) / 10.0, 0.2, 1.0))
        elif role == "crown_jewel":
            max_cvss = float(np.clip(rng.normal(5.8, 2.1) / 10.0, 0.1, 1.0))
        else:
            max_cvss = float(np.clip(rng.normal(5.5, 2.2) / 10.0, 0.1, 1.0))
        priv_tier = float(np.clip(base_priv + rng.normal(0.0, 0.08), 0.05, 1.0))
        criticality = float(np.clip(base_crit + rng.normal(0.0, 0.07), 0.1, 1.0))
        node_feats[idx] = [
            is_perimeter,
            is_crown,
            open_ports,
            max_cvss,
            priv_tier,
            criticality,
        ]

    src_list = []
    dst_list = []
    edge_attrs = []
    labels = []
    seen = set()

    role_indices = {
        "perimeter": [i for i, r in enumerate(node_roles) if r == "perimeter"],
        "workstation": [i for i, r in enumerate(node_roles) if r == "workstation"],
        "jump_host": [i for i, r in enumerate(node_roles) if r == "jump_host"],
        "crown_jewel": [i for i, r in enumerate(node_roles) if r == "crown_jewel"],
    }

    def add_edge(u: int, v: int, relation: str) -> None:
        if u == v or (u, v) in seen:
            return
        seen.add((u, v))
        is_expl = 1.0 if relation == "EXPLOITABLE_VIA" else 0.0
        is_admin = 1.0 if relation == "HAS_ADMIN_ON" else 0.0
        is_cred = 1.0 if relation == "STORES_CREDS_FOR" else 0.0
        if relation == "EXPLOITABLE_VIA":
            proto_risk = float(np.clip(rng.uniform(0.65, 1.0), 0.0, 1.0))
        elif relation == "HAS_ADMIN_ON":
            proto_risk = float(np.clip(rng.uniform(0.55, 0.92), 0.0, 1.0))
        elif relation == "STORES_CREDS_FOR":
            proto_risk = float(np.clip(rng.uniform(0.50, 0.88), 0.0, 1.0))
        else:
            proto_risk = float(np.clip(rng.uniform(0.15, 0.55), 0.0, 1.0))

        u_feat = node_feats[u]
        v_feat = node_feats[v]
        neigh_pressure = float(
            np.mean([node_feats[k, 3] for k in range(num_nodes) if k != u])
        )
        logit = (
            -2.25
            + 2.05 * is_expl
            + 1.85 * is_admin
            + 1.65 * is_cred
            + 1.80 * proto_risk
            + 1.55 * v_feat[3]
            + 0.80 * u_feat[4]
            + 0.95 * v_feat[5]
            + 0.45 * u_feat[0]
            + 0.50 * v_feat[1]
            + 0.35 * u_feat[2]
            + 0.30 * neigh_pressure
            + float(rng.normal(0.0, 0.25))
        )
        prob = _sigmoid(logit)
        label = 1.0 if rng.random() < prob else 0.0

        src_list.append(u)
        dst_list.append(v)
        edge_attrs.append([is_expl, is_admin, is_cred, proto_risk])
        labels.append(label)

    def pick_relation(src_role: str, dst_role: str, cvss_dst: float) -> str:
        if cvss_dst >= 0.72 and rng.random() < 0.65:
            return "EXPLOITABLE_VIA"
        if src_role == "jump_host" and dst_role == "crown_jewel":
            return str(rng.choice(["HAS_ADMIN_ON", "STORES_CREDS_FOR", "EXPLOITABLE_VIA"], p=[0.45, 0.35, 0.20]))
        if src_role == "workstation" and dst_role == "jump_host":
            return str(rng.choice(["STORES_CREDS_FOR", "CAN_REACH", "EXPLOITABLE_VIA"], p=[0.35, 0.40, 0.25]))
        if src_role == "perimeter" and dst_role == "jump_host":
            return str(rng.choice(["EXPLOITABLE_VIA", "CAN_REACH"], p=[0.6, 0.4]))
        return str(rng.choice(["CAN_REACH", "EXPLOITABLE_VIA", "STORES_CREDS_FOR"], p=[0.55, 0.25, 0.20]))

    for p in role_indices["perimeter"]:
        targets = rng.choice(
            role_indices["workstation"],
            size=min(len(role_indices["workstation"]), int(rng.integers(1, 4))),
            replace=False,
        )
        for w in targets:
            add_edge(p, int(w), pick_relation("perimeter", "workstation", float(node_feats[int(w), 3])))
        if rng.random() < 0.55:
            j = int(rng.choice(role_indices["jump_host"]))
            add_edge(p, j, pick_relation("perimeter", "jump_host", float(node_feats[j, 3])))

    for w in role_indices["workstation"]:
        if rng.random() < 0.65:
            j = int(rng.choice(role_indices["jump_host"]))
            add_edge(w, j, pick_relation("workstation", "jump_host", float(node_feats[j, 3])))
        peer_candidates = [k for k in role_indices["workstation"] if k != w]
        if peer_candidates and rng.random() < 0.5:
            peer = int(rng.choice(peer_candidates))
            add_edge(w, peer, pick_relation("workstation", "workstation", float(node_feats[peer, 3])))

    for j in role_indices["jump_host"]:
        for c in role_indices["crown_jewel"]:
            if rng.random() < 0.72:
                add_edge(j, c, pick_relation("jump_host", "crown_jewel", float(node_feats[c, 3])))
        other_jumps = [k for k in role_indices["jump_host"] if k != j]
        if other_jumps and rng.random() < 0.45:
            oj = int(rng.choice(other_jumps))
            add_edge(j, oj, pick_relation("jump_host", "jump_host", float(node_feats[oj, 3])))

    if not src_list:
        add_edge(role_indices["perimeter"][0], role_indices["crown_jewel"][0], "EXPLOITABLE_VIA")

    return SyntheticGraph(
        x=torch.tensor(node_feats, dtype=torch.float32),
        edge_index=torch.tensor([src_list, dst_list], dtype=torch.int64),
        edge_attr=torch.tensor(edge_attrs, dtype=torch.float32),
        y=torch.tensor(labels, dtype=torch.float32),
    )


def generate_dataset(num_graphs: int, seed: int) -> list[SyntheticGraph]:
    rng = np.random.default_rng(seed)
    return [generate_enterprise_graph(rng) for _ in range(num_graphs)]
