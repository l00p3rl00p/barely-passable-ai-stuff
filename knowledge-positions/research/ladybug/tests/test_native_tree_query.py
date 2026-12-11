"""Actual native Tree-sitter grammar queries mapped to source-backed KPs."""
import sys
import tempfile
from pathlib import Path

sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from jitk_ladybug import Kit
from mcp_seam import Seam

def main():
    with tempfile.TemporaryDirectory() as d:
        root=Path(d)/'sources'; root.mkdir()
        py=root/'sample.py'
        py.write_text('def target(x):\n    return x + 1\n\ndef other(y):\n    return y\n')
        (root/'plain.md').write_text('# Plain\n\nA paragraph.\n')
        k=Kit(Path(d)/'tree.lbdb',root,'tree',admin=True)
        try:
            assert k.scan()['status']=='complete'
            before=k.q('MATCH (n:JItem) WHERE n.active=true RETURN n.id,n.touch ORDER BY n.id')
            seam=Seam(k)
            assert any(t.name=='native_tree_query_ladybug' for t in seam.tools())
            scope={'project':'tree'}
            seed=k.q("MATCH (n:JItem) WHERE n.active=true AND n.sourceKey='sample.py' AND n.kind='source' RETURN n.id")[0][0]
            md=k.q("MATCH (n:JItem) WHERE n.active=true AND n.sourceKey='plain.md' AND n.kind='source' RETURN n.id")[0][0]
            def ask(query,**kw):
                return seam.invoke('native_tree_query',{'scope':scope,'id':seed,'query':query,**kw})
            pattern='((function_definition name: (identifier) @name) @fn (#eq? @name "target"))'
            r=ask(pattern)
            assert r['outcome']=='completed',r
            captures=r['data']['results'][0]['captures']
            assert len(r['data']['results'])==1 and {c['capture'] for c in captures}=={'fn','name'},r
            for c in captures:
                exact=k.resolve(c['id'])
                assert exact['status']=='exact' and exact['text']==c['evidence']['text'],c
                assert c['currency']=='exact'
            assert next(c for c in captures if c['capture']=='name')['evidence']['text']=='target'
            both=ask('(function_definition name: (identifier) @name) @fn')
            assert both['outcome']=='completed' and len(both['data']['results'])==2,both
            limited=ask('(function_definition) @fn',limit=1)
            assert limited['outcome']=='partial' and len(limited['data']['results'])==1,limited
            bad=ask('(not_a_real_python_node) @x')
            assert bad['errors'][0]['code']=='invalid_query',bad
            unsupported=ask('((identifier) @name (#custom? @name))')
            assert unsupported['outcome']=='unsupported',unsupported
            non_tree=ask('(identifier) @x',id=md)
            assert non_tree['outcome']=='unsupported',non_tree
            wrong=ask('(identifier) @x',scope={'project':'different'})
            assert wrong['outcome'] not in ('completed','partial'),wrong
            py.write_text('def changed():\n    pass\n')
            stale=ask(pattern)
            assert stale['errors'][0]['code']=='source_changed',stale
            assert k.q('MATCH (n:JItem) WHERE n.active=true RETURN n.id,n.touch ORDER BY n.id')==before
            print('PASS native Tree-sitter capture groups, text predicates, exact existing KP identity, limits, unsupported predicates and sources, scope, staleness, no touch')
        finally:k.close()

if __name__=='__main__':main()
