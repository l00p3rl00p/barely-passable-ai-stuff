import os
import tempfile
import unittest
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(HERE))

from jitk_ladybug import Kit
from mcp_seam import Seam
from workspace import Workspace


class LocalRootAndDirScanTest(unittest.TestCase):
    def test_create_database_with_root_and_scan_directory(self):
        with tempfile.TemporaryDirectory() as tmp:
            base = Path(tmp)
            home = base / 'jitk_home'
            db_dir = home / 'databases'
            db_dir.mkdir(parents=True)

            anchor_root = base / 'anchor_src'
            anchor_root.mkdir()
            (anchor_root / 'a.txt').write_text('anchor')

            codex_root = base / 'Codecode'
            (codex_root / 'sub').mkdir(parents=True)
            (codex_root / 'one.txt').write_text('hello one')
            (codex_root / 'sub' / 'two.txt').write_text('hello two')

            outside_dir = base / 'outside'
            outside_dir.mkdir()
            (outside_dir / 'secret.txt').write_text('outside')

            old_home = os.environ.get('JITK_HOME')
            os.environ['JITK_HOME'] = str(home)
            try:
                anchor = Kit(db_dir / 'jitk-knowledge.lbdb', anchor_root, 'jitk-knowledge')
                ws = Workspace(anchor)
                seam = Seam(anchor, local_management=True, workspace=ws, workspace_local=True)

                # Invalid root fails cleanly
                bad = seam.invoke('create_database', {
                    'name': 'bad_db',
                    'root': str(base / 'does_not_exist'),
                    'confirm': True,
                })
                self.assertEqual(bad['outcome'], 'failed')
                self.assertEqual(bad['errors'][0]['code'], 'invalid_input')

                # Valid root binds the database to codex_root
                created = seam.invoke('create_database', {
                    'name': 'codex',
                    'root': str(codex_root),
                    'confirm': True,
                })
                self.assertEqual(created['outcome'], 'completed')
                self.assertTrue(created['data']['receipt']['created'])

                # Outside path is still rejected
                escaped = seam.invoke('scan', {
                    'scope': {'project': 'codex'},
                    'sources': [str(outside_dir / 'secret.txt')],
                    'request_id': 'req-escape',
                })
                self.assertEqual(escaped['outcome'], 'failed')
                self.assertEqual(escaped['errors'][0]['code'], 'invalid_scope')

                # Rescan still rejects directories
                rescan_dir = seam.invoke('rescan', {
                    'scope': {'project': 'codex'},
                    'sources': [str(codex_root / 'sub')],
                    'request_id': 'req-rescan-dir',
                })
                self.assertEqual(rescan_dir['outcome'], 'failed')
                self.assertEqual(rescan_dir['errors'][0]['code'], 'invalid_input')

                # Scan subdirectory via MCP
                sub_scan = seam.invoke('scan', {
                    'scope': {'project': 'codex'},
                    'sources': [str(codex_root / 'sub')],
                    'request_id': 'req-sub-scan',
                })
                self.assertEqual(sub_scan['outcome'], 'completed')
                self.assertEqual(sub_scan['data']['receipt']['sources_completed'], 1)

                # Scan bound root without explicit sources picks up remaining file
                root_scan = seam.invoke('scan', {
                    'scope': {'project': 'codex'},
                    'request_id': 'req-root-scan',
                })
                self.assertEqual(root_scan['outcome'], 'completed')
                self.assertEqual(root_scan['data']['receipt']['sources_completed'], 2)

                # Duplicate directory locator is rejected
                dup = seam.invoke('scan', {
                    'scope': {'project': 'codex'},
                    'sources': [str(codex_root), str(codex_root)],
                    'request_id': 'req-dup',
                })
                self.assertEqual(dup['outcome'], 'failed')
                self.assertEqual(dup['errors'][0]['code'], 'invalid_input')

                anchor.close()
            finally:
                if old_home is None:
                    os.environ.pop('JITK_HOME', None)
                else:
                    os.environ['JITK_HOME'] = old_home


if __name__ == '__main__':
    unittest.main()
