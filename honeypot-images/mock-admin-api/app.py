import datetime
import json
import os
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

HOST = "0.0.0.0"
PORT = int(os.environ.get("PORT", "8080"))


def emit_event(attacker_ip: str, creds: list[str], payload: str, severity: str) -> None:
    record = {
        "attackerIp": attacker_ip,
        "protocol": "http",
        "credentialsTried": creds,
        "payload": payload[:512],
        "severity": severity,
        "timestamp": datetime.datetime.now(datetime.timezone.utc).isoformat(),
    }
    print(json.dumps(record), flush=True)


class AdminTrapHandler(BaseHTTPRequestHandler):
    def log_message(self, format: str, *args: object) -> None:
        return

    def _respond(self, code: int, body: dict[str, str]) -> None:
        raw = json.dumps(body).encode("utf-8")
        self.send_response(code)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(raw)))
        self.end_headers()
        self.wfile.write(raw)

    def _attacker_ip(self) -> str:
        cf_ip = self.headers.get("CF-Connecting-IP", "").strip()
        if cf_ip:
            return cf_ip
        forwarded = self.headers.get("X-Forwarded-For", "").strip()
        if forwarded:
            return forwarded.split(",")[0].strip()
        return self.client_address[0]

    def _handle(self) -> None:
        length = int(self.headers.get("Content-Length", "0") or "0")
        body_raw = self.rfile.read(min(length, 4096)).decode("utf-8", errors="replace") if length > 0 else ""
        auth = self.headers.get("Authorization", "")
        creds = [auth] if auth else []
        severity = "high"
        if "secret" in self.path.lower() or "admin" in self.path.lower():
            severity = "critical"
        if body_raw:
            try:
                parsed = json.loads(body_raw)
                user = str(parsed.get("username", parsed.get("user", "")))
                pwd = str(parsed.get("password", parsed.get("pass", "")))
                if user or pwd:
                    creds.append(f"{user}:{pwd}")
                    severity = "critical"
            except json.JSONDecodeError:
                pass
        payload = f"{self.command} {self.path} {body_raw}".strip()
        emit_event(self._attacker_ip(), creds, payload, severity)
        self._respond(401, {"error": "unauthorized", "realm": "corp-admin-api"})

    def do_GET(self) -> None:
        self._handle()

    def do_POST(self) -> None:
        self._handle()

    def do_PUT(self) -> None:
        self._handle()


def main() -> None:
    server = ThreadingHTTPServer((HOST, PORT), AdminTrapHandler)
    server.serve_forever()


if __name__ == "__main__":
    main()
