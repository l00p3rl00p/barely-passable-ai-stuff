import subprocess,sys,json,time,os,hashlib,pathlib,shutil,statistics
P=pathlib.Path.cwd()
python=str(P/'venv/bin/python'); kit=str(P/'ladybug/knowledge-positions/research/ladybug/jitk_ladybug.py')
source=P/'repo'; evidence=P/'evidence'
files=subprocess.check_output(['git','-C',str(source),'ls-files','-z']).decode().split('\0')[:-1]
manifest=[]
for f in files:
 b=(source/f).read_bytes(); manifest.append(dict(path=f,bytes=len(b),sha256=hashlib.sha256(b).hexdigest()))
(evidence/'manifest-barely.json').write_text(json.dumps({'revision':subprocess.check_output(['git','-C',str(source),'rev-parse','HEAD'],text=True).strip(),'selection':'lexicographic Git tracked paths; nested prefixes','files':manifest},indent=2))
dsh=P/'dsh'
files2=subprocess.check_output(['git','-C',str(dsh),'ls-files','-z']).decode().split('\0')[:-1]
(evidence/'manifest-dsh.json').write_text(json.dumps({'revision':subprocess.check_output(['git','-C',str(dsh),'rev-parse','HEAD'],text=True).strip(),'files':[dict(path=f,bytes=(dsh/f).stat().st_size,sha256=hashlib.sha256((dsh/f).read_bytes()).hexdigest()) for f in files2]},indent=2))
env={**os.environ,'JITK_LADYBUG_BUFFER_MB':'512','JITK_SCAN_PROGRESS':'1'}
def run(base,args):
 t=time.monotonic(); p=subprocess.run(base+args,capture_output=True,text=True,env=env); return {'seconds':time.monotonic()-t,'exit':p.returncode,'command':base+args,'stdout':p.stdout,'stderr':p.stderr}
for n in [1,10,100]:
 root=evidence/f'subset-{n}';root.mkdir(exist_ok=True)
 for f in files[:n]:
  dest=root/f;dest.parent.mkdir(parents=True,exist_ok=True);shutil.copyfile(source/f,dest)
 base=[python,kit,'--db',str(evidence/f'subset-{n}.lbdb'),'--root',str(root),'--authority','benchmark']
 results={}
 results['partial_before']=run(base,['request',json.dumps({'operation':'answer','args':{'scope':{'project':'benchmark'},'question':{'kind':'count','query':'SDF','method':'lexical'}}})])
 t=time.monotonic()
 if n<=10:
  proc=subprocess.Popen(base+['--admin','--cooperative','scan'],stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True,env=env)
  line=proc.stderr.readline()
  if line:
   first=json.loads(line)
   results['first']=run(base+['--wait-lock'],['search',json.dumps({'query':first['key'],'method':'location','limit':1})]);results['first']['elapsed_since_scan_start']=time.monotonic()-t;results['first']['writer_active_at_response']=proc.poll() is None
  out,err=proc.communicate();results['scan']={'seconds':time.monotonic()-t,'exit':proc.returncode,'stdout':out,'stderr':line+err,'mode':'cooperative'}
 else:
  results['scan']=run(base,['--admin','scan']);results['scan']['mode']='normal'
 if n==10:
  results['rescan_unchanged']=run(base,['--admin','rescan'])
  f=files[0]; original=(root/f).read_bytes();(root/f).write_bytes(original+b'\nbenchmark modified source\n')
  results['rescan_changed']=run(base,['--admin','rescan',json.dumps({'scope':f})]);(root/f).write_bytes(original)
 (evidence/f'benchmark-{n}.json').write_text(json.dumps(results,indent=2))
 print(n,results['scan']['seconds'],results['scan']['exit'],flush=True)
