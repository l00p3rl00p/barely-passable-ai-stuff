import pathlib,subprocess,json,time,os
P=pathlib.Path.cwd(); E=P/'evidence'; root=P/'evidence/subset-10';project='benchmark'
base=[str(P/'venv/bin/python'),str(P/'ladybug/knowledge-positions/research/ladybug/jitk_ladybug.py'),'--db',str(E/'subset-10.lbdb'),'--root',str(root),'--authority',project,'--admin']
env={**os.environ,'JITK_LADYBUG_BUFFER_MB':'512'}
p=subprocess.Popen(base+['session'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True,env=env)
trace=[]
def call(op,**a):
 req={'operation':op,'args':{'scope':{'project':project},**a}};t=time.monotonic();p.stdin.write(json.dumps(req)+'\n');p.stdin.flush();r=json.loads(p.stdout.readline());trace.append(dict(request=req,response=r,milliseconds=(time.monotonic()-t)*1000));return r
def rows(r):return r.get('data',{}).get('results',[])
try:
 call('rescan')
 a=call('search',query='Knowledge Positions',method='lexical',options={'limit':10})
 h=rows(a)[0];id=h['id'];path=h['source']['key']
 r=call('get',id=id); call('resolve',id=id)
 call('neighbors',id=id,filters={'limit':100})
 call('answer',question={'kind':'neighbors','id':id,'filters':{'limit':100}})
 call('search',query=path,method='structural',options={'limit':1})
 call('search',query=id,method='exact')
 call('enrich_deterministic',ids=[id])
 call('search',query='Knowledge Positions',method='vector',options={'limit':10})
 call('answer',question={'kind':'count','method':'lexical','query':'Knowledge Positions'})
 call('answer',question={'kind':'count','method':'lexical','query':'__jitk_no_such_identifier_445809c7__'})
finally:
 p.stdin.close();p.wait();p.stdout.close();(E/'generic.json').write_text(json.dumps(trace))
