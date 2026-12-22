import torch
from torch import nn
import torch.nn.functional as F


class GraphSAGELayer(nn.Module):
    def __init__(self, in_dim: int, out_dim: int) -> None:
        super().__init__()
        self.proj = nn.Linear(in_dim * 2, out_dim)

    def forward(self, h: torch.Tensor, edge_index: torch.Tensor) -> torch.Tensor:
        src = edge_index[0]
        dst = edge_index[1]
        num_nodes = h.size(0)
        dst_one_hot = F.one_hot(dst, num_classes=num_nodes).to(h.dtype)
        src_feats = h.index_select(0, src)
        agg = torch.matmul(dst_one_hot.transpose(0, 1), src_feats)
        deg = dst_one_hot.sum(dim=0).unsqueeze(1).clamp(min=1.0)
        neigh = agg / deg
        return self.proj(torch.cat([h, neigh], dim=1))


class DeceptiGraphSAGE(nn.Module):
    def __init__(
        self,
        node_feat_dim: int,
        edge_feat_dim: int,
        hidden_dim: int,
        dropout: float = 0.12,
    ) -> None:
        super().__init__()
        self.sage1 = GraphSAGELayer(node_feat_dim, hidden_dim)
        self.norm1 = nn.LayerNorm(hidden_dim)
        self.sage2 = GraphSAGELayer(hidden_dim, hidden_dim)
        self.norm2 = nn.LayerNorm(hidden_dim)
        self.act = nn.GELU()
        self.drop = nn.Dropout(dropout)
        self.edge_mlp = nn.Sequential(
            nn.Linear(hidden_dim * 2 + edge_feat_dim, hidden_dim),
            nn.GELU(),
            nn.Linear(hidden_dim, hidden_dim // 2),
            nn.GELU(),
            nn.Linear(hidden_dim // 2, 1),
        )

    def encode_edges(
        self,
        x: torch.Tensor,
        edge_index: torch.Tensor,
        edge_attr: torch.Tensor,
    ) -> torch.Tensor:
        h = self.drop(self.act(self.norm1(self.sage1(x, edge_index))))
        h = h + self.act(self.norm2(self.sage2(h, edge_index)))
        h_src = h.index_select(0, edge_index[0])
        h_dst = h.index_select(0, edge_index[1])
        edge_repr = torch.cat([h_src, h_dst, edge_attr], dim=1)
        return self.edge_mlp(edge_repr).squeeze(-1)

    def forward(
        self,
        x: torch.Tensor,
        edge_index: torch.Tensor,
        edge_attr: torch.Tensor,
    ) -> torch.Tensor:
        return torch.sigmoid(self.encode_edges(x, edge_index, edge_attr))
