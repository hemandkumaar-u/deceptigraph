import datetime
import json
import os
import socket
import threading

HOST = "0.0.0.0"
PORT = int(os.environ.get("PORT", "2222"))
BANNER = b"SSH-2.0-OpenSSH_8.4p1 Ubuntu-6ubuntu2.1\r\n"


def emit_event(attacker_ip: str, creds: list[str], payload: str, severity: str) -> None:
    record = {
        "attackerIp": attacker_ip,
        "protocol": "ssh",
        "credentialsTried": creds,
        "payload": payload[:512],
        "severity": severity,
        "timestamp": datetime.datetime.now(datetime.timezone.utc).isoformat(),
    }
    print(json.dumps(record), flush=True)


def handle_client(conn: socket.socket, addr: tuple[str, int]) -> None:
    attacker_ip = addr[0]
    try:
        conn.settimeout(5.0)
        conn.sendall(BANNER)
        raw = conn.recv(2048).decode("utf-8", errors="replace").strip()
        creds = []
        if ":" in raw:
            creds.append(raw.split()[0])
            severity = "critical"
        elif raw:
            severity = "high"
        else:
            severity = "medium"
        emit_event(attacker_ip, creds, raw or "banner-probe", severity)
        conn.sendall(b"Permission denied (publickey,password).\r\n")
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
