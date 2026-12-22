#!/usr/bin/env bash
set -euo pipefail

API_URL="${API_URL:-http://localhost:8080}"
SSH_HOST="${SSH_HOST:-127.0.0.1}"
SSH_PORT="${SSH_PORT:-2222}"
ADMIN_URL="${ADMIN_URL:-http://127.0.0.1:8088}"
PG_HOST="${PG_HOST:-127.0.0.1}"
PG_PORT="${PG_PORT:-5432}"

curl -sf -X POST "${API_URL}/api/scans" \
  -H "Content-Type: application/xml" \
  --data-binary @fixtures/sample_enterprise_scan.xml || true

printf "admin:root\n" | nc -w 2 "${SSH_HOST}" "${SSH_PORT}" || true

curl -sf -X POST "${ADMIN_URL}/api/v1/login" \
  -H "Content-Type: application/json" \
  -d '{"username":"admin","password":"SuperSecret123"}' || true

curl -sf "${ADMIN_URL}/api/v1/secrets" \
  -H "Authorization: Bearer forged-token" || true

printf '\x00\x00\x00\x20\x00\x03\x00\x00user\x00postgres\x00database\x00prod\x00\x00' | nc -w 2 "${PG_HOST}" "${PG_PORT}" || true
