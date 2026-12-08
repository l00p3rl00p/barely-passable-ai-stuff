"""Live: real public sources in reference mode, real extractor, real native DB.

Reference observations are reparsed on read and the parser assigns new node ids
each time. More sources than the observation cache holds forces that reparse.
Needs network access to raw.githubusercontent.com.
"""
from pathlib import Path
import sys
import tempfile

sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from jitk_ladybug import Kit

BASE='https://raw.githubusercontent.com/python/cpython/v3.12.0/Lib/'
FILES=('this.py','antigravity.py','colorsys.py','bisect.py','heapq.py','keyword.py')

def main():
    with tempfile.TemporaryDirectory() as d:
        root=Path(d)/'source'; root.mkdir()
        k=Kit(Path(d)/'reference.lbdb',root,'reference',admin=True)
        try:
            for name in FILES:
                assert k.scan_remote(BASE+name,'reference')['status']=='admitted'
            for _ in range(2):
                k.remote_cache.clear(); k.remote_observation_cache.clear()
                result=k.maintain()
                assert result['health']=='ok',result['issues'][:5]
        finally:
            k.close()
    print('PASS reparsed reference sources audit clean')

if __name__=='__main__': main()
