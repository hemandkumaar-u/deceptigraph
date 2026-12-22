import json
import random
import numpy as np
import torch
from torch import nn

from config import (
    ARTIFACTS_DIR,
    CHECKPOINT_PATH,
    DROPOUT,
    EDGE_FEAT_DIM,
    EPOCHS,
    HIDDEN_DIM,
    LEARNING_RATE,
    NODE_FEAT_DIM,
    NUM_TRAIN_GRAPHS,
    NUM_VAL_GRAPHS,
    SEED,
    WEIGHT_DECAY,
)
from generate_graphs import SyntheticGraph, generate_dataset
from model import DeceptiGraphSAGE


def set_seed(seed: int) -> None:
    random.seed(seed)
    np.random.seed(seed)
    torch.manual_seed(seed)


def evaluate(
    model: DeceptiGraphSAGE,
    graphs: list[SyntheticGraph],
    criterion: nn.Module,
) -> tuple[float, float]:
    model.eval()
    total_loss = 0.0
    correct = 0
    total_edges = 0
    with torch.no_grad():
        for g in graphs:
            logits = model.encode_edges(g.x, g.edge_index, g.edge_attr)
            loss = criterion(logits, g.y)
            total_loss += float(loss.item())
            preds = (torch.sigmoid(logits) >= 0.5).float()
            correct += int((preds == g.y).sum().item())
            total_edges += int(g.y.numel())
    return total_loss / max(len(graphs), 1), correct / max(total_edges, 1)


def main() -> None:
    set_seed(SEED)
    ARTIFACTS_DIR.mkdir(parents=True, exist_ok=True)

    train_graphs = generate_dataset(NUM_TRAIN_GRAPHS, SEED)
    val_graphs = generate_dataset(NUM_VAL_GRAPHS, SEED + 1000)

    model = DeceptiGraphSAGE(
        node_feat_dim=NODE_FEAT_DIM,
        edge_feat_dim=EDGE_FEAT_DIM,
        hidden_dim=HIDDEN_DIM,
        dropout=DROPOUT,
    )
    criterion = nn.BCEWithLogitsLoss()
    optimizer = torch.optim.AdamW(
        model.parameters(),
        lr=LEARNING_RATE,
        weight_decay=WEIGHT_DECAY,
    )
    scheduler = torch.optim.lr_scheduler.CosineAnnealingLR(optimizer, T_max=EPOCHS)

    best_val_loss = float("inf")
    best_val_acc = 0.0
    for epoch in range(1, EPOCHS + 1):
        model.train()
        random.shuffle(train_graphs)
        train_loss_sum = 0.0
        for g in train_graphs:
            optimizer.zero_grad()
            logits = model.encode_edges(g.x, g.edge_index, g.edge_attr)
            loss = criterion(logits, g.y)
            loss.backward()
            torch.nn.utils.clip_grad_norm_(model.parameters(), 2.0)
            optimizer.step()
            train_loss_sum += float(loss.item())

        scheduler.step()
        train_loss = train_loss_sum / max(len(train_graphs), 1)
        val_loss, val_acc = evaluate(model, val_graphs, criterion)

        if val_loss < best_val_loss:
            best_val_loss = val_loss
            best_val_acc = val_acc
            torch.save(model.state_dict(), CHECKPOINT_PATH)

        if epoch == 1 or epoch % 5 == 0 or epoch == EPOCHS:
            print(
                json.dumps(
                    {
                        "epoch": epoch,
                        "train_loss": round(train_loss, 4),
                        "val_loss": round(val_loss, 4),
                        "val_acc": round(val_acc, 4),
                    }
                )
            )

    print(
        json.dumps(
            {
                "checkpoint": str(CHECKPOINT_PATH),
                "best_val_loss": round(best_val_loss, 4),
                "best_val_acc": round(best_val_acc, 4),
            }
        )
    )


if __name__ == "__main__":
    main()
