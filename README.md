# DeceptiGraph

DeceptiGraph predicts high-probability lateral-movement choke points between perimeter entry hosts and internal crown-jewel assets using a 2-layer GraphSAGE GNN, then deploys resource-capped Docker honeypots directly along those paths for high-confidence intrusion detection.

## Architecture

- **`ml-trainer/`** — Synthetic multi-subnet enterprise graph generator, pure-PyTorch 2-layer GraphSAGE edge-traversal risk scorer, and ONNX exporter targeting `crates/inference-api/artifacts/deceptigraph.onnx`.
- **`crates/shared-core/`** — Shared domain types and error contract (`NodeRole`, `EdgeRelation`, `DecoyTemplate`, `DecoyStatus`, `TopologySnapshot`, `DecoyTask`, `IntrusionEvent`).
- **`crates/inference-api/`** — Rust `axum` microservice for Cloud Run: parses Nmap XML (`quick-xml`), constructs a directed property graph (`petgraph`), runs ONNX Runtime (`ort`) edge inference, computes top-$k$ lateral-movement paths via Dijkstra/Yen's algorithm using edge weight $w = -\ln(\max(p, 10^{-6}))$, updates `topology/current`, and dispatches decoy tasks to `decoys/`.
- **`crates/edge-agent/`** — Standalone Rust daemon (`tokio` + `bollard` + `firestore`) that reconciles `decoys/` tasks (`PENDING_DEPLOY`, `TORN_DOWN`), spawns 128 MB RAM-capped honeypot containers, streams structured JSON stdout logs, and writes `IntrusionEvent` records to `intrusion_logs/`.
- **`honeypot-images/`** — Lightweight Python deception services (`ssh-cowrie`, `mock-admin-api`, `fake-postgres`) emitting single-line JSON events to `stdout`.
- **`frontend/`** — Strict TypeScript + React (`Vite`, `Tailwind CSS`, `@xyflow/react`) analyst dashboard configured for Vercel with Firebase Auth and Firestore `onSnapshot` listeners.
- **`firebase/`** — Firestore RBAC security rules (`firestore.rules`), composite indexes, and emulator configuration.

## Shared Data Contract

| Collection | Document | Key Fields |
|---|---|---|
| `scans/{scanId}` | `ScanRecord` | `scanId`, `nodeCount`, `edgeCount`, `criticalPathCount`, `dispatchedDecoys`, `ingestedAt` |
| `topology/current` | `TopologySnapshot` | `updatedAt`, `nodes[]`, `edges[]`, `criticalPaths[]` |
| `decoys/{decoyId}` | `DecoyTask` | `decoyId`, `template`, `targetChokeNodeId`, `bindHost`, `bindPort`, `status`, `containerId`, `createdAt` |
| `intrusion_logs/{eventId}` | `IntrusionEvent` | `eventId`, `decoyId`, `attackerIp`, `protocol`, `credentialsTried[]`, `payload`, `severity`, `timestamp` |

## Local Development

```bash
cp .env.example .env

pip install -r ml-trainer/requirements.txt
python ml-trainer/train.py && python ml-trainer/export_onnx.py

cargo check --workspace
cargo run --package inference-api

docker build -t deceptigraph/ssh-cowrie:latest honeypot-images/ssh-cowrie
docker build -t deceptigraph/mock-admin-api:latest honeypot-images/mock-admin-api
docker build -t deceptigraph/fake-postgres:latest honeypot-images/fake-postgres
cargo run --package edge-agent

npm --prefix frontend ci
npm --prefix frontend run dev
```

Simulate an enterprise scan and lateral-movement probe against running services:

```bash
bash fixtures/simulate_lateral_move.sh
```

## Cloud Run Deployment (`inference-api`)

Ensure `crates/inference-api/artifacts/deceptigraph.onnx` exists, then deploy the multi-stage distroless container:

```bash
gcloud builds submit --tag gcr.io/${GOOGLE_CLOUD_PROJECT}/deceptigraph-api -f crates/inference-api/Dockerfile .

gcloud run deploy deceptigraph-api \
  --image gcr.io/${GOOGLE_CLOUD_PROJECT}/deceptigraph-api \
  --region us-central1 \
  --platform managed \
  --allow-unauthenticated \
  --set-env-vars FIREBASE_PROJECT_ID=${FIREBASE_PROJECT_ID},TOP_K_PATHS=3,AUTO_DEPLOY_THRESHOLD=0.65
```

## Firebase Deployment

```bash
firebase deploy --only firestore:rules,firestore:indexes --project ${FIREBASE_PROJECT_ID}
```

## Vercel Deployment (`frontend`)

1. Update the destination URL in `frontend/vercel.json` with your deployed Cloud Run URL.
2. Configure `VITE_FIREBASE_*` environment variables in Vercel project settings.
3. Build and deploy:

```bash
npm --prefix frontend run build
vercel --prod --cwd frontend
```
