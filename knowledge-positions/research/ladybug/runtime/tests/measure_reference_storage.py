"""Review F3 storage measurement: admit the pinned A2A paper in reference mode into a fresh disposable
JITK_HOME. Usage: python measure_reference_storage.py BINARY ANCHOR_DB_COPY NEW_HOME ORIGINALS_DIR; then
JITK_MEASURE_DB=NEW_HOME/databases/kp-meas/kp-meas.lbdb cargo test --release storage_measure -- --ignored --nocapture"""
import json, os, shutil, subprocess, sys
BIN, SRC, HOME, ORIG = sys.argv[1:5]
shutil.rmtree(HOME, ignore_errors=True); a = os.path.join(HOME, "databases", "jitk-a2a", "jitk-a2a.lbdb"); os.makedirs(os.path.dirname(a)); shutil.copy2(SRC, a)
URL = "https://raw.githubusercontent.com/l00p3rl00p/barely-passable-ai-stuff/619967d69283f9cec844affeabcf95025f01371a/knowledge-positions/research/A2A-PAPER-II-TEMPORAL-IMPLEMENTATION.md"
msgs = [{"jsonrpc": "2.0", "id": 0, "method": "initialize", "params": {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "m", "version": "0"}}},
        {"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": "native_create_database_ladybug", "arguments": {"name": "kp-meas", "confirm": True, "root": ORIG}}},
        {"jsonrpc": "2.0", "id": 2, "method": "tools/call", "params": {"name": "scan_ladybug", "arguments": {"scope": {"project": "kp-meas"}, "sources": [URL], "source_mode": "reference"}}}]
p = subprocess.run([BIN, "mcp"], env={**os.environ, "JITK_HOME": HOME, "JITK_DB": a, "JITK_MCP_WORKSPACE": "1"}, input="".join(json.dumps(m) + "\n" for m in msgs), capture_output=True, text=True, timeout=600)
print(p.stdout.splitlines()[-1][:600])
