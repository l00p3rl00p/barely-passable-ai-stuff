import re
import sys

from lb import q

text = open(sys.argv[1] if len(sys.argv) > 1 else "").read()
for stmt in re.sub(r"(?m)^\s*//.*$", "", text).split(";"):
    if stmt.strip():
        print(q(stmt.strip(), tool="write"))
print(q("CALL show_tables() RETURN *"))
for e in ["OPTIONAL MATCH (k:Probe {id:'nope'}) WHERE true SET k.s = $v0 WITH count(*) AS n0 OPTIONAL MATCH (k:Probe {id:'a'}) WHERE true AND k.n = 3 SET k.s = $v1, k.v = $v2 WITH count(*) AS n1 OPTIONAL MATCH (k:Probe {id:'a'}) WHERE true AND k.n = 99 SET k.s = $v0 WITH count(*) AS n2 RETURN 1 AS one"]:
    print(q(e, {"v0": "wrong", "v1": "right \"'\\ é", "v2": [0.25, 0.1]}, tool="write"))
    print(q("MATCH (k:Probe) RETURN k.id, k.s, k.v"))
