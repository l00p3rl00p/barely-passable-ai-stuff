"""Start ladybug-mcp on a database and send queries to it over MCP HTTP."""
import json, os, pathlib, socket, subprocess, time, urllib.request
M = pathlib.Path(os.environ["M"])
class Server:
    def __init__(self, binary, db, log):
        s = socket.socket(); s.bind(("127.0.0.1", 0)); self.port = s.getsockname()[1]; s.close()
        self.log = M / "logs" / log
        self.p = subprocess.Popen([binary, "--db-path", db, "--port", str(self.port)], stderr=open(self.log, "a"))
        for _ in range(600):
            try: socket.create_connection(("127.0.0.1", self.port), 1).close(); return
            except OSError:
                assert self.p.poll() is None, self.log.read_text()[-2000:]
                time.sleep(0.2)
        raise SystemExit("no server")
    def call(self, tool, query):
        body = json.dumps({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": tool, "arguments": {"query": query}}}).encode()
        h = {"Content-Type": "application/json", "Accept": "application/json, text/event-stream"}
        with urllib.request.urlopen(urllib.request.Request(f"http://127.0.0.1:{self.port}/mcp", body, h), timeout=300) as r:
            res = json.load(r)["result"]
        return res["isError"], res["content"][0]["text"]
    def stop(self):
        self.p.terminate(); self.p.wait(60)
