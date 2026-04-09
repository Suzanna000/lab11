"""Минимальный HTTP-сервис для ЛР11: health и обмен через /data."""
import os
from http.server import BaseHTTPRequestHandler, HTTPServer

DATA_DIR = os.environ.get("DATA_DIR", "/data")
SHARED_FILE = os.path.join(DATA_DIR, "exchange.txt")
SERVICE = os.environ.get("SERVICE_NAME", "python")


class Handler(BaseHTTPRequestHandler):
    def log_message(self, format, *args):
        pass

    def do_GET(self):
        if self.path == "/health":
            self._send(200, b"ok")
            return
        if self.path == "/data" or self.path.startswith("/data?"):
            try:
                if os.path.isfile(SHARED_FILE):
                    with open(SHARED_FILE, encoding="utf-8") as f:
                        body = f.read().encode("utf-8")
                else:
                    body = b"(empty)"
            except OSError:
                body = b"(read error)"
            self._send(200, body)
            return
        msg = f"{SERVICE} — используйте /health, /data, POST /write".encode()
        self._send(200, msg)

    def do_POST(self):
        if self.path != "/write":
            self._send(404, b"not found")
            return
        length = int(self.headers.get("Content-Length", "0") or "0")
        raw = self.rfile.read(length) if length else b""
        text = raw.decode("utf-8", errors="replace")
        os.makedirs(DATA_DIR, exist_ok=True)
        try:
            with open(SHARED_FILE, "a", encoding="utf-8") as f:
                f.write(f"[{SERVICE}] {text}\n")
            self._send(200, b"written")
        except OSError:
            self._send(500, b"write error")

    def _send(self, code: int, body: bytes):
        self.send_response(code)
        self.send_header("Content-Type", "text/plain; charset=utf-8")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)


def main():
    port = int(os.environ.get("PORT", "5000"))
    os.makedirs(DATA_DIR, exist_ok=True)
    server = HTTPServer(("0.0.0.0", port), Handler)
    server.serve_forever()


if __name__ == "__main__":
    main()
