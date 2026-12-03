"""Mock Narrative Loom: nhận bài và gọi webhook backend với nội dung cố định."""

import json
import os
import urllib.request
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer


class Handler(BaseHTTPRequestHandler):
    def do_POST(self):
        length = int(self.headers.get("Content-Length", "0"))
        raw = self.rfile.read(length) if length else b"{}"
        body = json.loads(raw.decode() or "{}")
        payload = {
            "type": "pipeline_done",
            "task_id": body.get("task_id"),
            "world_id": body.get("world_id") or 0,
            "social_post_id": body.get("social_post_id"),
            "final_prose": "Harbor remembers.",
            "tick_start": 0,
            "tick_end": 0,
        }
        secret = os.environ.get("LOOM_SHARED_SECRET", "")
        url = os.environ["BACKEND_WEBHOOK_URL"]
        request = urllib.request.Request(
            url,
            data=json.dumps(payload).encode(),
            headers={"Content-Type": "application/json", "X-Loom-Secret": secret},
        )
        with urllib.request.urlopen(request, timeout=10) as response:
            response.read()
        self.send_response(202)
        self.send_header("content-type", "application/json")
        self.end_headers()
        self.wfile.write(b'{"ok":true}')

    def log_message(self, fmt, *args):
        return


if __name__ == "__main__":
    ThreadingHTTPServer(("0.0.0.0", 8001), Handler).serve_forever()
