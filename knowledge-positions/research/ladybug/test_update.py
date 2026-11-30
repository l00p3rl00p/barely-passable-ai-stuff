import shutil
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch
from update import FILES, update

class CompatibleUpdate(unittest.TestCase):
    def test_order_and_rollback(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            source = Path(__file__).resolve().parent
            target = root / 'install'
            target.mkdir()
            for name in FILES:
                if name != 'update.py':
                    shutil.copy2(source / name, target / name)
            old = (target / 'retrieval.py').read_bytes() + b'\n# old release\n'
            (target / 'retrieval.py').write_bytes(old)
            db = target / 'existing.lbdb'
            db.write_bytes(b'untouched')
            skills = root / 'skills'
            calls = []
            def command(cmd):
                calls.append(cmd)
                if cmd == 'stop' and len(calls) == 1:
                    self.assertEqual((target / 'retrieval.py').read_bytes(), old)
                if cmd == 'verify':
                    self.assertEqual((target / 'retrieval.py').read_bytes(), (source / 'retrieval.py').read_bytes())
                    self.assertTrue((skills / 'knowledge-positions-ladybug' / 'SKILL.md').is_file())
                    raise RuntimeError('probe failure')
            with patch('update.run', side_effect=command):
                with self.assertRaisesRegex(RuntimeError, 'probe failure'):
                    update(source, target, 'stop', 'start', 'verify', [skills])
            self.assertEqual(calls, ['stop', 'start', 'verify', 'stop', 'start'])
            self.assertEqual((target / 'retrieval.py').read_bytes(), old)
            self.assertEqual(db.read_bytes(), b'untouched')
            self.assertFalse((target / 'update.py').exists())
            self.assertFalse((skills / 'knowledge-positions-ladybug' / 'SKILL.md').exists())
            with patch('update.run') as run:
                update(source, target, 'stop', 'start', 'verify', [skills])
                self.assertEqual([c.args[0] for c in run.call_args_list], ['stop','start','verify'])
            self.assertEqual((target / 'retrieval.py').read_bytes(), (source / 'retrieval.py').read_bytes())
            (target / 'requirements.txt').write_text('different dependency')
            with patch('update.run') as run:
                with self.assertRaisesRegex(ValueError, 'requirements.txt changed'):
                    update(source, target, 'stop', 'start', 'verify')
                run.assert_not_called()
            self.assertEqual(db.read_bytes(), b'untouched')

if __name__ == '__main__':
    unittest.main()
