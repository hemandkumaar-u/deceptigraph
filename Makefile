.PHONY: train export ml check build-frontend build-honeypots build-api deploy-api deploy-frontend deploy-rules simulate

train:
	python ml-trainer/train.py

export:
	python ml-trainer/export_onnx.py

ml: train export

check:
	cargo check --workspace

build-frontend:
	npm --prefix frontend ci
	npm --prefix frontend run build

build-honeypots:
	docker build -t deceptigraph/ssh-cowrie:latest honeypot-images/ssh-cowrie
	docker build -t deceptigraph/mock-admin-api:latest honeypot-images/mock-admin-api
	docker build -t deceptigraph/fake-postgres:latest honeypot-images/fake-postgres

build-api:
	docker build -t deceptigraph/inference-api:latest -f crates/inference-api/Dockerfile .

deploy-api:
	gcloud run deploy deceptigraph-api --source . --dockerfile crates/inference-api/Dockerfile --region us-central1 --allow-unauthenticated

deploy-frontend:
	npm --prefix frontend run build
	vercel --prod --cwd frontend

deploy-rules:
	firebase deploy --only firestore:rules,firestore:indexes --project $(FIREBASE_PROJECT_ID)

simulate:
	bash fixtures/simulate_lateral_move.sh
