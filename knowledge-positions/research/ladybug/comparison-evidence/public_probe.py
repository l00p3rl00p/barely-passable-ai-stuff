import json,subprocess,sys,time,os,pathlib
P=pathlib.Path.cwd(); E=P/'evidence'
project=sys.argv[1]
root=P/('repo' if project=='barely' else 'dsh')
base=[str(P/'venv/bin/python'),str(P/'ladybug/knowledge-positions/research/ladybug/jitk_ladybug.py'),'--db',str(E/f'{project}.lbdb'),'--root',str(root),'--authority',project]
queries=json.loads(sys.argv[2]); output=[]
p=subprocess.Popen(base+['session'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True,env={**os.environ,'JITK_LADYBUG_BUFFER_MB':'1536'})
def call(op,**args):
 request={'operation':op,'args':{'scope':{'project':project},**args}}; t=time.monotonic();p.stdin.write(json.dumps(request)+'\n');p.stdin.flush(); response=json.loads(p.stdout.readline());output.append({'request':request,'response':response,'milliseconds':(time.monotonic()-t)*1000});return response
try:
 for q in queries:
  r=call('search',query=q,method='lexical',options={'limit':30})
  paths={}
  for row in r.get('data',{}).get('results',[]):paths.setdefault(row['source']['key'],row['id'])
  print(q,list(paths),flush=True)
  for path in list(paths)[:6]:
   loc=call('search',query=path,method='structural',options={'limit':1})
   rows=loc.get('data',{}).get('results',[])
   if not rows:continue
   id=rows[0]['id']; rec=call('get',id=id)
   # Native source root usually first; if not, use returned matching record.
   resolved=call('resolve',id=id)
   src=resolved.get('data',{}).get('source',{})
   s=src.get('text','')
   # display matched lines with context but preserve full output.
   lines=s.splitlines()
   terms=[w.lower() for w in q.split() if len(w)>3]
   hit=[i for i,l in enumerate(lines) if q.lower() in l.lower() or sum(t in l.lower() for t in terms)>=2]
   print(path,id,src.get('span'), 'lines',len(lines),flush=True)
   for i in hit[:12]:print('\n'.join(f'{j+1}: {lines[j]}' for j in range(max(0,i-2),min(len(lines),i+3))),flush=True)
finally:
 p.stdin.close();p.wait();p.stdout.close();(E/f'{project}-probe-{int(time.time())}.json').write_text(json.dumps(output,ensure_ascii=False))
