"""Exact file names and operator-owned default; no silent rename or create."""
import os
import sys
import tempfile
from pathlib import Path
from unittest.mock import patch
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from database_selection import selected_database, set_default
from database_management import list_databases, named_database, remember_database

with tempfile.TemporaryDirectory() as tmp, patch.dict(os.environ, {'JITK_HOME': tmp, 'JITK_DB': ''}):
    root = Path(tmp)
    a = root/'knowledge.lbdb'
    b = root/'custom.lbdb'
    a.write_bytes(b'original')
    b.write_bytes(b'other')
    assert selected_database(root, name='knowledge', migrate=True) == a
    assert selected_database(root) == root/'jitk-knowledge.lbdb'
    set_default(root, b)
    assert selected_database(root) == b
    assert named_database('knowledge')[1] == a
    assert {x['name'] for x in list_databases()} == {'knowledge', 'custom'}
    remember_database(b)
    b.unlink()
    assert selected_database(root) == b and not b.exists()
    assert a.read_bytes() == b'original'
    assert not next(row for row in list_databases() if row['name']=='custom')['exists']
print('PASS: exact names, preserved existing files, persistent default, missing default not recreated')
