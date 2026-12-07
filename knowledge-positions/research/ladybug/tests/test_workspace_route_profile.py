"""Opt-in workspace timing control flow; not a real native owner/live latency test."""
import os
from pathlib import Path
from types import SimpleNamespace
import sys
import unittest
from unittest.mock import patch

sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from workspace import Workspace, route_phase


class WorkspaceRouteProfileTests(unittest.TestCase):
    def test_no_log_unless_existing_profile_enabled(self):
        with patch.dict(os.environ,{'JITK_LADYBUG_QUERY_PROFILE':'0'}):
            with self.assertNoLogs('workspace',level='WARNING'):
                with route_phase('catalog_describe','fixture'):
                    pass

    def test_known_stage_and_failed_exit_without_error_details(self):
        with patch.dict(os.environ,{'JITK_LADYBUG_QUERY_PROFILE':'1'}):
            with self.assertLogs('workspace',level='WARNING') as records:
                with self.assertRaisesRegex(ValueError,'synthetic private text'):
                    with route_phase('owner_initialize','fixture'):
                        raise ValueError('synthetic private text')
            line=records.output[0]
            self.assertIn("'stage': 'owner_initialize'",line)
            self.assertIn("'database': 'fixture'",line)
            self.assertIn("'outcome': 'failed'",line)
            self.assertNotIn('synthetic private text',line)

    def test_logging_failure_cannot_change_route_result(self):
        with patch.dict(os.environ,{'JITK_LADYBUG_QUERY_PROFILE':'1'}), \
                patch('workspace.logging.getLogger') as logger:
            logger.return_value.warning.side_effect=RuntimeError('logging unavailable')
            with route_phase('owner_dispatch','fixture'):
                result=42
            self.assertEqual(result,42)

    def test_catalog_profiles_all_descriptions_preserves_duplicate_gate(self):
        # Explicit unit fixtures: exercise real inventory control flow and
        # duplicate-identity gate, not successful native domain discovery.
        ws=Workspace.__new__(Workspace)
        ws.anchor=SimpleNamespace(authority='anchor')
        ws.names=lambda:['a','b']
        ws.resolve=lambda name:Path(name+'.lbdb')
        ws.describe=lambda path,**_:{'name':path.stem,'database':path.name,
            'project':'duplicate','owner':'shared','available':True}
        with patch.dict(os.environ,{'JITK_LADYBUG_QUERY_PROFILE':'1'}):
            with self.assertLogs('workspace',level='WARNING') as records:
                rows=ws.inventory()
        self.assertEqual([r['error'] for r in rows],['ambiguous_project','ambiguous_project'])
        self.assertTrue(all(not r['available'] for r in rows))
        self.assertEqual(sum("'stage': 'catalog_describe'" in row for row in records.output),2)
        self.assertEqual(sum("'stage': 'catalog_inventory'" in row for row in records.output),1)


if __name__=='__main__': unittest.main()
