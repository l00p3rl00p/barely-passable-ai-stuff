# Ladybug through ladybug-mcp, on a copy of the database.
import sys, pathlib
S = pathlib.Path(__file__).resolve().parent.parent
sys.path.insert(0, str(S / "r3-mvp/run")); import lm
lm.M = S / "r3m"; (lm.M / "logs").mkdir(exist_ok=True)
def server():
    return lm.Server(str(S / "r3-mac/art/ladybug-mcp-macos-arm64/ladybug-mcp"), str(S / "r3m/lb/documents.lbdb"), "lb.log")
