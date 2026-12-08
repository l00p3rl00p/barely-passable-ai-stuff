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


class LocalRootAndDirScanTest(unittest.IsolatedAsyncioTestCase):
    async def test_create_database_with_root_and_scan_directory(self):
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
                bad = await seam.invoke_sdk('create_database', {
                    'name': 'bad_db',
                    'root': str(base / 'does_not_exist'),
                    'confirm': True,
                })
                self.assertEqual(bad['outcome'], 'failed')
                self.assertEqual(bad['errors'][0]['code'], 'invalid_input')
                self.assertFalse((db_dir / 'bad_db').exists())
                for name, root in [('file-root', codex_root / 'one.txt'), ('db-in-root', home)]:
                    rejected = await seam.invoke_sdk('create_database', {
                        'name': name, 'root': str(root), 'confirm': True,
                    })
                    self.assertEqual(rejected['errors'][0]['code'], 'invalid_input', rejected)
                    self.assertFalse((db_dir / name).exists())
                # Existing default creation still works, and a bound domain is not rebound.
                default = await seam.invoke_sdk('create_database', {'name': 'default-root', 'confirm': True})
                self.assertEqual(default['outcome'], 'completed', default)
                self.assertTrue((db_dir / 'default-root' / 'sources').is_dir())

                # Valid root binds the database to codex_root
                created = await seam.invoke_sdk('create_database', {
                    'name': 'codex',
                    'root': str(codex_root),
                    'confirm': True,
                })
                self.assertEqual(created['outcome'], 'completed')
                self.assertTrue(created['data']['receipt']['created'])
                duplicate = await seam.invoke_sdk('create_database', {
                    'name': 'codex', 'root': str(outside_dir), 'confirm': True,
                })
                self.assertEqual(duplicate['errors'][0]['code'], 'name_in_use', duplicate)
                # A non-management, non-workspace caller cannot acquire local authority.
                denied = await Seam(anchor).invoke_sdk('scan', {
                    'scope': {'project': 'jitk-knowledge'}, 'sources': [str(anchor_root)],
                    'request_id': 'req-denied',
                })
                self.assertEqual(denied['errors'][0]['code'], 'unauthorized', denied)

                # Outside path is still rejected
                escaped = await seam.invoke_sdk('scan', {
                    'scope': {'project': 'codex'},
                    'sources': [str(outside_dir / 'secret.txt')],
                    'request_id': 'req-escape',
                })
                self.assertEqual(escaped['outcome'], 'failed')
                self.assertEqual(escaped['errors'][0]['code'], 'invalid_scope')

                # Rescan still rejects directories
                rescan_dir = await seam.invoke_sdk('rescan', {
                    'scope': {'project': 'codex'},
                    'sources': [str(codex_root / 'sub')],
                    'request_id': 'req-rescan-dir',
                })
                self.assertEqual(rescan_dir['outcome'], 'failed')
                self.assertEqual(rescan_dir['errors'][0]['code'], 'invalid_input')

                # Reject overlapping selections before any source admission.
                for i, selection in enumerate([
                    [str(codex_root / 'sub'), str(codex_root / 'sub' / 'two.txt')],
                    [str(codex_root), str(codex_root / 'one.txt')],
                ]):
                    overlap = await seam.invoke_sdk('scan', {
                        'scope': {'project': 'codex'}, 'sources': selection,
                        'request_id': f'req-overlap-{i}',
                    })
                    self.assertEqual(overlap['errors'][0]['code'], 'invalid_input', overlap)
                (codex_root / 'escape').symlink_to(outside_dir, target_is_directory=True)
                symlink = await seam.invoke_sdk('scan', {
                    'scope': {'project': 'codex'}, 'sources': [str(codex_root / 'escape')],
                    'request_id': 'req-symlink',
                })
                self.assertEqual(symlink['errors'][0]['code'], 'invalid_scope', symlink)

                # Scan subdirectory via MCP
                sub_scan = await seam.invoke_sdk('scan', {
                    'scope': {'project': 'codex'},
                    'sources': [str(codex_root / 'sub')],
                    'request_id': 'req-sub-scan',
                })
                self.assertEqual(sub_scan['outcome'], 'completed')
                self.assertEqual(sub_scan['data']['receipt']['sources_completed'], 1)
                self.assertEqual([r['key'] for r in sub_scan['data']['receipt']['sources']], ['sub/two.txt'])
                self.assertGreater(sub_scan['data']['receipt']['admitted'], 0)

                # Explicit bound root picks up remaining file; escaping symlink is not followed.
                root_scan = await seam.invoke_sdk('scan', {
                    'scope': {'project': 'codex'},
                    'sources': [str(codex_root)],
                    'request_id': 'req-root-scan',
                })
                self.assertEqual(root_scan['outcome'], 'completed')
                self.assertEqual(root_scan['data']['receipt']['sources_completed'], 2)
                self.assertEqual(root_scan['data']['receipt']['changed'], 1)
                self.assertEqual(root_scan['data']['receipt']['unchanged'], 1)
                self.assertEqual({r['key'] for r in root_scan['data']['receipt']['sources']},
                                 {'one.txt', 'sub/two.txt'})
                repeated = await seam.invoke_sdk('scan', {
                    'scope': {'project': 'codex'}, 'request_id': 'req-repeat',
                })
                self.assertEqual(repeated['outcome'], 'no_op', repeated)
                self.assertEqual(repeated['data']['receipt']['sources_completed'], 2)

                # Duplicate directory locator is rejected
                dup = await seam.invoke_sdk('scan', {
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
