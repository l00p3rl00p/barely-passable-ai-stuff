"""Exact canonical observation-digest and immutable XML-sharing checks."""
import hashlib
import json
from pathlib import Path
import sys

sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from native_observations import decode_payload, stable_observation, stable_observation_digest

def main():
    ns=[{'name':'w','uri':'http://example.invalid/word'},{'name':None,'uri':'urn:default'}]
    nodes=[{'id':i,'parent':None,'tag':'p','namespace':'urn:excel','node_type':'Element',
            'namespaces':ns,'text':'unicode 😀 Ω','tail':None,'attributes':[]} for i in range(2000)]
    office={'ordinal':0,'kind':'office_xml','payload':json.dumps({'part':'word/document.xml',
              'nodes':nodes,'input':'private bytes not included in unit fixture'},ensure_ascii=False)}
    tree={'ordinal':1,'kind':'tree_sitter','payload':json.dumps({'nodes':[{'native_id':99,'kind':'root'}],'ranges':[]})}
    obs={'parser':'unit-fixture','payload':[office,tree],'completion':'complete','diagnostic':None}
    before=json.loads(office['payload'])
    shared=decode_payload(office)
    assert before==shared
    assert shared['nodes'][0]['namespaces'] is shared['nodes'][1999]['namespaces']
    stable=stable_observation(obs)
    assert stable['payload'][0]['payload']==before
    assert 'native_id' not in stable['payload'][1]['payload']['nodes'][0]
    exact=hashlib.sha256(json.dumps(stable,sort_keys=True,ensure_ascii=False,separators=(',',':')).encode()).hexdigest()
    assert stable_observation_digest(obs)==exact
    print('PASS: exact canonical native observation digest and unchanged namespace values')

if __name__=='__main__':
    main()
