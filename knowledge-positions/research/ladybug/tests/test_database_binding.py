"""Regression: default aliases and explicit database bindings must not be confused."""
import os
import sys
import tempfile
from pathlib import Path
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from database_selection import selected_database
from database_management import named_database, list_databases, register_database, register_connection


def test_database_binding():
    with tempfile.TemporaryDirectory() as tmp, patch.dict(os.environ, {'JITK_HOME': tmp, 'JITK_DB': ''}):
        root = Path(tmp)
        legacy = root / 'knowledge.lbdb'
        canonical = root / 'jitk-knowledge.lbdb'
        assert selected_database(root) == canonical
        assert selected_database(root, name='jitk-knowledge') == canonical
        legacy.write_bytes(b'old')
        for name in (None, 'jitk-knowledge', 'jitk-knowledge.lbdb'):
            try:
                selected_database(root, name=name)
            except ValueError as exc:
                assert 'Legacy database' in str(exc)
            else:
                raise AssertionError('canonical selection silently opened legacy database')
        assert not canonical.exists() and legacy.read_bytes() == b'old'
        assert selected_database(root, name=str(legacy)) == legacy
        assert selected_database(root, migrate=True) == canonical
        assert canonical.read_bytes() == b'old' and not legacy.exists()
        legacy.write_bytes(b'old')
        canonical.write_bytes(b'new')
        assert selected_database(root) == canonical
        for path in (legacy, canonical):
            for migrate in (False, True):
                assert selected_database(root, name=str(path), migrate=migrate) == path
            assert named_database(path.stem)[1] == path
        with patch.dict(os.environ, {'JITK_DB': str(legacy)}):
            assert selected_database(root) == legacy
        rows = {row['name']: row for row in list_databases(legacy)}
        assert rows['knowledge']['active']
        assert rows['knowledge']['registration_conflict']
        assert not rows['jitk-knowledge']['active']
        assert not rows['jitk-knowledge']['registration_conflict']
        try:
            register_database('knowledge', 'codex')
        except ValueError as exc:
            assert 'shares an MCP name' in str(exc)
        else:
            raise AssertionError('ambiguous registration accepted')
        try:
            register_connection(legacy, 'codex', replace=True, shared_port=8765)
        except ValueError as exc:
            assert 'shares an MCP name' in str(exc)
        else:
            raise AssertionError('ambiguous shared registration accepted')
        assert legacy.read_bytes() == b'old' and canonical.read_bytes() == b'new'


if __name__ == '__main__':
    test_database_binding()
    print('PASS: distinct database bindings and registration conflict')
