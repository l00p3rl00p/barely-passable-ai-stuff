"""Actual native intent/effect survives an injected terminal-receipt failure."""
from pathlib import Path
import sys
import tempfile
sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from jitk_ladybug import Kit
from mcp_seam import Seam, Fault

for error in (Fault('invalid_input','controlled downstream failure'),ValueError('source_inaccessible')):
    with tempfile.TemporaryDirectory() as name:
        p=Path(name); root=p/'sources'; root.mkdir()
        (root/'original.md').write_text('# Receipt evidence\n\nA committed original remains available.\n')
        k=Kit(p/'test.lbdb',root,'test',True)
        s=Seam(k)
        args={'scope':{'project':'test'},'sources':['original.md'],'request_id':'terminal-failure'}
        original_execute=s.execute
        original_put=s.put_request
        def injected_execute(op,args,oid):
            result=original_execute(op,args,oid)
            if op=='scan': raise error
            return result
        def injected_put(key,value):
            if value['state']!='pending': raise RuntimeError('controlled receipt write loss')
            return original_put(key,value)
        try:
            s.execute=injected_execute;s.put_request=injected_put
            result=s.invoke('scan',args)
            assert result['outcome']=='unknown' and result['operation_id']=='terminal-failure',result
            assert s.request('terminal-failure')['state']=='pending'
            assert len(k.list_sources())==1
            s.execute=original_execute;s.put_request=original_put
            status=s.invoke('status',{'scope':{'project':'test'},'operation_id':'terminal-failure'})
            assert status['data']['status']['outcome']=='unknown',status
            assert s.invoke('scan',args)['outcome']=='unknown'
            assert k.status()['health']=='ok'
        finally:k.close()
print('PASS durable source and pending receipt survive injected terminal receipt publication failure; no replay')
