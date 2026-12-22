from pathlib import Path

ROOT_DIR = Path(__file__).resolve().parent.parent
ARTIFACTS_DIR = Path(__file__).resolve().parent / "artifacts"
CHECKPOINT_PATH = ARTIFACTS_DIR / "deceptigraph_best.pt"
ONNX_OUTPUT_PATH = ROOT_DIR / "crates" / "inference-api" / "artifacts" / "deceptigraph.onnx"

NODE_FEAT_DIM = 6
EDGE_FEAT_DIM = 4
HIDDEN_DIM = 48
DROPOUT = 0.12

SEED = 42
NUM_TRAIN_GRAPHS = 900
NUM_VAL_GRAPHS = 200
EPOCHS = 45
LEARNING_RATE = 4e-3
WEIGHT_DECAY = 1e-4
ONNX_OPSET = 17
