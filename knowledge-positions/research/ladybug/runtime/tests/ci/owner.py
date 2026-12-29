"""A real jitk-ladybug shared owner on a new database, for the CI checks. Nothing is mocked."""
import hashlib
import json
import os
import pathlib
import secrets
import socket
import subprocess
import tempfile
import time
import urllib.request


def free_port():
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        return s.getsockname()[1]


class Owner:
    """One new database under a new JITK_HOME, served over loopback HTTP."""

    def __init__(self, binary, env=None, name="documents"):
        self.binary = os.path.abspath(binary)
        self.home = pathlib.Path(tempfile.mkdtemp(prefix="jitk-ci-"))
        self.root = self.home / "originals"
        self.root.mkdir()
        self.name = name
        self.env = dict(os.environ, JITK_HOME=str(self.home), JITK_MCP_WORKSPACE="1", **(env or {}))
        self.log_path = self.home / "owner.log"
        self.process = None
        self._create()
        self.port = free_port()
        self.url = f"http://127.0.0.1:{self.port}/mcp"
        self.binding = hashlib.sha256(os.path.realpath(self.database).encode()).hexdigest()
        self.env["JITK_DB"] = self.database
        self.env["JITK_READ_MCP_TOKEN_BASE"] = str(self.home / "gateway")
        self.token_file = pathlib.Path(str(self.home / "gateway") + ".mcp-token")
        self.token_file.write_text(secrets.token_hex(32))
        self.token_file.chmod(0o600)

    def _create(self):
        """create a database bound to self.root through the MCP itself (stdio)."""
        made = subprocess.run([self.binary, "create-database", "anchor"], env=self.env, capture_output=True, text=True, check=True)
        anchor = next(str(p) for p in self.home.rglob("*.lbdb"))
        messages = [
            {"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "ci", "version": "1"}}},
            {"jsonrpc": "2.0", "method": "notifications/initialized", "params": {}},
            {"jsonrpc": "2.0", "id": 2, "method": "tools/call", "params": {"name": "native_create_database_ladybug", "arguments": {"name": self.name, "root": str(self.root), "confirm": True}}},
        ]
        child = subprocess.Popen([self.binary, "mcp"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, env=dict(self.env, JITK_DB=anchor), text=True)
        for message in messages:
            child.stdin.write(json.dumps(message) + "\n")
            child.stdin.flush()
            if "id" in message:
                reply = json.loads(child.stdout.readline())
        child.stdin.close()
        child.wait(60)
        assert reply["result"]["structuredContent"]["outcome"] == "completed", (made.stdout, reply)
        self.database = next(str(p) for p in self.home.rglob(f"{self.name}.lbdb"))

    def start(self, **env):
        with self.log_path.open("a") as log:
            self.process = subprocess.Popen([self.binary, "shared-service", str(self.port)], env=dict(self.env, **env), stderr=log, stdout=log)
        deadline = time.time() + 90
        while time.time() < deadline:
            if self.process.poll() is not None:
                break
            try:
                socket.create_connection(("127.0.0.1", self.port), 1).close()
                return self
            except OSError:
                time.sleep(0.2)
        raise SystemExit("owner did not start:\n" + self.log())

    def stop(self):
        if self.process and self.process.poll() is None:
            self.process.terminate()
            self.process.wait(60)

    def log(self):
        return self.log_path.read_text(errors="replace")[-6000:] if self.log_path.exists() else ""

    def headers(self):
        return {"Content-Type": "application/json", "Accept": "application/json, text/event-stream", "MCP-Protocol-Version": "2025-06-18",
                "Authorization": "Bearer " + self.token_file.read_text().strip(), "X-JITK-Database-Binding": self.binding}

    def rpc(self, method, params, timeout=300):
        body = json.dumps({"jsonrpc": "2.0", "id": 1, "method": method, "params": params}).encode()
        with urllib.request.urlopen(urllib.request.Request(self.url, data=body, headers=self.headers()), timeout=timeout) as response:
            return json.load(response)

    def call(self, tool, arguments, timeout=300):
        """The JITK envelope of one tool call; a JSON-RPC error is returned as {"rpc_error": ...}."""
        reply = self.rpc("tools/call", {"name": tool, "arguments": arguments}, timeout)
        if "error" in reply:
            return {"rpc_error": reply["error"]}
        return reply["result"].get("structuredContent") or reply["result"]

    def scope(self):
        return {"project": self.name}
