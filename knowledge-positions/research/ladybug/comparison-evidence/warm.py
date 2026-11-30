import subprocess,os,sys,time,json,pathlib,statistics,math
p=pathlib.Path.cwd();project=sys.argv[1]; root=p/('repo' if project=='barely' else 'dsh')
base=[str(p/'venv/bin/python'),str(p/'ladybug/knowledge-positions/research/ladybug/jitk_ladybug.py'),'--db',str(p/'evidence'/f'{project}.lbdb'),'--root',str(root),'--authority',project]
env={**os.environ,'JITK_LADYBUG_BUFFER_MB':'1536'}
query=sys.argv[2]; req={'operation':'answer','args':{'scope':{'project':project},'question':{'kind':'count','query':query,'method':'lexical'}}}
t=time.monotonic(); c=subprocess.run(base+['request',json.dumps(req)],capture_output=True,text=True,env=env);cold=(time.monotonic()-t)*1000
proc=subprocess.Popen(base+['session'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True,env=env)
out=[]
for i in range(21):
 t=time.monotonic();proc.stdin.write(json.dumps(req)+'\n');proc.stdin.flush();r=json.loads(proc.stdout.readline());out.append({'milliseconds':(time.monotonic()-t)*1000,'response':r})
proc.stdin.close();proc.wait();proc.stdout.close()
s=[r['milliseconds'] for r in out[1:]]
result={'request':req,'cold_ms':cold,'cold_output':json.loads(c.stdout),'warmup':out[0],'samples':out[1:],'median_ms':statistics.median(s),'p95_ms':sorted(s)[math.ceil(.95*len(s))-1]}
(p/'evidence'/f'{project}-warm.json').write_text(json.dumps(result,indent=2));print(project,cold,result['median_ms'],result['p95_ms'])
