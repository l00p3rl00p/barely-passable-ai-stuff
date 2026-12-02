"""Candidate Touch 1 proximity encoders; no storage, no network, no LLM.

These are derived-access profiles, not additional knowledge identities.
Keep the release lexical profile unchanged until native integration passes.
"""
from collections import Counter
from hashlib import blake2b, sha256
import math
import re
from pathlib import Path
from importlib.metadata import version

LEXICAL_SPACE = "ladybug-lexical-ngram-blake2b-512-v1"
DIMENSIONS = 512

def _normalize(values):
    norm = math.sqrt(sum(float(v)*float(v) for v in values))
    return [float(v)/norm for v in values] if norm else None

def lexical_ngram(text):
    """Signed word, word-bigram and boundary character trigram hashing."""
    words = re.findall(r"\w+", text.casefold())
    features = Counter(("w:"+word) for word in words)
    features.update("b:"+a+" "+b for a,b in zip(words,words[1:]))
    for word in words:
        token = "^"+word+"$"
        features.update("c:"+token[i:i+3] for i in range(len(token)-2))
    values = [0.0]*DIMENSIONS
    for term,count in features.items():
        h = blake2b(term.encode(),digest_size=8).digest()
        # Weights are part of the immutable profile.
        weight = {"w":1.0,"b":0.5,"c":0.25}[term[0]]
        values[int.from_bytes(h[:4],"little")%DIMENSIONS] += weight*count*(1 if h[4]&1 else -1)
    return _normalize(values)

def lexical_profile(text):
    vector = lexical_ngram(text)
    return {"status":"known" if vector else "unknown","space":LEXICAL_SPACE,
            "encoder":"blake2b signed weighted word/bigram/boundary trigram counts; Unicode casefold; L2",
            "dimensions":DIMENSIONS,"normalization":"l2","dtype":"float32",
            "input_sha256":sha256(text.encode()).hexdigest(),"vector":vector}

class StaticSemantic:
    """Local-only Model2Vec encoder, loaded explicitly from a pinned artifact."""
    def __init__(self, path, expected_digest):
        path = Path(path).resolve(strict=True)
        if not path.is_dir():
            raise ValueError("expected a local model directory")
        digest=sha256()
        for f in sorted(path.rglob("*")):
            if f.is_file() and not any(part.startswith(".") for part in f.relative_to(path).parts):
                rel=f.relative_to(path).as_posix().encode()
                digest.update(len(rel).to_bytes(8,"big")); digest.update(rel)
                digest.update(sha256(f.read_bytes()).digest())
        self.digest=digest.hexdigest()
        if self.digest != expected_digest:
            raise ValueError("model artifact digest mismatch")
        from model2vec import StaticModel
        self.model=StaticModel.from_pretrained(str(path),force_download=False,max_length=None)
        self.library_version=version("model2vec")
        self.space="ladybug-model2vec-"+self.library_version+"-"+self.digest
    def encode(self,texts):
        texts=list(texts)
        if not texts: return []
        vectors=self.model.encode(texts,max_length=None,normalize=False)
        result=[]
        for text,raw in zip(texts,vectors,strict=True):
            v=_normalize(raw)
            if v and not all(math.isfinite(x) for x in v):
                raise ValueError("nonfinite embedding")
            result.append({"status":"known" if v else "unknown","space":self.space,
                           "encoder":"model2vec "+self.library_version+" static local lookup; no truncation; artifact sha256:"+self.digest,
                           "dimensions":len(raw),"normalization":"l2","dtype":"float32",
                           "input_sha256":sha256(text.encode()).hexdigest(),"vector":v})
        return result

def cosine(a,b):
    if a["space"]!=b["space"] or a["dimensions"]!=b["dimensions"]:
        raise ValueError("incompatible proximity spaces")
    if a["status"]!="known" or b["status"]!="known":
        return None
    return sum(x*y for x,y in zip(a["vector"],b["vector"],strict=True))
