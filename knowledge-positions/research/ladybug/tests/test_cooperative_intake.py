"""Real native ownership/Touch 1 boundary, including interrupted source intake.

Uses the actual adapter when configured; otherwise explicitly exercises the
real failed-source path (not a substitute parser or a mocked enrichment worker).
"""
import os
import subprocess
import sys
import tempfile
from pathlib import Path

HERE=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(HERE))
from deterministic_enrichment import Worker, begin_cooperative, cooperative_pending, stats
from jitk_ladybug import Kit, cooperative_scan

def main():
    with tempfile.TemporaryDirectory() as td:
        base=Path(td); root=base/'sources'; root.mkdir(); db=base/'domain.lbdb'
        (root/'one.md').write_text('# First\n\nExact evidence.')
        (root/'two.md').write_text('# Second\n\nMore exact evidence.')
        k=Kit(db,root,'domain',True); k.close()
        # An abandoned acquisition remains pending across process restart.
        subprocess.run([sys.executable,'-c',
            'import sys; from jitk_ladybug import Kit; from deterministic_enrichment import begin_cooperative; k=Kit(*sys.argv[1:3], "domain", True); begin_cooperative(k, "."); k.close()',
            str(db),str(root)],cwd=HERE,check=True)
        probe=Kit(db,root,'domain',True)
        try:
            assert stats(probe)['cooperative_intake_pending']
            assert Worker().step(probe)['state']=='intake_pending'
            try: begin_cooperative(probe,'one.md')
            except ValueError as exc: assert 'original scope' in str(exc)
            else: raise AssertionError('interrupted scope silently changed')
        finally: probe.close()
        # Probe the exact native ownership releases in cooperative_scan.
        original_close=Kit.close; observed=[]; checking=False
        def close_and_probe(kit):
            nonlocal checking
            original_close(kit)
            if checking: return
            checking=True
            try:
                reader=Kit(db,root,'domain',True,allow_create=False)
                try:
                    pending=stats(reader)
                    current=Worker().step(reader)
                    observed.append((pending['cooperative_intake_pending'],current['state'],pending['active']))
                    if pending['cooperative_intake_pending']:
                        assert current['assessed']==0 and current['state']=='intake_pending'
                        try: begin_cooperative(reader,'.')
                        except ValueError as exc: assert 'already owned' in str(exc)
                        else: raise AssertionError('concurrent intake was allowed')
                finally: original_close(reader)
            finally: checking=False
        Kit.close=close_and_probe
        try: result=cooperative_scan(db,root,'domain',True)
        finally: Kit.close=original_close
        assert len(result['results'])==2,result
        assert len(observed)==4,observed
        assert all(row[:2]==(True,'intake_pending') for row in observed[:-1]),observed
        assert observed[-1][0] is False,observed
        if os.environ.get('JITK_LADYBUG_EXTRACTOR') and Path(os.environ['JITK_LADYBUG_EXTRACTOR']).is_file():
            assert result['status']=='complete',result
            assert observed[1][2]>0 and observed[2][2]>observed[1][2],observed
            assert observed[-1][1]=='working',observed
        else:
            assert result['status']=='partial',result
            assert observed[-1][1]=='idle',observed
        k=Kit(db,root,'domain',True)
        try: assert cooperative_pending(k) is None
        finally: k.close()
        print('PASS native cooperative whole-intake guard, reader release, interrupted resume, competing owner and terminal outcome:',result['status'],observed)
if __name__=='__main__': main()
