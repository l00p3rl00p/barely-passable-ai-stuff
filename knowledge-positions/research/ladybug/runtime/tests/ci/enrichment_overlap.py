#!/usr/bin/env python3
"""Calls made while the background enrichment worker runs must be answered, not refused.
Usage: enrichment_overlap.py JITK_LADYBUG"""
import sys
import time
from concurrent.futures import ThreadPoolExecutor

from owner import Owner

owner = Owner(sys.argv[1]).start()
try:
    # Enough sections that enrichment takes several batches.
    text = "".join(f"## Section {n}\n\nPosition {n} relates proximity {n % 97} to resonance {n % 89} in document {f}.\n\n" for f in (0,) for n in range(3000))
    for number in range(4):
        (owner.root / f"big{number}.md").write_text(text.replace("document 0", f"document {number}"))
    scan = owner.call("scan_ladybug", {"scope": owner.scope(), "sources": ["."]})
    assert scan["outcome"] == "completed", scan
    states, refused, calls = set(), [], 0
    deadline = time.time() + 240

    def one(number):
        # One writer among the readers: a shared handle must not turn the file lock into a write conflict.
        if number == 0:
            (owner.root / f"small{calls}.md").write_text(f"# Small {calls}\n\nA write during enrichment.\n")
            written = owner.call("scan_ladybug", {"scope": owner.scope(), "sources": [f"small{calls}.md"]})
            if written.get("outcome") not in (None, "completed", "no_op"):
                return {"rpc_error": {"message": f"write during enrichment: {written.get('outcome')} {written.get('errors')}"}}
            return written
        if number % 2:
            return owner.call("search_ladybug", {"scope": owner.scope(), "query": "resonance", "method": "exact"})
        return owner.call("status_ladybug", {"scope": owner.scope(), "mode": "summary"})

    with ThreadPoolExecutor(8) as pool:
        while time.time() < deadline:
            for answer in pool.map(one, range(16)):
                calls += 1
                if "rpc_error" in answer:
                    refused.append(answer["rpc_error"]["message"])
                elif "deterministic_enrichment" in answer.get("data", {}):
                    states.add(answer["data"]["deterministic_enrichment"]["state"])
            if states & {"completed", "no_op", "partial", "failed", "unknown"}:
                break
            time.sleep(0.05)
    print(f"calls={calls} refused={len(refused)} enrichment_states={sorted(states)}")
    for message in sorted(set(refused)):
        print("refusal:", message)
    assert not refused, "calls were refused while enrichment ran"
    assert states & {"running", "waiting", "pending"}, "enrichment never overlapped a call: the check proved nothing"
    assert "completed" in states, states
    print("OK")
finally:
    owner.stop()
    print(owner.log()[-2000:])
