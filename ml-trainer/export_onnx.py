import json
import numpy as np
import torch

from config import (
    CHECKPOINT_PATH,
    DROPOUT,
    EDGE_FEAT_DIM,
    HIDDEN_DIM,
    NODE_FEAT_DIM,
    ONNX_OPSET,
    ONNX_OUTPUT_PATH,
    SEED,
)
from generate_graphs import generate_enterprise_graph
from model import DeceptiGraphSAGE


def main() -> None:
    if not CHECKPOINT_PATH.exists():
        raise FileNotFoundError(f"Missing checkpoint: {CHECKPOINT_PATH}")

    ONNX_OUTPUT_PATH.parent.mkdir(parents=True, exist_ok=True)

    model = DeceptiGraphSAGE(
        node_feat_dim=NODE_FEAT_DIM,
        edge_feat_dim=EDGE_FEAT_DIM,
        hidden_dim=HIDDEN_DIM,
        dropout=DROPOUT,
    )
    state_dict = torch.load(CHECKPOINT_PATH, map_location="cpu", weights_only=True)
    model.load_state_dict(state_dict)
    model.eval()

    rng = np.random.default_rng(SEED + 9999)
    sample = generate_enterprise_graph(rng)

    torch.onnx.export(
        model,
        (sample.x, sample.edge_index, sample.edge_attr),
        str(ONNX_OUTPUT_PATH),
        export_params=True,
        opset_version=ONNX_OPSET,
        do_constant_folding=True,
        input_names=["x", "edge_index", "edge_attr"],
        output_names=["risk_scores"],
        dynamic_axes={
            "x": {0: "num_nodes"},
            "edge_index": {1: "num_edges"},
            "edge_attr": {0: "num_edges"},
            "risk_scores": {0: "num_edges"},
        },
        dynamo=False,
    )

    result = {
        "onnx_path": str(ONNX_OUTPUT_PATH),
        "bytes": ONNX_OUTPUT_PATH.stat().st_size,
    }

    try:
        import onnxruntime as ort

        session = ort.InferenceSession(str(ONNX_OUTPUT_PATH))
        max_diff = 0.0
        for _ in range(3):
            probe = generate_enterprise_graph(rng)
            with torch.no_grad():
                pt_out = model(probe.x, probe.edge_index, probe.edge_attr).numpy()
            ort_out = session.run(
                ["risk_scores"],
                {
                    "x": probe.x.numpy(),
                    "edge_index": probe.edge_index.numpy(),
                    "edge_attr": probe.edge_attr.numpy(),
                },
            )[0]
            max_diff = max(max_diff, float(np.max(np.abs(pt_out - ort_out))))
        result["ort_verified"] = True
        result["max_abs_diff"] = round(max_diff, 7)
    except ImportError:
        result["ort_verified"] = False

    print(json.dumps(result))


if __name__ == "__main__":
    main()
