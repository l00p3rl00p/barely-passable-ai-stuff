#!/usr/bin/env python3
"""Construct a directly OKF-compatible knowledge concept from a native observation."""
import hashlib
import json
import math
import re
from collections import Counter

def construct(text, native):
    raw = text.encode("utf-8")
    digest = hashlib.sha256(raw).hexdigest()
    terms = Counter(re.findall(r"\w+", text.lower()))
    vector = [0] * 512
    for word, count in terms.items():
        h = hashlib.sha256(word.encode()).digest()
        vector[int.from_bytes(h[:4], "big") % 512] += count * (1 if h[4] % 2 else -1)
    norm = math.hypot(*vector)
    vector = [v / norm for v in vector] if norm else vector
    identity = native["identity"]
    return {
        "type": "SourceUnit", "title": identity,
        "x-ukc": {
            "id": identity, "kind": native["kind"],
            "source": {"key": native["source"], "version": "sha256:" + digest},
            "location": {"path": native["path"], "spans": [{"unit": "utf8_byte", "start": 0, "end": len(raw)}]},
            "relations": [{"source": identity, "target": target, "relation": relation, "direction": "out", "qualification": "illustrative_fixture"} for relation, target in native["edges"]],
            "proximity": [{"space": "lexical-hash-512", "vector": vector, "terms": dict(terms)}],
            "resonance": {"activation_history": [], "reinforcement_history": [], "observed_outcomes": []},
            "native": native,
            "evidence": {"span_sha256": digest}
        }
    }

def serialize(concept, text):
    return "---\n" + json.dumps(concept, ensure_ascii=False, indent=2, allow_nan=False) + "\n---\n" + text

def example():
    text = "Those are not knowledge positions. Those are graphs."
    native = {"identity": "prompt_3", "kind": "paragraph", "source": "illustrative_conversation",
              "path": ["conversation", "user_message", "paragraph"],
              "edges": [["contained_in", "user_message"], ["authored_by", "human"], ["responds_to", "preceding_assistant_message"]],
              "other": {"fixture_native_attribute": ["unchanged", 7, None]}}
    concept = construct(text, native)
    document = serialize(concept, text)
    _, header, body = document.split("---\n", 2)
    assert json.loads(header) == concept
    assert body.encode() == text.encode()
    assert concept["x-ukc"]["native"] == native
    assert len(concept["x-ukc"]["proximity"][0]["vector"]) == 512
    return document

if __name__ == "__main__":
    print(example(), end="")
