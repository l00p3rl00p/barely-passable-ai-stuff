"""Exercise the real bootstrap's release choice with a real disposable Git repo.

Deliberately stop at the installer action check; the separate full installer
ORT exercises actual dependency install, native DB, skills and registration.
"""
import os
from pathlib import Path
import subprocess
import tempfile
import unittest

INSTALLER = Path(__file__).resolve().parents[1] / "install.sh"
REPOSITORY = "https://github.com/l00p3rl00p/barely-passable-ai-stuff.git"


class ReleaseSelectionTest(unittest.TestCase):
    def setUp(self):
        self.room = tempfile.TemporaryDirectory()
        self.addCleanup(self.room.cleanup)
        self.root = Path(self.room.name)
        self.repo = self.root / "repo"
        self.home = self.root / "home"
        self.home.mkdir()
        self.state = self.root / "must-not-exist"
        self.env = dict(os.environ, HOME=str(self.home), JITK_HOME=str(self.state),
                        JITK_DATABASE_ACTION="deliberately_invalid",
                        GIT_CONFIG_COUNT="1", GIT_CONFIG_KEY_0=f"url.{self.repo.as_uri()}.insteadOf",
                        GIT_CONFIG_VALUE_0=REPOSITORY)
        for key in ("JITK_RELEASE_REF", "JITK_EXPECTED_RELEASE_REVISION"):
            self.env.pop(key, None)
        self.git("init", "-q", "-b", "main", str(self.repo), cwd=self.root)
        self.git("config", "user.name", "Release selection test")
        self.git("config", "user.email", "release-test@example.invalid")
        (self.repo / "release").write_text("stable\n")
        self.git("add", ".")
        self.git("commit", "-qm", "stable")
        self.main = self.git("rev-parse", "HEAD")
        self.git("checkout", "-qb", "candidate")
        (self.repo / "release").write_text("candidate\n")
        self.git("commit", "-qam", "candidate")
        self.candidate = self.git("rev-parse", "HEAD")

    def git(self, *args, cwd=None):
        return subprocess.check_output(["git", *args], cwd=cwd or self.repo,
                                       env=self.env, text=True).strip()

    def bootstrap(self, **settings):
        result = subprocess.run(["bash", str(INSTALLER)], cwd=self.root,
                                env=dict(self.env, **settings), text=True,
                                capture_output=True, timeout=30)
        self.assertNotEqual(result.returncode, 0)
        self.assertFalse(self.state.exists(), result.stdout + result.stderr)
        return result.stdout + result.stderr

    def test_default_and_explicit_selection(self):
        for settings, sha in (({}, self.main),
                              ({"JITK_RELEASE_REF": self.candidate}, self.candidate),
                              ({"JITK_RELEASE_REF": "refs/heads/candidate"}, self.candidate)):
            with self.subTest(settings=settings):
                result = self.bootstrap(**settings)
                self.assertIn("Selected release: " + sha, result)
                self.assertIn("invalid selection", result)

    def test_invalid_selection_does_not_fall_back(self):
        for ref in ("", "--bad", "+refs/heads/main", "refs/heads/*",
                    "refs/heads/nonexistent"):
            with self.subTest(ref=ref):
                result = self.bootstrap(JITK_RELEASE_REF=ref)
                self.assertNotIn("Selected release:", result)

    def test_wrong_expected_revision_fails_closed(self):
        result = self.bootstrap(JITK_RELEASE_REF=self.candidate,
                                JITK_EXPECTED_RELEASE_REVISION=self.main)
        self.assertIn("Release revision does not match", result)
        self.assertNotIn("Selected release:", result)


if __name__ == "__main__":
    unittest.main()
