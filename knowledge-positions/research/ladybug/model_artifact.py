"""Provision the one immutable, pinned static semantic model at installation.

This module is intentionally stdlib-only. Download is explicit installer work;
the runtime never downloads or substitutes models. Existing verified installs
can be reused offline.
"""
import hashlib
import os
from pathlib import Path
import shutil
import sys
import tempfile
from urllib.request import Request, urlopen

MODEL_ID = "minishlab/potion-base-8M"
MODEL_REVISION = "bf8b056651a2c21b8d2565580b8569da283cab23"
MODEL_DIGEST = "e894d7bca4ea79148bc7294370eae5b1fee1e0deff4dad689c3e9729b41802b4"
MODEL_FILES = (
    "README.md", "config.json", "model.safetensors", "modules.json",
    "special_tokens_map.json", "tokenizer.json", "tokenizer_config.json",
)
def model_space():
    from importlib.metadata import version
    return "ladybug-model2vec-" + version("model2vec") + "-" + MODEL_DIGEST


def model_path(state):
    return Path(state) / "models" / "potion-base-8M" / MODEL_REVISION


def artifact_digest(path):
    # Exact same canonical length/path/content-hash encoding as StaticSemantic.
    path = Path(path)
    if path.is_symlink() or not path.is_dir():
        raise ValueError("Expected a real model artifact directory")
    if set(p.name for p in path.iterdir()) != set(MODEL_FILES):
        raise ValueError("Model artifact file set mismatch")
    digest = hashlib.sha256()
    for filename in sorted(MODEL_FILES):
        p = path / filename
        if p.is_symlink() or not p.is_file():
            raise ValueError("Model artifact must contain regular files")
        relative = filename.encode()
        with p.open("rb") as stream:
            item_digest = hashlib.file_digest(stream, "sha256").digest()
        digest.update(len(relative).to_bytes(8, "big"))
        digest.update(relative)
        digest.update(item_digest)
    return digest.hexdigest()


def verify(path):
    if artifact_digest(path) != MODEL_DIGEST:
        raise ValueError("Model artifact digest mismatch")
    return Path(path)


def provision(state):
    path = model_path(state)
    if path.exists() or path.is_symlink():
        # Never touch a previously verified local artifact, and never trust
        # an unverified or symlinked one. A corrupt artifact is explicit.
        return verify(path)
    path.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix=".provision-", dir=path.parent) as tmp:
        stage = Path(tmp) / "artifact"
        stage.mkdir()
        for filename in MODEL_FILES:
            url = f"https://huggingface.co/{MODEL_ID}/resolve/{MODEL_REVISION}/{filename}"
            req = Request(url, headers={"User-Agent": "jitk-ladybug-model-install/1"})
            with urlopen(req, timeout=120) as src, (stage / filename).open("xb") as dst:
                shutil.copyfileobj(src, dst)
        verify(stage)
        # The enclosing install lock serializes managed installation. Another
        # invocation reaching this path independently must not replace it.
        try:
            stage.rename(path)
        except FileExistsError:
            return verify(path)
    return verify(path)


def configure_runtime(state):
    """Use the installed artifact without a network request or fallback."""
    if "JITK_LADYBUG_MODEL_PATH" in os.environ or "JITK_LADYBUG_MODEL_DIGEST" in os.environ:
        return
    path = model_path(state)
    if path.is_dir():
        os.environ["JITK_LADYBUG_MODEL_PATH"] = str(path)
        os.environ["JITK_LADYBUG_MODEL_DIGEST"] = MODEL_DIGEST


if __name__ == "__main__":
    if len(sys.argv) != 2:
        raise SystemExit("Usage: model_artifact.py INSTALLATION_STATE")
    try:
        print(provision(Path(sys.argv[1])))
    except (OSError, ValueError) as error:
        raise SystemExit(f"Static model provisioning failed: {error}") from None
