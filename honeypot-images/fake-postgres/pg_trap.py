import datetime
import json
import os
import socket
import struct
import threading

HOST = "0.0.0.0"
PORT = int(os.environ.get("PORT", "5432"))


def emit_event(attacker_ip: str, creds: list[str], payload: str, severity: str) -> None:
    record = {
        "attackerIp": attacker_ip,
        "protocol": "postgresql",
        "credentialsTried": creds,
        "payload": payload[:512],
        "severity": severity,
        "timestamp": datetime.datetime.now(datetime.timezone.utc).isoformat(),
    }
    print(json.dumps(record), flush=True)


def parse_startup_params(data: bytes) -> dict[str, str]:
    params: dict[str, str] = {}
    if len(data) < 8:
        return params
    parts = data[8:].decode("utf-8", errors="replace").split("\x00")
    for idx in range(0, len(parts) - 1, 2):
        key = parts[idx].strip()
        val = parts[idx + 1].strip()
        if key:
            params[key] = val
    return params


def build_auth_error(message: str) -> bytes:
    body = b"SFATAL\x00C28P01\x00M" + message.encode("utf-8") + b"\x00\x00"
    return b"E" + struct.pack("!I", len(body) + 4) + body


def handle_client(conn: socket.socket, addr: tuple[str, int]) -> None:
    attacker_ip = addr[0]
    try:
        conn.settimeout(5.0)
        data = conn.recv(4096)
        params = parse_startup_params(data)
        user = params.get("user", "")
        db = params.get("database", "")
        creds = [f"{user}@{db}"] if user else []
        payload = json.dumps(params) if params else data[:128].decode("latin1", errors="replace")
        severity = "critical" if user in {"postgres", "admin", "root"} else "high"
        emit_event(attacker_ip, creds, payload or "pg-probe", severity)
        conn.sendall(build_auth_error("password authentication failed"))
    except OSError:
        emit_event(attacker_ip, [], "connection-reset", "low")
    finally:
        conn.close()


def main() -> None:
    with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as srv:
        srv.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
        srv.bind((HOST, PORT))
        srv.listen(64)
        while True:
            conn, addr = srv.accept()
            thread = threading.Thread(target=handle_client, args=(conn, addr), daemon=True)
            thread.start()


if __name__ == "__main__":
    main()
