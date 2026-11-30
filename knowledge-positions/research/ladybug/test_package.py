import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from package import HERE
from update import FILES

class PackageTest(unittest.TestCase):
    def test_package_independent_of_cwd(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            release = root / 'release'
            subprocess.run([sys.executable, str(HERE / 'package.py'), '--package-only', '--output', str(release)], cwd=root, check=True)
            for name in FILES:
                self.assertTrue((release / name).is_file(), name)
            for skill in ('knowledge-positions', 'knowledge-positions-ladybug'):
                self.assertTrue((release / 'skills' / skill / 'SKILL.md').is_file())
            self.assertFalse((release / 'jitk-info').exists())
            self.assertFalse((release / '.venv').exists())
            self.assertFalse(list(release.rglob('*.lbdb')))
            subprocess.run([sys.executable, str(release / 'install.py'), '--help'], cwd=root, check=True, stdout=subprocess.DEVNULL)

if __name__ == '__main__':
    unittest.main()
