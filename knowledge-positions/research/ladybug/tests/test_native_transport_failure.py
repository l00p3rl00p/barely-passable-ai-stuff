"""Unit checks for interrupted adapter transport; this is not extractor acceptance."""
import os
from pathlib import Path
import sys
import tempfile
from unittest.mock import patch

sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from native_observations import extract

def main():
    with tempfile.TemporaryDirectory() as folder:
        probe=Path(folder)/'transport-probe'
        prefix='{"ordinal":0,"kind":"office_archive","payload":"{}"}\n'
        malformed='{"ordinal":1,"kind":"office_xml","payload":"trunc'
        probe.write_text(f'#!{sys.executable}\nimport os,signal,sys\nsys.stdout.write({(prefix+malformed)!r})\nsys.stdout.flush()\nos.kill(os.getpid(),signal.SIGKILL)\n')
        probe.chmod(0o700)
        with patch.dict(os.environ,{'JITK_LADYBUG_EXTRACTOR':str(probe)}):
            obs=extract(b'','probe.docx')
            assert obs['completion']=='partial_or_failed' and len(obs['payload'])==1
            assert 'exit -9' in obs['diagnostic'] and 'incomplete transport row' in obs['diagnostic']
            probe.write_text(f'#!{sys.executable}\nimport sys\nsys.stdout.write({(prefix+malformed)!r})\n')
            try: extract(b'','probe.docx')
            except ValueError as e: assert str(e)=='universal extractor transport invalid'
            else: raise AssertionError('Malformed successful transport accepted')
        print('PASS: interrupted subprocess retains complete native row prefix without false completion')

if __name__=='__main__':
    main()
