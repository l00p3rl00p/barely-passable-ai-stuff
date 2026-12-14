"""Installation artifact integrity; real model test requires the pinned files."""
import os
from pathlib import Path
import shutil
import sys
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from model_artifact import (MODEL_DIGEST, MODEL_FILES, model_space, configure_runtime,
                            model_path, provision, verify)


class ModelArtifactTest(unittest.TestCase):
    def test_incomplete_artifact_fails_closed(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = model_path(tmp)
            path.mkdir(parents=True)
            (path / "config.json").write_text("{}")
            with self.assertRaises(ValueError):
                provision(tmp)
            self.assertEqual((path / "config.json").read_text(), "{}")

    @unittest.skipUnless(os.getenv("JITK_TEST_MODEL_PATH"), "real pinned local artifact required")
    def test_verified_artifact_offline_and_runtime(self):
        source = Path(os.environ["JITK_TEST_MODEL_PATH"])
        verify(source)
        with tempfile.TemporaryDirectory() as tmp:
            path = model_path(tmp)
            path.parent.mkdir(parents=True)
            shutil.copytree(source, path)
            # Existing verified artifact is reused by the installer and
            # selected by the installed entry point without a network request.
            self.assertEqual(provision(tmp), path)
            keys = ("JITK_LADYBUG_MODEL_PATH", "JITK_LADYBUG_MODEL_DIGEST")
            saved = {key: os.environ.pop(key, None) for key in keys}
            try:
                configure_runtime(tmp)
                self.assertEqual(os.environ[keys[0]], str(path))
                self.assertEqual(os.environ[keys[1]], MODEL_DIGEST)
                from proximity_candidates import configured_model
                model = configured_model()
                self.assertEqual(model.space, model_space())
                result = model.encode(["network switch address"])[0]
                self.assertEqual(result["status"], "known")
                self.assertEqual(result["dimensions"], 256)
                # A corrupt existing artifact must never be silently accepted
                # or replaced by a different remote model.
                with (path / "config.json").open("ab") as stream:
                    stream.write(b" ")
                with self.assertRaises(ValueError):
                    provision(tmp)
            finally:
                for key, value in saved.items():
                    os.environ.pop(key, None)
                    if value is not None:
                        os.environ[key] = value


if __name__ == "__main__":
    unittest.main()
