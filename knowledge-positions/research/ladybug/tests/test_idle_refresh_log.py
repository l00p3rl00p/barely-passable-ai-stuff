"""A nightly idle-domain Refresh that cannot run must show in the owner log.

Real databases, real owner maintenance task and a really held database lock;
only the daily clock is advanced.
"""
import asyncio
import logging
import tempfile
from pathlib import Path

from test_workspace import Kit, Seam, Workspace, native
from mcp_seam import owner_maintenance


class Records(logging.Handler):
    def __init__(self):
        super().__init__(logging.WARNING)
        self.lines=[]
    def emit(self,record):
        self.lines.append(record.getMessage())


def main():
    with tempfile.TemporaryDirectory() as d:
        state=Path(d).resolve()
        anchor=native(state,'anchor','anchor'); native(state,'healthy','healthy')
        held=native(state,'held','held')
        kit=Kit(anchor,None,None,allow_create=False)
        ws=Workspace(kit,state=state)
        seam=Seam(kit,workspace=ws,workspace_local=True)
        class EndCycle(Exception): pass
        cycles=0
        async def next_cycle(_):
            nonlocal cycles
            cycles+=1
            if cycles==2: raise EndCycle()
        handler=Records(); log=logging.getLogger('mcp_seam'); log.addHandler(handler)
        other=Kit(held,None,None,allow_create=False)  # another owner holds it
        try:
            try: asyncio.run(owner_maintenance(kit,seam,sleep=next_cycle))
            except EndCycle: pass
        finally:
            log.removeHandler(handler); other.close(); kit.close()
        idle=[line for line in handler.lines if line.startswith('Scheduled idle domain Refresh')]
        assert len(idle)==1,handler.lines
        assert 'database=held.lbdb blocked' in idle[0] and 'database_busy' in idle[0],idle
        print('PASS failed idle Refresh is logged with its database and reason; healthy domain stays quiet',flush=True)


if __name__=='__main__':
    main()
