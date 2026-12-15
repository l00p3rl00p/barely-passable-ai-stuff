"""Independent Ladybug native kit. No consumer Cypher interface."""
import fcntl
import argparse, ast, base64, csv, hashlib, io, json, math, os, re, sys, time
from pathlib import Path
from contextlib import contextmanager, nullcontext
from threading import Condition, RLock
from copy import copy
from collections import Counter, defaultdict
from datetime import date, datetime, timezone
import ladybug as lb
import yaml
from native_observations import extract as parse, writer_units, PARSER, stable_observation, stable_observation_digest, stable_unit, markdown_group
from native_query import NativeQueryTimeout, NativeQueryCancelled
from native_bulk import execute, copy_table, NATIVE_SCHEMA, NATIVE_DDL, CHUNK_SCHEMA, CHUNK_DDL, TREE_KEYS
from native_values import VALUE_TYPE, VALUE_DDL, encode, decode, nullable
from compact_record import ITEM_SCHEMA, NAMES, SELECT, DDL, LEXICAL, LEXICAL_WITH, pack, unpack, EDGE_SCHEMA, EDGE_NAMES, EDGE_SELECT, EDGE_DDL, pack_edge, unpack_edge, pack_finding, unpack_finding
import pyarrow as pa
import remote_sources as remote

def dump(x): return json.dumps(x, ensure_ascii=False, sort_keys=True, separators=(',', ':'))
def sha(x): return hashlib.sha256(x if isinstance(x,bytes) else x.encode()).hexdigest()
def identity(authority,key,version,kind,unit):
    raw=json.dumps(["ukc/1",authority,key,version,kind,unit],ensure_ascii=False,separators=(',',':'))
    return "ukc:v1:"+sha(raw)
def words(x): return re.findall(r'\w+',x.casefold())

@contextmanager
def failure_phase(name):
    """Tag an escaping exception with the innermost operation phase.

    Diagnostic only: never changes control flow, outcome or receipts. The
    phase is a fixed name; no arguments, URLs or source bytes are attached.
    """
    try:
        yield
    except BaseException as error:
        if getattr(error,'jitk_phase',None) is None:
            try: error.jitk_phase=name
            except Exception: pass
        raise

def failure_category(error):
    """Credential-safe class of an unexpected failure; never its message text."""
    if isinstance(error,MemoryError): return 'process_memory_exhausted'
    if isinstance(error,RuntimeError):
        # Ladybug buffer-manager failures carry this fixed engine prefix.
        return 'native_buffer_pool_exhausted' if 'Buffer manager exception' in str(error) else 'native_runtime_error'
    if isinstance(error,(KeyError,TypeError,AttributeError,IndexError)): return 'implementation_error'
    if isinstance(error,OSError): return 'local_io_error'
    return 'unexpected_exception'
SPACE="ladybug-lexical-sha256-512-v1"
# Largest group of records one audit step loads (a single bigger source still loads whole).
AUDIT_BATCH_ROWS=20000
# Extractor output kinds (shared payload.rs kind()) whose positions are over source text bytes.
TEXT_OUTPUT_KINDS={'tree_sitter','markdown','text','rendered_dom'}
def vector(text):
    v=[0.0]*512
    for t in words(text):
        h=hashlib.sha256(t.encode()).digest(); v[int.from_bytes(h[:4],'big')%512]+=1 if h[4]&1 else -1
    norm=math.sqrt(sum(x*x for x in v))
    return [x/norm for x in v] if norm else None

def knowledge_input(r):
    return ' '.join([r['source']['key'],str(r['values'].get('name') or ''),r['values'].get('lexical',''),*(f['explanation']+' '+dump(f.get('structured_delta',{})) if 'structured_delta' in f else f['explanation'] for f in r.get('findings',[]) if f.get('status')!='unresolved')])
def deterministic_proximity(r):
    text=knowledge_input(r)
    v=vector(text)
    return {'status':'known' if v else 'unknown','space':SPACE,'dimensions':512,'encoder':'sha256 signed counts; Unicode casefold word runs; L2; float32 storage','input_sha256':sha(text),'vector':v}

class PublicationGate:
    """Native COPY requires checkpoint exclusion from other write transactions.

    Ordinary independent receipt writes can overlap. Only native publication or ordinary
    receipt writes enter these lanes; network acquisition and parsing never do.
    Writer preference bounds admission publication wait.
    """
    def __init__(self):
        self.condition=Condition()
        self.ordinary=0
        self.publishing=False
        self.waiting=0

    def __enter__(self):
        with self.condition:
            self.waiting+=1
            try:
                self.condition.wait_for(lambda: not self.publishing and not self.ordinary)
                self.publishing=True
            finally:
                self.waiting-=1
        return self

    def __exit__(self,*exc):
        with self.condition:
            self.publishing=False
            self.condition.notify_all()

    @contextmanager
    def receipt_write(self):
        with self.condition:
            self.condition.wait_for(lambda: not self.publishing and not self.waiting)
            self.ordinary+=1
        try:
            yield
        finally:
            with self.condition:
                self.ordinary-=1
                self.condition.notify_all()


class Kit:
    def __init__(self,db,root,authority,admin=False,wait_lock=False,allow_create=True,remote_credential_db=None):
        self.remote_cache={}; self.remote_fetch_budget=None; self.remote_fetches=0; self.remote_observation_cache={}; self.retrieved=set(); self.root=Path(root).resolve(strict=True) if root is not None else None; self.authority=authority; self.admin=admin
        self._tx_active=False
        from semble_retrieval import PreparedIndexes
        self.semble_indexes=PreparedIndexes()
        # COPY transactions checkpoint as part of commit. Ladybug 0.23.1
        # rolls one back when two COPY commits overlap, even on different
        # tables. Share only the native publication boundary across
        # request-local intake connections, not external acquisition/parsing.
        self.scan_publish_lock=PublicationGate()
        self.request_locks=tuple(RLock() for _ in range(32))
        self.dbpath=Path(db).resolve()
        self.remote_credential_db=Path(remote_credential_db).resolve() if remote_credential_db is not None else self.dbpath
        if (root is None) != (authority is None): raise ValueError('Supply root and authority together')
        if (self.root is None or not allow_create) and not self.dbpath.is_file(): raise ValueError('Database does not exist; create it explicitly')
        if self.root is not None and self.dbpath.is_relative_to(self.root): raise ValueError('database must be outside source scope')
        self.dbpath.parent.mkdir(parents=True,exist_ok=True)
        lockpath=self.dbpath.with_suffix(self.dbpath.suffix+'.lock')
        self.lock=os.fdopen(os.open(lockpath,os.O_WRONLY|os.O_CREAT|os.O_NOFOLLOW,0o600),'a')
        try: fcntl.flock(self.lock,fcntl.LOCK_EX | (0 if wait_lock else fcntl.LOCK_NB))
        except BlockingIOError:
            self.lock.close()
            raise ValueError('database_busy: one Ladybug database owner at a time')
        self.file_lock=None
        try:
            lock_info=os.fstat(self.lock.fileno()); path_info=lockpath.stat()
            if (lock_info.st_dev,lock_info.st_ino)!=(path_info.st_dev,path_info.st_ino): raise ValueError('Database lock replaced while acquiring; reconnect')
            if not allow_create and not self.dbpath.is_file(): raise ValueError('Database no longer exists')
            if self.dbpath.is_file() and sys.platform != 'darwin':
                self.file_lock=os.open(self.dbpath,os.O_RDONLY|os.O_NOFOLLOW)
                try: fcntl.flock(self.file_lock,fcntl.LOCK_EX | (0 if wait_lock else fcntl.LOCK_NB))
                except BlockingIOError: raise ValueError('database_busy: native file already owned')
            self.buffer_pool_bytes=int(os.environ.get("JITK_LADYBUG_BUFFER_MB","1024"))*1024*1024
            self.db=lb.Database(str(self.dbpath),buffer_pool_size=self.buffer_pool_bytes,max_num_threads=2,checkpoint_threshold=128*1024*1024); self.c=lb.Connection(self.db)
            if self.file_lock is None:
                self.file_lock=os.open(self.dbpath,os.O_RDONLY|os.O_NOFOLLOW)
                # Darwin Ladybug owns the native flock; a second open-file
                # description cannot acquire it, even in this process.
                if sys.platform != 'darwin':
                    fcntl.flock(self.file_lock,fcntl.LOCK_EX|fcntl.LOCK_NB)
            info=os.fstat(self.file_lock); self.file_identity=(info.st_dev,info.st_ino)
        except BaseException:
            if self.file_lock is not None: os.close(self.file_lock)
            self.lock.close()
            raise
        binding={'authority':self.authority,'root':str(self.root),'native_layout':'universal-0.23.1-typed-v3'}
        try:
            tables={row[1] for row in self.q('CALL show_tables() RETURN *')}
            if tables:
                if 'JConfig' not in tables: raise ValueError('unrecognized database layout; rebuild via upgrade path')
                existing=self.q("MATCH (n:JConfig {id:'scope'}) RETURN n.value")
                if not existing or isinstance(existing[0][0],str):
                    raise ValueError('native_layout_upgrade_required: rebuild into a fresh database')
                stored=decode(existing[0][0])
                if self.root is None:
                    self.root=Path(stored['root']).resolve(strict=True)
                    self.authority=stored['authority']
                    if self.dbpath.is_relative_to(self.root): raise ValueError('database must be outside source scope')
                    binding={'authority':self.authority,'root':str(self.root),'native_layout':'universal-0.23.1-typed-v3'}
                if stored!=binding: raise ValueError('target scope mismatch')
            elif self.root is None:
                raise ValueError('Existing database lacks a native scope; explicit initialization required')
        except BaseException:
            self.close(); raise
        for q in [
            NATIVE_DDL, CHUNK_DDL,
            DDL,
            EDGE_DDL,
            'CREATE NODE TABLE IF NOT EXISTS JReceipt(sourceKey STRING PRIMARY KEY, version STRING, count INT64)',
            'CREATE NODE TABLE IF NOT EXISTS JUse(id STRING PRIMARY KEY, item STRING, cue STRING, day STRING, anchor '+VALUE_DDL+')',
            'CREATE NODE TABLE IF NOT EXISTS JRetainedFinding(operationId STRING PRIMARY KEY, item STRING, version STRING, finding '+VALUE_DDL+')',
            'CREATE NODE TABLE IF NOT EXISTS JConfig(id STRING PRIMARY KEY, value '+VALUE_DDL+')',
        ]: self.q(q)
        # Add only derived coordinate fields, never modify parser observations.
        columns={r[1] for r in self.q("CALL table_info('JItem') RETURN *")}
        for name,typ in (('startChar','INT64'),('endChar','INT64'),('nameFromSpan','BOOL'),('deterministicAssessment','STRING'),('ngramVec','FLOAT[512]'),('semanticVec','FLOAT[256]'),('candidateInput','STRING'),('semanticSpace','STRING')):
            if name not in columns: self.q('ALTER TABLE JItem ADD '+name+' '+typ)
        binding={'authority':self.authority,'root':str(self.root),'native_layout':'universal-0.23.1-typed-v3'}
        existing=self.q("MATCH (n:JConfig {id:'scope'}) RETURN n.value")
        if existing and decode(existing[0][0])!=binding:
            self.close(); raise ValueError('target scope mismatch')
        if not existing:
            if self.q('MATCH (n:JItem) RETURN count(n)')[0][0]:
                self.close(); raise ValueError('unbound existing kit requires explicit migration')
            self.q("CREATE (n:JConfig {id:'scope',value:$v})",v=encode(binding))
        # Native lifecycle metadata only. Existing learned-use records are preserved.
        if not any(row[1]=='anchor' for row in self.q("CALL table_info('JUse') RETURN *")):
            self.q('ALTER TABLE JUse ADD anchor '+VALUE_DDL)

    def verify_file_identity(self):
        try: info=self.dbpath.stat()
        except OSError as error: raise ValueError('Database path changed while open; stop and reconnect') from error
        if (info.st_dev,info.st_ino)!=self.file_identity: raise ValueError('Database file replaced while open; stop and reconnect')
    def close(self):
        try: self.c.close(); self.db.close()
        finally:
            if self.file_lock is not None: os.close(self.file_lock)
            self.lock.close()
    def q(self,query,**p):
        return execute(self.c, query, p or None)
    @contextmanager
    def read_snapshot(self):
        """Borrow the existing Database, never its connection or request state.

        Native read-only MVCC keeps all queries in a retrieval on one snapshot;
        the original source still has to pass its ordinary version/span checks.
        This facade does not acquire or release ownership of the database file.
        """
        reader=copy(self)
        reader.c=lb.Connection(self.db)
        reader._tx_active=False
        reader.remote_cache={}; reader.remote_observation_cache={}
        reader.remote_fetch_budget=None; reader.remote_fetches=0; reader.retrieved=set()
        try:
            reader.q('BEGIN TRANSACTION READ ONLY')
            yield reader
        finally:
            # Closing the public connection releases its read transaction even
            # when a failed query has already terminated it.
            reader.c.close()
    @contextmanager
    def intake_connection(self):
        """Borrow the existing Database on a request-local write connection.

        No new file owner or outer transaction. The caller reserves exact
        independent source keys and excludes lifecycle mutations until all
        active admissions finalize. COPY-bearing publications use the shared
        native gate; external acquisition/extraction does not.
        """
        intake=copy(self)
        intake.c=lb.Connection(self.db)
        intake._tx_active=False
        intake.remote_cache={}; intake.remote_observation_cache={}
        intake.remote_fetch_budget=None; intake.remote_fetches=0; intake.retrieved=set()
        try:
            yield intake
        finally:
            intake.c.close()
    @contextmanager
    def tx(self, *, bulk=False):
        # Ladybug Python 0.23.1 caches prepared plans by scan-object identity.
        # A long-lived connection retains every distinct Arrow COPY batch.
        # Close the entire COPY-bearing transaction's public connection at
        # its terminal boundary, never between BEGIN and COMMIT/ROLLBACK.
        # The request-local facade owns this temporary binding; all
        # connections still use the same native Database and file owner.
        if self._tx_active: raise RuntimeError('nested transaction is not supported')
        previous=self.c
        if bulk: self.c=lb.Connection(self.db)
        self._tx_active=True
        primary=None
        try:
            self.q('BEGIN TRANSACTION')
            try: yield
            except BaseException:
                try: self.q('ROLLBACK')
                except Exception: pass
                raise
            # A failed commit may already be durable. Never rollback/replay an
            # unknown outcome. Follow the native explicit checkpoint-only remedy.
            try: self.q('COMMIT')
            except RuntimeError as error:
                if 'Transaction committed successfully, but the checkpoint it requires failed' not in str(error):
                    raise
                self.q('CHECKPOINT')
        except BaseException as error:
            primary=error
            raise
        finally:
            self._tx_active=False
            if bulk:
                scoped=self.c
                self.c=previous
                # A cleanup exception must not hide the original transaction
                # failure (in particular an indeterminate commit result).
                try: scoped.close()
                except Exception as cleanup_error:
                    if primary is None: raise
                    primary.add_note('Scoped native connection cleanup failed: '+type(cleanup_error).__name__)
    def path(self,key):
        p=(self.root/key).resolve()
        if not p.is_relative_to(self.root): raise ValueError('source_inaccessible')
        return p
    def remote_meta(self,key):
        row=self.q("MATCH (n:JConfig {id:$id}) RETURN n.value",id='remote:'+key)
        return decode(row[0][0]) if row else None
    def extractor_key(self,key):
        meta=self.remote_meta(key) if key.startswith('remote/') else None
        return remote.extractor_key(meta['url'],key,meta.get('parser_hint')) if meta else key
    def list_sources(self):
        """Inventory native source tags without opening or fetching any source."""
        receipts={key:(version,count) for key,version,count in self.q(
            'MATCH (r:JReceipt) RETURN r.sourceKey,r.version,r.count')}
        remotes={tag[len('remote:'):]:decode(value) for tag,value in self.q(
            "MATCH (n:JConfig) WHERE n.id STARTS WITH 'remote:' RETURN n.id,n.value")}
        result=[]
        from rebuild_recovery import intent
        plan = intent(self) or {}
        pending = [] if plan.get('complete') else plan.get('keys',[])
        for key in sorted(receipts.keys() | remotes.keys() | set(pending)):
            version,count=receipts.get(key,(None,0))
            meta=remotes.get(key)
            result.append({'key':key,'locator':meta['url'] if meta else key,
                           'mode':meta['mode'] if meta else 'ingest',
                           'kind':remote.kind(meta['url']) if meta else 'file',
                           'version':version,'count':count,
                           'state':'admitted' if key in receipts else 'registered_pending',
                           **(remote.provenance(meta['url']) if meta else {}),
                           **({'parser_hint':meta['parser_hint']} if meta and 'parser_hint' in meta else {})})
        return result
    def source_bytes(self,key):
        meta=self.remote_meta(key) if key.startswith('remote/') else None
        if not meta: return self.path(key).read_bytes()
        if remote.locator(meta['url'])!=key: raise ValueError('corrupt_record')
        if key not in self.remote_cache:
            if self.remote_fetch_budget is not None and self.remote_fetches>=self.remote_fetch_budget: raise ValueError('source_inaccessible')
            self.remote_fetches+=1
            if len(self.remote_cache)>=4: self.remote_cache.clear()
            self.remote_cache[key]=remote.fetch(meta['url'],self.remote_credential_db)
        return self.remote_cache[key]
    def scan_remote(self,url,mode,*,remote_admission=False,owner_readers=False,parser_hint=remote.AUTO_FORMAT,before_refresh=None):
        if not self.admin and not remote_admission: raise PermissionError('source admission authorization required')
        key=remote.locator(url)
        if getattr(self,'intake_source_keys',None) is not None and key not in self.intake_source_keys:
            raise ValueError('source_changed')
        meta=self.remote_meta(key)
        if meta and meta['mode']!=mode: raise ValueError('version_conflict')
        if meta and meta['url']!=url: raise ValueError('source_changed')
        if not meta and self.path(key).exists(): raise ValueError('version_conflict')
        # A narrow legacy admission grant must not inherit the owner's CLI login.
        with remote.acquire(url,self.remote_credential_db,authenticated=self.admin or owner_readers) as access:
            raw,media_type=access.raw,access.media_type; version='sha256:'+sha(raw)
            receipt=self.q('MATCH (r:JReceipt {sourceKey:$k}) RETURN r.version,r.count',k=key)
            if receipt:
                if receipt[0][0]==version:
                    self.remote_cache[key]=raw
                    pending=False
                    if before_refresh is not None:
                        # Receipt publication can precede reconciliation. The native
                        # inactive rows/obsolete observations are durable recovery
                        # evidence, including abandoned candidate emission.
                        pending=bool(self.q('MATCH (n:JItem) WHERE n.sourceKey=$key AND n.active=false RETURN count(n)',key=key)[0][0] or
                                     self.q('MATCH (n:JNative) WHERE n.sourceKey=$key AND n.version<>$version RETURN count(n)',key=key,version=version)[0][0])
                        if pending:
                            self.remote_observation_cache.clear()
                            before_refresh(key)
                    return {'key':key,'status':'unchanged','count':receipt[0][1],'source_mode':mode,'url':url,**({'reconciliation_pending':True} if pending else {})}
                if before_refresh is None or remote.immutable_locator(url): raise ValueError('source_changed')
            hint=meta['parser_hint'] if meta is not None and 'parser_hint' in meta else remote.format_hint(url,key,media_type) if parser_hint is remote.AUTO_FORMAT else parser_hint
            obs=access.parse(remote.extractor_key(url,key,hint))
        if obs['completion']!='complete': raise ValueError('incomplete_native_payload')
        native_id=identity(self.authority,key,version,'native','source')
        self.remote_cache[key]=raw
        if receipt:
            # Reference-only prior bytes are not authoritative after a digest change.
            self.remote_observation_cache.clear()
            before_refresh(key)
        # Metadata is an authoritative locator, never a source payload copy.
        with self.scan_publish_lock:
            self.q('MERGE (n:JConfig {id:$id}) SET n.value=$v',id='remote:'+key,v=encode({'url':url,'mode':mode,**({'parser_hint':hint} if hint is not None else {})}))
            rows=self.admit_pending([(native_id,key,version,obs,raw)],references={native_id:url} if mode=='reference' else {})
        return {**rows[0],'source_mode':mode,'url':url,'refreshed':bool(receipt)}
    def files(self,scope):
        p=self.path(scope)
        if p.is_file(): return [p]
        if not p.is_dir(): raise ValueError('source_inaccessible')
        return sorted(x for x in p.rglob('*') if x.is_file() and not x.is_symlink() and '.git' not in x.relative_to(self.root).parts)
    def key(self,p): return p.relative_to(self.root).as_posix()
    def unpack_row(self,row,cache):
        v=dict(zip(NAMES,row)); ref=v['nativeId']
        if ref not in cache:
            obs=self.read_observation(ref)
            units=[{'key':'source','kind':'source','native':{'parser':obs['parser']},'parent':None}]+writer_units(obs)
            ids=[identity(self.authority,v['sourceKey'],v['version'],u['kind'],u['key']) for u in units]
            native={u['key']:{'parser':obs['parser'],'value':u['native']} for u in units}
            observed=defaultdict(list)
            for i,u in enumerate(units[1:],1):
                parent=0 if u['parent'] is None else u['parent']+1
                observed[ids[parent]].append({'subject':ids[parent],'target':ids[i],'predicate':'contains','origin':'native-parser',
                    'qualification':'observed','evidence':{'source_version':v['version'],'child_key':u['key']},'order':i})
            roots=self.q("MATCH (s:JNative {id:$ref}) RETURN s.sourceText",ref=ref)
            root_text=roots[0][0] if roots else None
            ref_values=None
            meta=self.remote_meta(v['sourceKey']) if v['sourceKey'].startswith('remote/') else None
            if meta and meta['mode']=='reference':
                raw=self.source_bytes(v['sourceKey'])
                ref_values={r['unit_key']:r['values'] for r in self.make_records(v['sourceKey'],raw,obs)}
            actual=defaultdict(dict)
            for edge_row in self.q("MATCH (a:JItem)-[e:JEdge]->(b:JItem) WHERE a.nativeId=$ref AND (e.origin<>'native-parser' OR e.predicate<>'contains') RETURN "+EDGE_SELECT,ref=ref):
                try: actual[edge_row[0]][edge_row[2]]=unpack_edge(edge_row,dump,sha,self.edge_references)
                except (ValueError,TypeError,KeyError): pass # independent audit reports malformed actual edge
            cache[ref]=(native,observed,root_text,actual,obs,ref_values)
        native,observed,root_text,actual,obs,ref_values=cache[ref]
        record=unpack(row,self.authority,native[v['unitKey']],observed.get(v['id'],[]))
        if ref_values is not None: record['values']=ref_values[v['unitKey']]
        elif v['startChar'] is not None:
            if root_text is None or not 0<=v['startChar']<=v['endChar']<=len(root_text):
                raise ValueError('invalid lexical reference')
            record['values']['lexical']=root_text[v['startChar']:v['endChar']]
            if v['nameFromSpan']: record['values']['name']=record['values']['lexical']
        # Relationship references are metadata; a complete edge is persisted only
        # in the native graph. Independently rederive a missing expected edge.
        keys=nullable(v['record']).get('relation_keys',[])
        if keys:
            candidates=dict(actual.get(v['id'],{}))
            if any(key not in candidates for key in keys):
                for e in self.reconstruct_relations(record,obs): candidates[sha(dump(e))]=e
            if any(key not in candidates for key in keys): raise ValueError('unresolved expected native relation')
            record['relations'].extend(candidates[key] for key in keys)
        if record['proximity'].get('status')=='known':
            record['proximity']['vector']=vector(self.search_text(record))
        return record
    def reconstruct_relations(self,r,obs):
        # Only already-declared relationships, validated by the stored hash, are
        # materialized by unpack; candidates are not automatic new discoveries.
        candidates=[]; source=r['source']; id=r['id']
        if r['kind']=='office_xml_node':
            group=self.deterministic_group_edge(r,obs=obs)
            if group: candidates.append(group)
        if r['kind']=='markdown_event':
            ordinal=int(r['unit_key'].split('/')[0]); parent=markdown_group(obs,ordinal)
            if parent is not None:
                target=identity(self.authority,source['key'],source['version'],'markdown_event',f'{parent}/event')
                if target!=id:
                    candidates.append({'subject':id,'target':target,'predicate':'part_of','origin':'deterministic-enrichment','qualification':'derived','evidence':{'source_version':source['version'],'start_event':parent,'member_event':ordinal}})
            event=r['native']['value'].get('event'); start=event.get('Start') if isinstance(event,dict) else None
            link=start.get('Link') if isinstance(start,dict) else None
            href=link.get('dest_url') if isinstance(link,dict) else None
            if href and '://' not in href and not href.startswith('#'):
                try:
                    key=self.key(self.path(str(Path(source['key']).parent/href.split('#')[0])))
                    versions={v for v, in self.q('MATCH (n:JItem) WHERE n.sourceKey=$key AND n.kind=$kind RETURN n.version',key=key,kind='source')}
                    versions.update(v for v, in self.q('MATCH (n:JReceipt {sourceKey:$key}) RETURN n.version',key=key))
                    for version in sorted(versions):
                        target=identity(self.authority,key,version,'source','source')
                        candidates.append({'subject':id,'target':target,'predicate':'links_to','origin':'native-parser','qualification':'observed','evidence':{'href':href,'source_version':source['version']}})
                except ValueError: pass
        for f in r['findings']:
            try: candidates.extend(self.finding_edges(id,source['version'],f))
            except ValueError: pass
        return candidates
    def get(self,id: str):
        rows=self.q('MATCH (n:JItem {id:$id}) WHERE n.touch IS NOT NULL RETURN '+SELECT,id=id)
        if not rows: raise ValueError('unknown_id')
        r=self.unpack_row(rows[0],{}); self.path(r['source']['key']); return r
    def recorded_get(self,id):
        """Read admitted values, never acquire a reference-mode original."""
        rows=self.q('MATCH (n:JItem {id:$id}) WHERE n.touch IS NOT NULL RETURN '+SELECT+',n.vec',id=id)
        if not rows: raise ValueError('unknown_id')
        row=rows[0][:-1]; v=dict(zip(NAMES,row))
        if identity(self.authority,v['sourceKey'],v['version'],v['kind'],v['unitKey'])!=id:
            raise ValueError('corrupt_record')
        self.path(v['sourceKey'])
        meta=self.remote_meta(v['sourceKey']) if v['sourceKey'].startswith('remote/') else None
        if not meta or meta['mode']!='reference':
            return self.unpack_row(row,{}),[]
        native=self.q('MATCH (s:JNative {id:$ref}) RETURN s.payload',ref=v['nativeId'])
        if not native: raise ValueError('incomplete_native_payload')
        descriptor=decode(native[0][0])
        if descriptor.get('storage')!='external-reference-v1': raise ValueError('corrupt_record')
        # Native parser output and lexical body were deliberately referenced,
        # not retained by this admission mode. Return actual recorded values
        # and relationships, not a fabricated reconstructed native payload.
        edges=[unpack_edge(e,dump,sha,self.edge_references) for e in self.q(
            'MATCH (a:JItem {id:$id})-[e:JEdge]->(b:JItem) RETURN '+EDGE_SELECT,id=id)]
        record=unpack(row,self.authority,{'parser':descriptor['parser'],'value':None},edges)
        if record['proximity'].get('status')=='known':
            record['proximity']['vector']=rows[0][-1]
        return record,['Reference-mode native payload and body require explicit original resolution; only recorded values returned']
    def records(self,scope='.',active=True):
        scope=self.key(self.path(scope))
        predicate='n.active=$active'
        params={'active':active}
        if scope!='.':
            predicate+=' AND (n.sourceKey=$key OR n.sourceKey STARTS WITH $prefix)'
            params.update(key=scope,prefix=scope+'/')
        rows=self.q('MATCH (n:JItem) WHERE '+predicate+' RETURN '+SELECT+' ORDER BY n.sourceKey',**params)
        cache={}; return [self.unpack_row(row,cache) for row in rows]
    def save(self,r,searchable=None):
        author=sha(dump({'kind':r['kind'],'values':r['values'],'native':stable_unit(r['native']['value'])}))
        machine=sha(dump(r.get('findings',[])))
        r['evolution']={'profile':'ladybug-logical-v1','author_sha256':author,'machine_sha256':machine,'logical_sha256':sha(dump([author,machine]))}
        coords=self.q('MATCH (n:JItem {id:$id}) RETURN n.startChar,n.endChar',id=r['id'])
        char_span=coords[0] if coords and coords[0][0] is not None else None
        if char_span is None and r['values']['lexical'] and r['location']['span']:
            raw=self.source_bytes(r['source']['key']); a,b=r['location']['span']
            try:
                start=len(raw[:a].decode('utf8')); end=start+len(raw[a:b].decode('utf8'))
                if raw[a:b].decode('utf8')==r['values']['lexical']: char_span=[start,end]
            except UnicodeError: pass
        row=pack(r,dump,char_span)
        meta=self.remote_meta(r['source']['key']) if r['source']['key'].startswith('remote/') else None
        if meta and meta['mode']=='reference':
            row['lexical']=None
            if r['kind']=='markdown_event': row['name']=None
        setters=','.join('n.'+k+'='+('CAST($'+k+' AS '+VALUE_DDL+')' if k=='record' else '$'+k) for k in NAMES if k!='id')
        self.q('MERGE (n:JItem {id:$id}) SET '+setters,**row)
    def search_text(self,r): return knowledge_input(r)
    def edge_references(self,owner,operation):
        rows=self.q('MATCH (n:JItem {id:$id}) RETURN n.record',id=owner)
        for f in nullable(rows[0][0]).get('findings',[]) if rows else []:
            if f['operation_id']==operation: return self.finding_refs(unpack_finding(f))
        raise ValueError('missing edge finding evidence')
    def edge(self,e):
        row=pack_edge(e,dump,sha)
        setters=','.join('e.'+k+'='+('CAST($'+k+' AS '+VALUE_DDL+')' if k=='data' else '$'+k) for k in EDGE_NAMES[3:])
        self.q('MATCH (a:JItem {id:$source}),(b:JItem {id:$target}) MERGE (a)-[e:JEdge {edgeKey:$edgeKey}]->(b) SET '+setters,**row)
    def admission_units(self,key,raw,obs):
        # The same existing writer crosswalk; reused for deterministic assessment.
        meta=self.remote_meta(key) if key.startswith('remote/') else None
        source_name=remote.provenance(meta['url']).get('provider_filename') if meta else None
        units=[{'key':'source','kind':'source','name':source_name,'span':[0,len(raw)],'native':{'parser':obs['parser']},'parent':None}]+writer_units(obs)
        # Native Tree-sitter field-name relationships identify the name node.
        # Read the source coordinates, not a second parser or heuristic.
        for u in units[1:]:
            native=u['native']
            if isinstance(native,dict) and native.get('field')=='name' and u['parent'] is not None and u['span']:
                a,b=u['span']
                units[u['parent']+1]['name']=raw[a:b].decode('utf-8',errors='replace')
        return units,any(row['kind'] in TEXT_OUTPUT_KINDS for row in obs['payload'])
    def make_records(self,key,raw,obs):
        source_digest=sha(raw); version='sha256:'+source_digest; source={'authority':self.authority,'key':key,'version':version}
        units,text_bytes=self.admission_units(key,raw,obs)
        out=[]
        for u in units:
            id=identity(self.authority,key,version,u['kind'],u['key'])
            span=u['span']; body=raw[span[0]:span[1]] if span else None
            # Lexical text only when the settled extractor parsed the bytes as text
            # (its own output kinds). Image/PDF/Office/unsupported outputs are binary:
            # U+FFFD-decoding them invented "text" (a PNG became 321 K characters).
            # Text sources keep the unchanged lenient decode, so a few non-UTF-8
            # bytes do not remove lexical access.
            lex=body.decode('utf-8',errors='replace') if body is not None and obs['parser']!='opaque' and text_bytes else ''
            r={'schema':'ukc/1','id':id,'source':source,'kind':u['kind'],'unit_key':u['key'],'normalization':'ladybug-universal-v1',
            'location':{'status':'known' if span else 'unknown','unit':'utf8-byte' if obs['parser']!='opaque' else 'byte','span':span},
            'relations':[],'proximity':{'status':'unknown'},'values':{'name':u['name'],'lexical':lex},'native':{'parser':obs['parser'],'value':u['native'],'observation_id':identity(self.authority,key,version,'native','source')},
            'evidence':{'source_sha256':source_digest,'span_sha256':sha(body) if body is not None else None},'lifecycle':{'touch':0},'findings':[]}
            out.append(r)
        for i,u in enumerate(units[1:],1):
            p=0 if u['parent'] is None else u['parent']+1
            out[p]['relations'].append({'subject':out[p]['id'],'target':out[i]['id'],'predicate':'contains','origin':'native-parser','qualification':'observed','evidence':{'source_version':version,'child_key':u['key']},'order':i})
        return out
    def store_observation(self,id,key,version,obs):
        self.store_observations([(id,key,version,obs)])
    def store_observations(self,observations,references=None):
        references=references or {}
        if not observations: return
        native=[]; chunks=[]; ids=[]
        for observation in observations:
            id,key,version,obs=observation[:4]
            ids.append(id); source_text=None
            if id not in references and any(r['kind'] in TEXT_OUTPUT_KINDS for r in obs['payload']):
                raw=observation[4] if len(observation)==5 else self.source_bytes(key)
                if 'sha256:'+sha(raw)!=version: raise ValueError('source_changed')
                source_text=raw.decode('utf-8',errors='replace')
            if id in references:
                meta={"storage":"external-reference-v1","url":references[id],"parser":obs["parser"],"stable_sha256":stable_observation_digest(obs)}
            else:
                # Decode the settled extractor's wire representation exactly once
                # at the destination boundary. Persist native typed fields only.
                supplied={**obs,'payload':[{**r,'payload':json.loads(r['payload'])} for r in obs['payload']]}
                digest=sha(dump(supplied))
                trees=[]
                for row in supplied['payload']:
                    value=row['payload']
                    if row['kind']=='tree_sitter' and isinstance(value,dict) and set(value)=={'nodes','ranges'} and all(set(n)==TREE_KEYS for n in value['nodes']):
                        trees.append((row['ordinal'],value['nodes']))
                        value['nodes']=[]
                values=encode(supplied,source_text)
                parts=[dict(payload=values[i:i+2048]) for i in range(0,len(values),2048)]
                for ordinal,nodes in trees:
                    parts.extend(dict(treeOrdinal=ordinal,treeNodes=nodes[i:i+2048]) for i in range(0,len(nodes),2048))
                chunks.extend(dict(id=id+':'+str(i),observationId=id,ordinal=i,**part) for i,part in enumerate(parts))
                meta={'storage':'native-typed-v1','sha256':digest,'count':len(parts)}
            native.append(dict(id=id,sourceKey=key,version=version,payload=encode(meta),sourceText=source_text))
        with self.tx(bulk=True):
            self.q('MATCH (c:JNativeChunk) WHERE c.observationId IN $ids DELETE c',ids=ids)
            self.q('MATCH (n:JNative) WHERE n.id IN $ids DELETE n',ids=ids)
            copy_table(self.c,'JNativeChunk',chunks,CHUNK_SCHEMA)
            copy_table(self.c,'JNative',native,NATIVE_SCHEMA)
    def read_observation(self,id):
        rows=self.q('MATCH (n:JNative {id:$id}) RETURN n.payload,n.sourceKey,n.version,n.sourceText',id=id)
        if not rows: raise ValueError('incomplete_native_payload')
        meta=decode(rows[0][0])
        if meta.get('storage')=='external-reference-v1':
            key,version=rows[0][1:3]; raw=self.source_bytes(key)
            if 'sha256:'+sha(raw)!=version: raise ValueError('source_changed')
            if id not in self.remote_observation_cache:
                obs=parse(raw,self.extractor_key(key))
                if stable_observation_digest(obs)!=meta['stable_sha256']: raise ValueError('corrupt_record')
                if len(self.remote_observation_cache)>=4: self.remote_observation_cache.clear()
                self.remote_observation_cache[id]=obs
            return self.remote_observation_cache[id]
        if meta.get('storage')!='native-typed-v1': raise ValueError('corrupt_record')
        parts=self.q('MATCH (c:JNativeChunk) WHERE c.observationId=$id RETURN c.ordinal,c.payload,c.treeOrdinal,c.treeNodes ORDER BY c.ordinal',id=id)
        if [x[0] for x in parts]!=list(range(meta['count'])): raise ValueError('incomplete_native_payload')
        supplied=decode([value for _,part,_,_ in parts if part is not None for value in part],rows[0][3])
        for _,_,ordinal,nodes in parts:
            if nodes is not None:
                supplied['payload'][ordinal]['payload']['nodes'].extend(nodes)
        if sha(dump(supplied))!=meta['sha256']: raise ValueError('corrupt_record')
        # Reconstruct the established extractor transport for existing callers.
        return {**supplied,'payload':[{**r,'payload':json.dumps(r['payload'],ensure_ascii=False,separators=(',',':'))} for r in supplied['payload']]}
    def scan_one(self,p):
        return self.scan_batch([p])[0]
    def scan_batch(self,paths):
        """One bounded native emission and separate KP transaction.
        Source observations are unchanged; batch boundaries do not group knowledge.
        """
        results=[]; pending=[]
        for p in paths:
            key=self.key(p)
            try:
                if getattr(self,'intake_source_keys',None) is not None:
                    if key not in self.intake_source_keys or self.path(key)!=p:
                        raise ValueError('source_changed')
                if key.startswith('remote/') and self.remote_meta(key): raise ValueError('version_conflict')
                raw=p.read_bytes(); version='sha256:'+sha(raw)
                receipt=self.q('MATCH (r:JReceipt {sourceKey:$k}) RETURN r.version,r.count',k=key)
                count=self.q('MATCH (n:JItem) WHERE n.sourceKey=$k AND n.version=$v AND n.active=true RETURN count(n)',k=key,v=version)[0][0]
                if receipt==[[version,count]] and count>0:
                    results.append({'key':key,'status':'unchanged','count':count}); continue
                obs=parse(raw,key); native_id=identity(self.authority,key,version,'native','source')
                pending.append((native_id,key,version,obs,raw))
            except (NativeQueryTimeout,NativeQueryCancelled):
                raise
            except Exception as e:
                results.append({'key':key,'status':'failed','error':str(e)})
        with self.scan_publish_lock:
            return self.admit_pending(pending,results)
    def admit_pending(self,pending,results=None,references=None):
        references=references or {}
        """Existing native emitter → KP writer boundary for verified observations.
        Normal scan parses input; explicit interchange verifies original source
        and its native observation before entering exactly this same boundary.
        """
        results=[] if results is None else results
        if not pending: return results
        # Only native admission belongs in this call. Any uncertain outcome
        # propagates; do not retry a native transaction blindly.
        self.store_observations(pending,references) if references else self.store_observations(pending)
        ready=[]
        for id,key,version,original,raw in pending:
            obs=original if id in references else self.read_observation(id)
            if obs['completion']!='complete':
                results.append({'key':key,'status':'failed','error':'universal extraction incomplete: '+str(obs['diagnostic'])})
                continue
            ready.append((key,version,self.make_records(key,raw,obs)))
        if not ready: return results
        keys=[k for k,v,r in ready]
        # One source lexical value, byte-to-character coordinates for native views.
        # Never derive offsets across undecodable byte sequences.
        charmaps={}; spans={key:{v for rec in records for v in (rec['location']['span'] or [])}
                            for key,version,records in ready}
        for _,key,version,_,raw in pending:
            if key not in spans: continue
            boundaries=spans[key]
            if raw.isascii():
                charmaps[key]={b:b for b in boundaries}; continue
            # Incremental decoder produces exactly the legacy replacement-decoded
            # text, including malformed bytes; only safe boundaries are referenced.
            import codecs
            decoder=codecs.getincrementaldecoder('utf-8')(errors='replace')
            offsets={0:0}; position=0; chars=0
            for boundary in sorted(boundaries|{len(raw)}):
                if not 0<=boundary<=len(raw): continue
                chars+=len(decoder.decode(raw[position:boundary],final=boundary==len(raw)))
                if not decoder.getstate()[0]: offsets[boundary]=chars
                position=boundary
            charmaps[key]=offsets
        with self.tx(bulk=True):
            existing={row[0]:row[1] for row in self.q('MATCH (n:JItem) WHERE n.sourceKey IN $keys RETURN n.id,n.touch',keys=keys)}
            fresh=[]; edges=[]; all_ids=[]
            for key,version,records in ready:
                for r in records:
                    all_ids.append(r['id'])
                    if existing.get(r['id']) is not None: continue
                    author=sha(dump({'kind':r['kind'],'values':r['values'],'native':stable_unit(r['native']['value'])}))
                    machine=sha(dump(r.get('findings',[])))
                    r['evolution']={'profile':'ladybug-logical-v1','author_sha256':author,'machine_sha256':machine,'logical_sha256':sha(dump([author,machine]))}
                    span=r['location']['span']; offsets=charmaps.get(key,{})
                    char_span=([offsets[span[0]],offsets[span[1]]] if r['values']['lexical'] and span and span[0] in offsets and span[1] in offsets else None)
                    if char_span is not None:
                        source_text=records[0]['values']['lexical']
                        if source_text[char_span[0]:char_span[1]]!=r['values']['lexical']: char_span=None
                    row=pack(r,dump,char_span)
                    if r['native']['observation_id'] in references:
                        row['lexical']=None
                        # Source-derived names are also reconstructed; keep no copied body.
                        if r['kind']=='markdown_event': row['name']=None
                    fresh.append(row)
                    for e in r['relations']:
                        edges.append(pack_edge(e,dump,sha))
            self.q('MATCH (n:JItem) WHERE n.sourceKey IN $keys SET n.active=false',keys=keys)
            # New records are complete on their first write. Old interrupted
            # skeletons remain recoverable without resetting existing enrichment.
            new_rows=[row for row in fresh if row['id'] not in existing]
            legacy_rows=[row for row in fresh if row['id'] in existing]
            copy_table(self.c,'JItem',new_rows,ITEM_SCHEMA)
            setters=','.join('n.'+f.name+'=CAST(row.'+f.name+' AS '+(VALUE_DDL if f.type==VALUE_TYPE else 'STRING' if pa.types.is_string(f.type) else 'BOOL' if pa.types.is_boolean(f.type) else 'INT32' if pa.types.is_int32(f.type) else 'INT64')+')' for f in ITEM_SCHEMA if f.name not in ('id','sourceKey','version','kind','unitKey','nativeId'))
            for start in range(0,len(legacy_rows),512):
                self.q('UNWIND $rows AS row MATCH (n:JItem {id:row.id}) SET '+setters,rows=legacy_rows[start:start+512])
            copy_table(self.c,'JEdge',edges,EDGE_SCHEMA)
            # Native vectorized membership update; one explicit transaction.
            reactivate=[id for id in all_ids if id in existing]
            if reactivate: self.q('MATCH (n:JItem) WHERE n.id IN $ids SET n.active=true',ids=reactivate)
            for key,version,records in ready:
                self.q('MERGE (r:JReceipt {sourceKey:$k}) SET r.version=$v,r.count=$n',k=key,v=version,n=len(records))
        results.extend({'key':key,'status':'admitted','count':len(records)} for key,version,records in ready)
        return results
    def observed_edge_gaps(self,scope='.',contains_only=False):
        # Compare actual native endpoints and canonical payload, not node receipts.
        # Source observations in records are authoritative for deterministic topology.
        key=self.key(self.path(scope))
        rows=[(r['source']['key'],r) for r in self.records(scope)]
        edge_query='MATCH (a:JItem)-[e:JEdge]->(b:JItem) WHERE a.active=true AND b.active=true'
        edge_rows=self.q(edge_query+' RETURN '+EDGE_SELECT) if key=='.' else self.q(edge_query+' AND (a.sourceKey=$k OR a.sourceKey STARTS WITH $prefix) RETURN '+EDGE_SELECT,k=key,prefix=key+'/')
        actual=set()
        for row in edge_rows:
            try: actual.add((row[0],row[1],row[2],dump(unpack_edge(row,dump,sha,self.edge_references))))
            except (ValueError,KeyError,TypeError): pass
        gaps=[]
        for source,record in rows:
            for edge in record['relations']:
                if edge['origin']!='native-parser' or contains_only and edge['predicate']!='contains': continue
                payload=dump(edge)
                if (edge['subject'],edge['target'],sha(payload),payload) not in actual:
                    gaps.append((source,edge))
        return gaps
    def repair_observed_edges(self,gaps):
        # Only repair current version-bound observations; never infer stale edges.
        current_versions={}
        records={i:(k,v) for i,k,v in self.q('MATCH (n:JItem) WHERE n.active=true RETURN n.id,n.sourceKey,n.version')}
        def current(i):
            if i not in records: return False
            key,version=records[i]
            if key not in current_versions:
                try: current_versions[key]='sha256:'+sha(self.source_bytes(key))
                except (OSError,ValueError): current_versions[key]=None
            return current_versions[key]==version
        for _,edge in gaps:
            if current(edge['subject']) and current(edge['target']):
                self.edge(edge)
                self.checkpoint_if_needed()
        self.checkpoint_if_needed(force=True)
    def reconcile_observed_edges(self,scope='.'):
        # A corpus admission returned missing persisted relationships; root cause unconfirmed.
        # Verify after checkpoint, repair only known current relations, then verify.
        gaps=self.observed_edge_gaps(scope)
        if gaps: self.repair_observed_edges(gaps)
        after=self.observed_edge_gaps(scope) if gaps else []
        return max(0,len(gaps)-len(after)),after
    def finalize_scan(self,results,scope='.'):
        # Complete the writer's observed cross-source links; no emitter readback.
        with self.scan_publish_lock:
            self.link_sources('.')
        return 0
    def checkpoint_if_needed(self,force=False):
        wal=self.dbpath.with_suffix(self.dbpath.suffix+'.wal')
        if force and wal.exists(): self.q('CHECKPOINT')
    def observed_link(self,r,root_for):
        key=r['source']['key']; event=r['native']['value'].get('event')
        start=event.get('Start') if isinstance(event,dict) else None
        link=start.get('Link') if isinstance(start,dict) else None
        href=link.get('dest_url') if isinstance(link,dict) else None
        if not href or '://' in href or href.startswith('#'): return False,None
        try: target_key=self.key(self.path(str(Path(key).parent/href.split('#')[0])))
        except ValueError: return False,None
        target=root_for(target_key)
        return True,({'subject':r['id'],'target':target,'predicate':'links_to','origin':'native-parser',
            'qualification':'observed','evidence':{'href':href,'source_version':r['source']['version']}} if target else None)
    def link_sources(self,scope):
        scopekey=self.key(self.path(scope)); roots={}
        for key,version in self.q('MATCH (r:JReceipt) RETURN r.sourceKey,r.version'):
            if key.startswith('remote/') and self.remote_meta(key): continue
            try:
                if 'sha256:'+sha(self.source_bytes(key))==version:
                    roots[key]=identity(self.authority,key,version,'source','source')
            except (OSError,ValueError): continue
        rows=self.q('MATCH (n:JItem) WHERE n.active=true AND n.hasLink=true RETURN '+SELECT+' ORDER BY n.sourceKey')
        cache={}
        updates=[]; obsolete=[]; edges=[]
        for row in rows:
            if row[1].startswith('remote/') and self.remote_meta(row[1]): continue
            r=self.unpack_row(row,cache); key=r['source']['key']
            if scopekey!='.' and key!=scopekey and not key.startswith(scopekey+'/'): continue
            if key not in roots: continue
            valid,desired=self.observed_link(r,roots.get)
            if not valid: continue
            previous=[e for e in r['relations'] if e['predicate']=='links_to' and e['origin']=='native-parser']
            removed=[e for e in previous if e!=desired]
            added=desired is not None and desired not in previous
            if removed or added:
                obsolete.extend(sha(dump(e)) for e in removed)
                r['relations']=[e for e in r['relations'] if e not in removed]
                if added:
                    r['relations'].append(desired)
                    edges.append(pack_edge(desired,dump,sha))
                updates.append(dict(id=r['id'],record=pack(r,dump)['record']))
        if not updates: return
        with self.tx(bulk=bool(edges)):
            if obsolete: self.q('MATCH ()-[e:JEdge]->() WHERE e.edgeKey IN $keys DELETE e',keys=obsolete)
            self.q('UNWIND $rows AS row MATCH (n:JItem {id:row.id}) SET n.record=CAST(row.record AS '+VALUE_DDL+')',rows=updates)
            copy_table(self.c,'JEdge',edges,EDGE_SCHEMA)
    def scan(self,scope: str='.'):
        start=time.monotonic(); results=[]; batch=[]; source_bytes=0
        max_sources=16; max_source_bytes=2*1024*1024
        def flush():
            nonlocal batch,source_bytes
            if not batch: return
            rows=self.scan_batch(batch)
            results.extend(rows)
            if os.environ.get('JITK_SCAN_PROGRESS'):
                for r in rows: print(dump(r),file=sys.stderr,flush=True)
            batch=[];source_bytes=0
        for p in self.files(scope):
            size=p.stat().st_size
            if batch and (len(batch)>=max_sources or source_bytes+size>max_source_bytes): flush()
            batch.append(p);source_bytes+=size
        flush()
        repaired=self.finalize_scan(results,scope)
        return {'status':'partial' if any(r['status']=='failed' for r in results) else 'complete','results':results,'seconds':time.monotonic()-start,'llm_calls':0,'reconciled_observed_edges':repaired}
    def rescan(self,scope: str='.'):
        return self.rescan_many([scope])

    def lifecycle_anchors(self,scopes=None,*,exact_sources=False):
        """Read typed evidence; derive structural fingerprints from existing observations.
        A corrupt observation does not prevent same-version reset, but cannot establish
        a cross-version equivalence. Context is computed once per selected observation.
        """
        anchors={}; observations=defaultdict(dict)
        selection=' WHERE n.sourceKey IN $keys' if exact_sources else ''
        params={'keys':scopes} if exact_sources else {}
        for i,key,version,kind,span_hash,start,end,touch,active,name,name_ref,unit,ref in self.q(
                'MATCH (n:JItem)'+selection+' RETURN n.id,n.sourceKey,n.version,n.kind,n.spanHash,n.startByte,n.endByte,n.touch,n.active,n.name,n.nameFromSpan,n.unitKey,n.nativeId ORDER BY n.sourceKey',**params):
            anchors[i]={'source':key,'version':version,'kind':kind,'hash':span_hash,
                        'start':start,'end':end,'touch':touch,'active':active,
                        'named':name is not None or bool(name_ref),'context':None,'observation':ref}
            if scopes is None or self.scope_match(key,scopes):
                observations[ref][unit]=i
        for ref,by_unit in observations.items():
            try:
                obs=self.read_observation(ref)
                units=writer_units(obs)
                groups=markdown_group(obs)
                contexts={}
                def context(index):
                    if index in contexts: return contexts[index]
                    unit=units[index]; value=unit['native']; parent=unit['parent']
                    if unit['kind']=='markdown_event':
                        value=value['event']
                        ordinal=int(unit['key'].split('/')[0])
                        enclosing=groups.get(ordinal)
                        parent=markdown_indices.get(enclosing)
                    elif isinstance(value,dict) and 'native_id' in value:
                        # Tree-sitter native coordinates, ordinals and process IDs
                        # are not logical shape. Keep field, grammar and node flags.
                        fields=('kind','grammar_name','field','named','extra','missing',
                                'error','has_error','child_count','named_child_count','descendant_count')
                        value={k:value.get(k) for k in fields}
                        if parent is not None and units[parent]['parent'] is None:
                            parent=None  # document root is deliberately disposable
                    enclosing=None
                    if parent is not None:
                        pid=by_unit.get(units[parent]['key'])
                        enclosing=[context(parent),anchors[pid]['hash'] if pid else None]
                    contexts[index]=sha(dump([unit['kind'],value,enclosing]))
                    return contexts[index]
                markdown_indices={int(u['key'].split('/')[0]):i for i,u in enumerate(units) if u['kind']=='markdown_event'}
                for index,unit in enumerate(units):
                    if unit['key'] in by_unit:
                        anchors[by_unit[unit['key']]]['context']=context(index)
                if 'source' in by_unit: anchors[by_unit['source']]['context']=sha('source')
            except (ValueError,TypeError,KeyError,IndexError,RecursionError):
                # Native corruption is reported by independent verification.
                # Without structure no cross-version relink is authorized.
                for i in by_unit.values(): anchors[i]['context']=None
        counts=Counter(self.anchor_key(a,version=True) for a in anchors.values())
        for a in anchors.values(): a['unique']=counts[self.anchor_key(a,version=True)]==1
        return anchors

    @staticmethod
    def anchor_key(a,version=False):
        key=(a['source'],a['kind'],a['hash'],a['named'],a.get('context'))
        return key+(a['version'],) if version else key

    def lifecycle_resolver(self,old,now):
        """Verify source-versioned spans before reconnecting unchanged logical units.
        An ambiguous repeated unit is never chosen by nearest-coordinate guessing.
        """
        current_index=defaultdict(list)
        for i,a in now.items():
            if a['active']: current_index[self.anchor_key(a)].append(i)
        rawcache={}; verified={}; mapped={}
        def exact(i):
            if i in verified: return verified[i]
            a=now.get(i)
            if not a or not a['active'] or a['hash'] is None or a['start'] is None or a['end'] is None:
                verified[i]=False; return False
            key=a['source']
            if key not in rawcache:
                # One source at a time; maintenance must not retain corpus bytes.
                rawcache.clear()
                try:
                    raw=self.source_bytes(key); rawcache[key]=(raw,'sha256:'+sha(raw))
                except (OSError,ValueError): rawcache[key]=(None,None)
            raw,version=rawcache[key]
            verified[i]=bool(raw is not None and version==a['version'] and
                0<=a['start']<=a['end']<=len(raw) and sha(raw[a['start']:a['end']])==a['hash'])
            return verified[i]
        def resolve(i):
            if i in mapped: return mapped[i]
            before=old.get(i)
            if exact(i) and (before is None or all(before[k]==now[i][k] for k in ('source','version','kind'))):
                mapped[i]=i; return i
            if not before or not before['unique'] or not before['hash'] or not before.get('context') or before['start']==before['end']:
                mapped[i]=None; return None
            candidates=current_index[self.anchor_key(before)]
            result=candidates[0] if len(candidates)==1 and exact(candidates[0]) else None
            mapped[i]=result
            return result
        return resolve,exact

    @staticmethod
    def scope_match(key,scopes):
        return any(scope=='.' or key==scope or key.startswith(scope+'/') for scope in scopes)

    def rescan_remote_many(self,urls,mode=None,*,remote_admission=False,owner_readers=False):
        # Snapshot existing evidence only after a changed source has been acquired
        # and completely parsed under the caller's actual admission authorization.
        start=time.monotonic(); old=None; events=[]; results=[]
        self.remote_cache.clear(); self.remote_observation_cache.clear()
        def capture(key):
            nonlocal old,events
            if old is None:
                old=self.lifecycle_anchors([]); events=self.events()
            # No prior reference bytes are available after a digest change.
            # Ingested prior observations can still establish structural context.
            if self.remote_meta(key)['mode']=='ingest':
                old.update(self.lifecycle_anchors([key],exact_sources=True))
        for url in urls:
            try:
                key=remote.locator(url); registered=self.remote_meta(key)
                selected=mode if mode is not None else registered['mode'] if registered else 'reference' if remote.kind(url)=='dropbox' else remote.default_mode()
                results.append(self.scan_remote(url,selected,remote_admission=remote_admission,owner_readers=owner_readers,before_refresh=capture))
            except (ValueError,PermissionError) as error:
                results.append({'status':'failed','error':str(error),'source_index':len(results),**remote.failure_details(error)})
        # A retained source-reconciliation event whose exact old version
        # reappeared may still need replay after an interruption after pruning.
        unchanged={r['key']:r for r in results if r['status']=='unchanged' and not r.get('reconciliation_pending')}
        if unchanged:
            versions={key:self.q('MATCH (r:JReceipt {sourceKey:$key}) RETURN r.version',key=key)[0][0] for key in unchanged}
            for _,_,raw in self.q('MATCH (n:JRetainedFinding) RETURN n.item,n.version,n.finding'):
                value=decode(raw)
                if value.get('reason')!='source_reconciliation': continue
                for anchor in value.get('anchors',{}).values():
                    key=anchor['source']
                    if key in unchanged and anchor['version']==versions[key]:
                        unchanged[key]['reconciliation_pending']=True
            for key,row in unchanged.items():
                if row.get('reconciliation_pending'): capture(key)
        changed={r['key'] for r in results if r.get('refreshed') and r['status']=='admitted' or r.get('reconciliation_pending')}
        if not changed:
            return {'results':results,'seconds':time.monotonic()-start,'status':'partial' if any(r['status']=='failed' for r in results) else 'complete','llm_calls':0}
        return self.finish_rescan(old,events,sorted(changed),results,set(),time.monotonic()-start)

    def rescan_many(self,scopes,*,remote_admission=False):
        scopekeys=[self.key(self.path(s)) for s in scopes]
        self.remote_cache.clear(); self.remote_observation_cache.clear()
        old=self.lifecycle_anchors(scopekeys)
        events=self.events()
        results=[]; seconds=0
        for scope in scopes:
            if self.path(scope).exists():
                receipt=self.scan(scope)
                results.extend(receipt['results']); seconds+=receipt['seconds']
            scopekey=self.key(self.path(scope))
            for key,value in self.q("MATCH (n:JConfig) WHERE n.id STARTS WITH 'remote:' RETURN n.id,n.value"):
                source=key.removeprefix('remote:')
                if not self.scope_match(source,[scopekey]): continue
                meta=decode(value)
                try: results.append(self.scan_remote(meta['url'],meta['mode'],remote_admission=remote_admission,owner_readers=remote_admission,before_refresh=lambda _: None))
                except (ValueError,PermissionError) as error: results.append({'key':source,'status':'failed','error':str(error),**remote.failure_details(error)})
        present={r['key'] for r in results}
        missing={a['source'] for a in old.values() if a['active'] and
                 self.scope_match(a['source'],scopekeys) and a['source'] not in present and
                 not self.path(a['source']).exists() and not (a['source'].startswith('remote/') and self.remote_meta(a['source']))}
        if missing:
            with self.tx():
                self.q('MATCH (n:JItem) WHERE n.sourceKey IN $keys SET n.active=false',keys=sorted(missing))
                self.q('MATCH (r:JReceipt) WHERE r.sourceKey IN $keys DELETE r',keys=sorted(missing))
        self.link_sources('.')
        return self.finish_rescan(old,events,scopekeys,results,missing,seconds)

    def finish_rescan(self,old,events,scopekeys,results,missing,seconds):
        # Old reference-only observations cannot be reconstructed against a changed
        # mutable locator. Retain their findings before pruning; never reinterpret
        # new source bytes as the old version during finding reconciliation.
        recovering={r['key'] for r in results if r.get('reconciliation_pending')}
        references={r['key'] for r in results if (r['status']=='admitted' and r.get('refreshed') or r.get('reconciliation_pending')) and r.get('source_mode')=='reference'}
        # Detach surviving owners of old reference evidence while their graph
        # edges still exist. Obsolete reference owners themselves are retained
        # and removed by prune_obsolete without reconstructing their old bytes.
        detached=[]; blocked=[]
        if references:
            retained=self.retained_entries()
            obsolete={i for i, in self.q('MATCH (n:JItem) WHERE n.sourceKey IN $keys AND n.active=false RETURN n.id',keys=sorted(references))}
            for event in events:
                refs=[e['id'] for e in self.finding_refs(event['finding'])]
                if event['id'] in obsolete or not any(i in obsolete for i in refs): continue
                try:
                    self.detach_for_reconciliation(event,old,retained,unresolved=True)
                    detached.append(event['finding']['operation_id'])
                except (OSError,ValueError):
                    # A dependent owner may be temporarily inaccessible. Its
                    # detach transaction rolls back; preserve the old endpoints
                    # and return partial so a later explicit rescan can recover.
                    blocked.append(event['finding']['operation_id'])
        if blocked:
            return {'status':'partial','results':results,'seconds':seconds,'llm_calls':0,
                    'relinked_findings':[],'unresolved_findings':sorted(set(blocked+detached)),
                    'pruned_records':0,'pruned_observations':0,
                    'prune_blocked_sources':sorted(references)}
        first=self.prune_obsolete(references,set(),old)
        if first['blocked']:
            # Do not detach through unavailable old bytes; report incomplete
            # reconciliation for further native maintenance.
            return {'status':'partial','results':results,'seconds':seconds,'llm_calls':0,
                    'relinked_findings':[],'unresolved_findings':sorted(set(detached+first['unresolved_findings'])),
                    'pruned_records':first['records'],'pruned_observations':first['observations'],
                    'prune_blocked_sources':first['blocked']}
        reconciliation=self.reconcile_lifecycle(old,events,scopekeys,results)
        prune=self.prune_obsolete(({r['key'] for r in results if r['status']=='admitted'}|recovering)-references,missing,old)
        reconciliation['unresolved_findings']=sorted((set(reconciliation['unresolved_findings']+first['unresolved_findings']+prune['unresolved_findings']))-set(reconciliation['relinked_findings']))
        reconciliation['pruned_records']=first['records']+prune['records']
        reconciliation['pruned_observations']=first['observations']+prune['observations']
        reconciliation['prune_blocked_sources']=sorted(set(first['blocked']+prune['blocked']))
        return {'status':'partial' if any(r['status']=='failed' for r in results) or reconciliation['unresolved_findings'] or reconciliation['prune_blocked_sources'] else 'complete',
                'results':results,'seconds':seconds,'llm_calls':0,**reconciliation}

    def prune_obsolete(self,admitted,missing,anchors):
        """Remove obsolete scoped projections only after current source/receipt checks.
        Originals remain authoritative; durable findings are retained before deletion.
        """
        out={'records':0,'observations':0,'unresolved_findings':[],'blocked':[]}
        for key in sorted(admitted|missing):
            if key in missing:
                if self.path(key).exists(): out['blocked'].append(key); continue
                version=None
            else:
                try: version='sha256:'+sha(self.source_bytes(key))
                except (OSError,ValueError): out['blocked'].append(key); continue
                receipt=self.q('MATCH (r:JReceipt {sourceKey:$key}) RETURN r.version,r.count',key=key)
                count=self.q('MATCH (n:JItem) WHERE n.sourceKey=$key AND n.version=$version AND n.active=true RETURN count(n)',key=key,version=version)[0][0]
                active_count=self.q('MATCH (n:JItem) WHERE n.sourceKey=$key AND n.active=true RETURN count(n)',key=key)[0][0]
                if receipt!=[[version,count]] or count==0 or active_count!=count:
                    out['blocked'].append(key); continue
            with self.tx():
                where=' WHERE n.sourceKey=$key AND n.active=false'
                params={'key':key}
                # Unresolved discoveries keep original evidence anchors, not obsolete
                # parser payloads. A concurrent change cannot interleave on this owner.
                for event in self.attached_findings(where,params):
                    self.retain_finding(event,anchors,unresolved=True)
                    out['unresolved_findings'].append(event['finding']['operation_id'])
                ids=[i for i, in self.q('MATCH (n:JItem)'+where+' RETURN n.id',**params)]
                obs_where=' WHERE n.sourceKey=$key' + ('' if version is None else ' AND n.version<>$version')
                obs_params={'key':key} if version is None else {'key':key,'version':version}
                observations=[i for i, in self.q('MATCH (n:JNative)'+obs_where+' RETURN n.id',**obs_params)]
                if ids:
                    self.retain_use_anchors(ids,anchors)
                    self.q('MATCH (n:JItem)'+where+' DETACH DELETE n',**params)
                if observations:
                    self.q('MATCH (c:JNativeChunk) WHERE c.observationId IN $ids DELETE c',ids=observations)
                    self.q('MATCH (n:JNative)'+obs_where+' DELETE n',**obs_params)
                out['records']+=len(ids); out['observations']+=len(observations)
        return out

    def retain_use_anchors(self,ids,anchors):
        """Retain one compact fingerprint per absent learned-use item, not per use."""
        for start in range(0,len(ids),256):
            rows=self.q('MATCH (u:JUse) WHERE u.item IN $ids RETURN u.item,min(u.id),count(u.anchor)',ids=ids[start:start+256])
            updates=[{'id':representative,'anchor':dump(anchors[i])}
                     for i,representative,existing in rows if i in anchors and not existing]
            if updates:
                self.q('UNWIND $rows AS row MATCH (u:JUse {id:row.id}) SET u.anchor=CAST(row.anchor AS '+VALUE_DDL+')',rows=updates)

    def retained_use_anchors(self):
        return {i:decode(a) for i,a in self.q('MATCH (u:JUse) WHERE u.anchor IS NOT NULL RETURN u.item,u.anchor')}

    def retained_use_items(self,scopekeys,ids=None):
        return [i for i,a in self.retained_use_anchors().items()
                if (ids is None or i in ids) and self.scope_match(a['source'],scopekeys)]

    def reconcile_lifecycle(self,old,events,scopes,results,routine_verified=None):
        """Target-native maintenance, distinct from extractor/emitter/admission.
        Replay restores an existing contribution; it never calls the acceptance path.
        """
        retained=self.retained_entries()
        routine=routine_verified is not None
        if routine:
            # Only retained source-reconciliation events requested by Refresh.
            # An explicit reset, or an ambiguous legacy retention, is not a
            # standing instruction to restore the removed materialization.
            ops={event['finding']['operation_id'] for event in events}
            retained={op:entry for op,entry in retained.items() if op in ops}
        for _,anchors in retained.values():
            for i,a in anchors.items(): old.setdefault(i,a)
        if not routine:
            for i,a in self.retained_use_anchors().items(): old.setdefault(i,a)

        now=self.lifecycle_anchors(scopes)
        mapping,exact=self.lifecycle_resolver(old,now)
        if routine:
            resolve=mapping
            def mapping(i):
                dest=resolve(i)
                return dest if dest in routine_verified else None
        selected=lambda i: bool((old.get(i) or now.get(i)) and self.scope_match((old.get(i) or now[i])['source'],scopes))
        retained_ids={i for _,anchors in retained.values() for i in anchors}

        # Restore deterministic access only where a scoped logical unit was previously
        # evaluated. Newly admitted/missing units remain eligible for the independent
        # deterministic worker; they are not a prerequisite for touch-0 publication.
        evaluated={}
        for i,a in old.items():
            if selected(i) and (i in retained_ids if routine else a['active'] or i in retained_ids) and a['touch']>0:
                dest=mapping(i)
                if dest and now[dest]['touch']<a['touch']: evaluated[dest]=max(evaluated.get(dest,0),a['touch'])
        deterministic=[]
        by_observation=defaultdict(list)
        for dest in evaluated:
            by_observation[now[dest]['observation']].append(dest)
        for observation,ids in by_observation.items():
            cache={}; groups=None
            for start in range(0,len(ids),256):
                rows=self.q('MATCH (n:JItem) WHERE n.id IN $ids RETURN '+SELECT,ids=ids[start:start+256])
                for row in rows:
                    r=self.unpack_row(row,cache); dest=r['id']; touch=evaluated[dest]
                    if r['lifecycle']['touch']==0:
                        if groups is None and r['kind'] in ('markdown_event','office_xml_node'):
                            from deterministic_enrichment import targets
                            obs=self.read_observation(observation); groups=targets(obs,writer_units(obs))
                        result=self._enrich_deterministic(dest,r,verified=True,groups=groups)
                        if result['status']=='complete': deterministic.append(dest)
                        # A historical Touch 1 alone is not proof of a useful
                        # delta on the replacement. Do not recreate a no-op.
                        if touch==1 and r['lifecycle']['touch']==0: continue
                    # Replay preserves the intelligence-stage budget, not a new touch.
                    if r['lifecycle']['touch']<touch:
                        with self.tx():
                            r['lifecycle']['touch']=touch; self.save(r)

        relinked=[]; unresolved=[]
        for event in events:
            f=event['finding']; op=f['operation_id']; source=event['id']
            refs=[e['id'] for e in self.finding_refs(f)]
            if not any(selected(i) for i in [source,*refs]): continue
            dest=mapping(source)
            rebound={i:mapping(i) for i in refs}
            if not dest or any(v is None for v in rebound.values()):
                self.detach_for_reconciliation(event,old,retained,unresolved=True)
                unresolved.append(op); continue
            updated=json.loads(dump(f))
            updated['evidence_id']=rebound.get(updated['evidence_id'],updated['evidence_id'])
            for e in updated.get('evidence_refs',[]): e['id']=rebound[e['id']]
            for relation in updated.get('structured_delta',{}).get('relationships',[]):
                relation['subject']=dest
                relation['target']=rebound.get(relation['target'],relation['target'])
            if dest!=source or any(i!=v for i,v in rebound.items()):
                def previous(i,version=None):
                    a=old.get(i) or now.get(i) or {}
                    result={'id':i,'version':version or a.get('version')}
                    if a:
                        result['anchor']={k:a.get(k) for k in ('source','kind','hash','start','end','context')}
                    return result
                history=previous(source,event['version'])
                history['evidence']=[previous(i) for i in refs]
                updated.setdefault('binding_history',[]).append(history)
            try:
                target=self.validate_finding(dest,now[dest]['version'],updated)
                desired=self.finding_edges(dest,now[dest]['version'],updated)
            except (ValueError,KeyError):
                self.detach_for_reconciliation(event,old,retained,unresolved=True)
                unresolved.append(op); continue
            attached=any(x['operation_id']==op and x.get('status')!='unresolved' for x in target['findings'])
            if dest==source and updated==f and attached and all(e in self.neighbors(dest) for e in desired):
                continue
            with self.tx():
                # If the prior owner still exists, remove its materialized copy first.
                if op not in retained and source!=dest:
                    self.remove_attached_finding(source,op,now.get(source,{}).get('active',False))
                self.remove_finding_edges(target,op)
                target['findings']=[x for x in target['findings'] if x['operation_id']!=op]
                target['findings'].append(updated)
                for edge in desired:
                    target['relations'].append(edge); self.edge(edge)
                prior=old.get(source,{}).get('touch',0)
                # Legacy retained findings without stored touch metadata: stage derives
                # from accepted contributions, not an additional intelligence operation.
                target['lifecycle']['touch']=max(target['lifecycle']['touch'],prior,
                                                min(3,len(target['findings'])+1))
                self.refresh(target)
                self.q('MATCH (n:JRetainedFinding {operationId:$op}) DELETE n',op=op)
            relinked.append(op)

        # Retain learned-use observations; verified moved units keep their usage.
        if not routine:
            with self.tx():
                for i, in self.q('MATCH (u:JUse) RETURN DISTINCT u.item'):
                    if not selected(i): continue
                    dest=mapping(i)
                    if dest:
                        self.q('MATCH (u:JUse) WHERE u.item=$old SET u.item=$new,u.anchor=NULL',old=i,new=dest)
        return {'relinked_findings':sorted(set(relinked)),
                'unresolved_findings':sorted(set(unresolved)),
                'deterministic_restored':sorted(deterministic)}

    def remove_finding_edges(self,r,op):
        edges=[e for e in r['relations'] if e['origin']=='accepted-discovery' and e['evidence'].get('operation_id')==op]
        if edges:
            self.q('MATCH ()-[e:JEdge]->() WHERE e.edgeKey IN $keys DELETE e',keys=[sha(dump(e)) for e in edges])
            r['relations']=[e for e in r['relations'] if e not in edges]

    def remove_attached_finding(self,id,op,active):
        r=self.get(id)
        self.remove_finding_edges(r,op)
        r['findings']=[f for f in r['findings'] if f['operation_id']!=op]
        if r['proximity'].get('status')=='known': self.refresh(r)
        else: self.save(r)
        if not active: self.q('MATCH (n:JItem {id:$id}) SET n.active=false',id=id)

    def detach_for_reconciliation(self,event,anchors,retained,unresolved=False,reason='source_reconciliation'):
        """Atomically retire stale links and retain the original accepted finding."""
        op=event['finding']['operation_id']; source=event['id']
        with self.tx():
            self.retain_finding(event,anchors,unresolved,reason=reason)
            if op not in retained:
                self.remove_attached_finding(source,op,bool(self.q(
                    'MATCH (n:JItem {id:$id}) RETURN n.active',id=source)[0][0]))
    def source_position(self,id):
        rows=self.q('MATCH (n:JItem {id:$id}) WHERE n.touch IS NOT NULL RETURN n.sourceKey,n.version,n.startByte,n.endByte,n.locationUnit,n.spanHash,n.kind,n.unitKey',id=id)
        if not rows: return None
        key,v,a,b,unit,h,kind,unit_key=rows[0]
        if identity(self.authority,key,v,kind,unit_key)!=id: raise ValueError('corrupt_record')
        return {'id':id,'kind':kind,'source':{'authority':self.authority,'key':key,'version':v},'location':{'status':'known' if a is not None else 'unknown','unit':unit,'span':[a,b] if a is not None else None},'evidence':{'span_sha256':h,'source_sha256':v.removeprefix('sha256:')}}
    def resolve(self,id: str):
        r=self.source_position(id) or self.get(id); p=self.path(r['source']['key'])
        try: raw=self.source_bytes(r['source']['key'])
        except (OSError,ValueError) as error: return {'status':'source_inaccessible',**remote.failure_details(error)}
        if 'sha256:'+sha(raw)!=r['source']['version']: return {'status':'source_changed'}
        span=r['location']['span']
        if span is None:
            # Non-byte-addressable native positions (Office member, PDF page,
            # transcoded text) resolve through the exact admitted observation.
            # Never assign the member/page coordinates to the outer file bytes.
            from native_retrieval import native_text_units, evidence
            pos=self.q('MATCH (n:JItem {id:$id}) WHERE n.active=true RETURN n.nativeId,n.unitKey,n.kind',id=id)
            if not pos or pos[0][2] not in ('office_xml_node','pdf_page_text','text','rendered_dom','document_text'):
                return {'status':'unresolved_location'}
            ref,key,kind=pos[0]
            try:
                obs=self.read_observation(ref)
                unit=next((x for x in native_text_units(obs,key) if x['kind']==kind),None)
            except (ValueError,KeyError,TypeError,OSError):
                return {'status':'corrupt_record'}
            if unit is None: return {'status':'unresolved_location'}
            return {'status':'exact','bytes_base64':base64.b64encode(unit['bytes']).decode(),
                    'text':unit['text'],'id':id,'location':unit['location'],
                    'integrity':evidence(unit,r['source']['version'])}
        if not 0<=span[0]<=span[1]<=len(raw): return {'status':'corrupt_record'}
        b=raw[span[0]:span[1]]
        if sha(b)!=r['evidence']['span_sha256']: return {'status':'corrupt_record'}
        return {'status':'exact','bytes_base64':base64.b64encode(b).decode(),'text':b.decode('utf8',errors='replace'),'id':id}
    def retrieve(self,id: str,receipt: str):
        result=self.resolve(id)
        if result['status']=='exact' and receipt:
            self.retrieved.add((id,receipt))
        return result
    def reinforce(self,id: str,cue: str,receipt: str):
        if not cue.strip() or not receipt: raise ValueError('invalid observation')
        key=sha(dump([id,receipt]))
        existing=self.q('MATCH (n:JUse {id:$k}) RETURN n.cue',k=key)
        if existing:
            if existing!=[[cue]]: raise ValueError('duplicate_conflict')
            return {'status':'unchanged'}
        if (id,receipt) not in self.retrieved: raise ValueError('independent retrieval receipt required in this session')
        day=datetime.now(timezone.utc).date().isoformat()
        self.q('CREATE (n:JUse {id:$k,item:$i,cue:$c,day:$d})',k=key,i=id,c=cue,d=day)
        return {'status':'complete','day':day}
    def activation(self,cue: str,scoring_day: str|None=None,limit: int=20,verify=True):
        if not cue.strip() or not 1<=limit<=100: raise ValueError('invalid activation')
        day=date.fromisoformat(scoring_day) if scoring_day else datetime.now(timezone.utc).date()
        q=Counter(words(cue)); scores={}
        for id,c,d,n in self.q('MATCH (u:JUse),(i:JItem) WHERE u.item=i.id AND i.active=true RETURN u.item,u.cue,u.day,count(u)'):
            elapsed=(day-date.fromisoformat(d)).days
            if elapsed<0: raise ValueError('future observation')
            scores.setdefault(id,{}).setdefault(c,[]).append((elapsed,n))
        out=[]
        for id,cues in scores.items():
            candidates=[]
            for c,observations in cues.items():
                cv=Counter(words(c)); dot=sum(q[t]*cv[t] for t in q)
                if dot:
                    sim=dot/math.sqrt(sum(n*n for n in q.values())*sum(n*n for n in cv.values()))
                    mass=sum(n/math.sqrt(1+d) for d,n in observations)
                    candidates.append((math.log(mass)+math.log(sim),c,sum(n for d,n in observations)))
            if candidates:
                score,c,count=max(candidates)
                # Recorded resonance and its location are native metadata.
                # Candidate mode must not reconstruct a reference record
                # through get(), which acquires its remote original.
                position=self.get(id) if verify else self.source_position(id)
                if position: out.append({'id':id,'score':score,'cue':c,'count':count,'location':position['location']})
        return sorted(out,key=lambda r:(-r['score'],r['id']))[:limit]
    def reset_resonance(self,scope: str,confirm: str,ids=None):
        self.require_reset(confirm,'reset_resonance_ladybug')
        scopekey=self.key(self.path(scope))
        with self.tx():
            retained_ids=self.retained_use_items([scopekey],ids)
            if retained_ids: self.q('MATCH (n:JUse) WHERE n.item IN $ids DELETE n',ids=retained_ids)
            for r in self.records(scope):
                if ids is not None and r['id'] not in ids: continue
                self.q('MATCH (n:JUse) WHERE n.item=$i DELETE n',i=r['id'])
        selected={r['id'] for r in self.records(scope) if ids is None or r['id'] in ids}
        self.retrieved={pair for pair in self.retrieved if pair[0] not in selected}
        return {'status':'complete'}
    def neighbors(self,id: str):
        return [unpack_edge(row,dump,sha,self.edge_references) for row in self.q('MATCH (a:JItem)-[e:JEdge]->(b:JItem) WHERE (a.id=$id OR b.id=$id) AND a.active=true AND b.active=true RETURN '+EDGE_SELECT,id=id)]
    def bounded_neighbors(self,id,direction,kinds,limit):
        predicate={'both':'(a.id=$id OR b.id=$id)','incoming':'b.id=$id','outgoing':'a.id=$id'}[direction]
        params={'id':id,'limit':limit+1}
        if kinds: predicate+=' AND e.predicate IN $kinds'; params['kinds']=kinds
        rows=self.q('MATCH (a:JItem)-[e:JEdge]->(b:JItem) WHERE '+predicate+' AND a.active=true AND b.active=true RETURN '+EDGE_SELECT+' ORDER BY e.edgeKey LIMIT $limit',**params)
        return [unpack_edge(row,dump,sha,self.edge_references) for row in rows[:limit]],len(rows)>limit
    def expected_observed_neighbors(self,id):
        target=self.get(id); key=target['source']['key']; cache={}
        rows=self.q('MATCH (n:JItem) WHERE n.active=true AND (n.sourceKey=$key OR n.hasLink=true) RETURN '+SELECT,key=key)
        return [e for row in rows for e in self.unpack_row(row,cache)['relations'] if e['origin']=='native-parser' and id in (e['subject'],e['target'])]
    def search_context(self,query,options=None):
        """Public deterministic context assembly: no MCP, model or extra store."""
        from retrieval import search
        self.remote_cache.clear(); self.remote_observation_cache.clear(); self.remote_fetch_budget=None; self.remote_fetches=0
        options=dict(options or {})
        if not 1<=options.get('limit',50)<=200 or not 0<=options.get('hops',0)<=3: raise ValueError('invalid context bounds')
        try: return search(self,query,'hybrid',options)
        finally:
            self.remote_cache.clear(); self.remote_observation_cache.clear(); self.remote_fetch_budget=None
    def lexical_ids(self, query, limit=None, source_prefix='', kind=None, candidate_ids=None, diagnostics=None):
        """Literal whole-word discovery over admitted text; no original fetch."""
        import shutil, subprocess
        from native_retrieval import native_text_units
        rg=shutil.which('rg')
        if not rg: raise ValueError('ripgrep_unavailable')
        if not query.strip() or '\n' in query: raise ValueError('invalid_lexical_query')
        if candidate_ids is not None and not candidate_ids: return []
        filters=' AND n.sourceKey STARTS WITH $prefix'
        params={'prefix':source_prefix}
        if kind: filters+=' AND n.kind=$kind'; params['kind']=kind
        if candidate_ids is not None:
            filters+=' AND n.id IN $ids'; params['ids']=list(candidate_ids)
        refs=self.q('MATCH (n:JItem) WHERE n.active=true'+filters+' RETURN DISTINCT n.nativeId ORDER BY n.nativeId',**params)
        hits=set(); gaps=[]
        def occurrences(text):
            raw=text.encode('utf8')
            p=subprocess.run([rg,'--no-config','--json','-i','-F','-w','--',query],input=raw,capture_output=True,timeout=30)
            if p.returncode not in (0,1): raise ValueError('ripgrep_failed')
            for line in p.stdout.splitlines():
                event=json.loads(line)
                if event['type']!='match': continue
                data=event['data']
                for m in data['submatches']:
                    a=data['absolute_offset']+m['start']; b=data['absolute_offset']+m['end']
                    yield a,b
        for ref, in refs:
            rows=self.q('MATCH (s:JNative {id:$ref}) RETURN s.sourceText,s.payload,s.sourceKey,s.version',ref=ref)
            if not rows: gaps.append('missing admitted observation'); continue
            content,meta,key,version=rows[0]
            if content is not None:
                raw=content.encode('utf8')
                # Character coordinates preserve the admitted lenient UTF-8 representation.
                for a,b in occurrences(content):
                    ca=len(raw[:a].decode('utf8')); cb=ca+len(raw[a:b].decode('utf8'))
                    mapped=self.q('MATCH (n:JItem) WHERE n.active=true AND n.nativeId=$ref AND n.startChar <= $a AND n.endChar >= $b'+filters+
                        ' RETURN n.id ORDER BY n.endChar-n.startChar,n.id LIMIT 1',ref=ref,a=ca,b=cb,**params)
                    hits.update(i for i, in mapped)
            else:
                if decode(meta).get('storage')!='native-typed-v1':
                    gaps.append('external reference has no admitted text'); continue
                obs=self.read_observation(ref)
                if obs['completion']!='complete':
                    gaps.append('incomplete admitted observation'); continue
                found=False
                for unit in native_text_units(obs):
                    found=True
                    if kind and unit['kind']!=kind: continue
                    i=identity(self.authority,key,version,unit['kind'],unit['unit_key'])
                    if candidate_ids is not None and i not in candidate_ids: continue
                    if next(occurrences(unit['text']),None) is not None:
                        active=self.q('MATCH (n:JItem {id:$id}) WHERE n.active=true AND n.nativeId=$ref RETURN n.id',id=i,ref=ref)
                        if active: hits.add(i)
                if not found: gaps.append('no searchable admitted native text')
        ordered=sorted(hits)
        if diagnostics is not None:
            diagnostics.update(candidate_bound_reached=limit is not None and len(ordered)>limit,
                limitations=sorted(set(gaps)),matched_count=len(ordered))
        return ordered if limit is None else ordered[:limit]

    def search(self,query: str,method: str='lexical',limit: int=50,source_prefix='',kind=None,vector_metric='cosine',diagnostics=None,verify=True):
        """verify=False returns recorded candidate identities without reading
        originals: currency is 'unverified' and stale positions are not
        excluded. Default behavior (verify=True) is unchanged."""
        if not 1<=limit<=200: raise ValueError('invalid limit')
        filters=' AND n.sourceKey STARTS WITH $prefix'+(' AND n.kind=$kind' if kind else '')
        params={'prefix':source_prefix,**({'kind':kind} if kind else {})}
        if method in ('vector','ngram_vector','semantic_vector'):
            metrics={'cosine':'array_cosine_similarity','distance':'array_distance','dot_product':'array_dot_product','inner_product':'array_inner_product'}
            if vector_metric not in metrics: raise ValueError('unsupported_vector_metric')
            if method=='vector': col,dim,space,v='vec',512,SPACE,vector(query)
            else:
                from proximity_candidates import query_profile
                col,dim,space,v=query_profile(method,query)
            if v is None:
                if diagnostics is not None and space is None: diagnostics['unavailable']=True
                return []
            scope=''
            if method=='semantic_vector': scope+=' AND n.semanticSpace=$space'; params['space']=space
            # Rank valid bindings within their own input version. During
            # migration, use reciprocal ranks rather than compare unlike scores.
            budget=max(200,limit*8)
            order='ASC' if vector_metric=='distance' else 'DESC'
            cohorts=[(None,'',{})]
            if method!='vector':
                from proximity_candidates import BOUND,PROFILE_MARKER,PROFILE_INPUT,PREVIOUS_PROFILE_INPUT
                cohorts=[(PROFILE_INPUT,' AND '+BOUND,{'profile_marker':PROFILE_MARKER}),
                         (PREVIOUS_PROFILE_INPUT,' AND n.candidateInput=n.logicalHash',{})]
            ranked=[]; invalid=0; bounded=False
            for version,binding,extra in cohorts:
                rows=self.q(f'MATCH (n:JItem) WHERE n.active=true AND n.{col} IS NOT NULL'+scope+binding+filters+f' RETURN n.id,{metrics[vector_metric]}(n.{col},CAST($v AS FLOAT[{dim}])) AS raw ORDER BY raw {order},n.id LIMIT $budget',v=v,budget=budget+1,**params,**extra)
                bounded |= len(rows)>budget
                items=[]
                for i,raw in rows[:budget]:
                    if raw is None or not math.isfinite(raw): invalid+=1; continue
                    score=max(0.,min(1.,1.-raw/2 if vector_metric=='distance' else raw))
                    if score<=0: continue
                    hit={'id':i,'score':score,'raw_score':raw,'method':method}
                    if version: hit['profile_input']=version
                    items.append(hit)
                if items: ranked.append(items)
            mixed=len(ranked)>1
            if mixed:
                for items in ranked:
                    start=0
                    while start<len(items):
                        end=start+1
                        while end<len(items) and items[end]['score']==items[start]['score']: end+=1
                        share=sum(1/(r+1) for r in range(start,end))/(end-start)
                        for hit in items[start:end]: hit['rank_score']=share
                        start=end
                ordered=sorted((hit for items in ranked for hit in items),key=lambda h:(-h['rank_score'],h['profile_input']!=PROFILE_INPUT,h['id']))
            else: ordered=ranked[0] if ranked else []
            hits=[]; stale=0
            for hit in ordered[:budget]:
                currency=self.resolve(hit['id'])['status'] if verify else 'unverified'
                if verify and currency!='exact': stale+=1; continue
                hits.append({**hit,'currency':currency})
                if len(hits)>=limit: break
            if diagnostics is not None:
                diagnostics.update(stale_excluded=stale,invalid_excluded=invalid,candidate_bound_reached=bounded or len(ordered)>budget,metric=vector_metric)
                if mixed: diagnostics['migration_rank_fusion']=True
            return hits
        if method not in ('lexical','exact','location'): raise ValueError('unsupported_method')
        if method=='exact':
            # Native scope, exact predicate, ordering and requested page size.
            # Resolve only selected positions when original verification is requested.
            # No full-record reconstruction is needed to select exact identities.
            rows=self.q(self.EXACT_MATCH+filters+" RETURN n.id"+self.EXACT_ORDER+" LIMIT $l",q=query,l=limit,**params)
            return [{'id':i,'method':method,'currency':self.resolve(i)['status'] if verify else 'unverified'} for i, in rows]
        if method=='lexical':
            ids=self.lexical_ids(query,limit,source_prefix,kind,diagnostics=diagnostics)
            return [{'id':i,'method':method,'currency':self.resolve(i)['status'] if verify else 'unverified'} for i in ids]
        rows=self.q('MATCH (n:JItem) WHERE n.active=true AND n.sourceKey=$q'+filters+" RETURN n.id ORDER BY CASE WHEN n.kind='source' THEN 0 ELSE 1 END,n.id LIMIT $l",q=query,l=limit,**params)
        return [{'id':i,'method':method,'currency':self.resolve(i)['status'] if verify else 'unverified'} for i, in rows]
    EXACT_MATCH="MATCH (n:JItem),(s:JNative) WHERE s.id=n.nativeId AND n.active=true AND (n.id=$q OR n.sourceKey=$q OR n.name=$q OR (n.nameFromSpan=true AND substring(s.sourceText,n.startChar+1,n.endChar-n.startChar)=$q))"
    EXACT_ORDER=" ORDER BY n.sourceKey,CASE WHEN n.kind='source' THEN 0 ELSE 1 END,n.id"
    def exact_matches(self,query):
        rows=self.q(self.EXACT_MATCH+" RETURN "+SELECT+self.EXACT_ORDER,q=query)
        cache={}; return [self.unpack_row(row,cache) for row in rows]
    def admission_coverage(self):
        expected={self.key(p):p for p in self.files('.')}
        from rebuild_recovery import intent
        expected.update({s['key']:None for s in self.list_sources() if s['kind'] in ('https','dropbox')})
        plan = intent(self) or {}
        if not plan.get('complete'):
            expected.update({key:None for key in plan.get('keys',[]) if key not in expected})
        admitted={k:(v,n) for k,v,n in self.q('MATCH (r:JReceipt) RETURN r.sourceKey,r.version,r.count')}
        active_counts=dict(self.q('MATCH (n:JItem) WHERE n.active=true RETURN n.sourceKey,count(n)'))
        common=expected.keys() & admitted.keys()
        # This is admission coverage, not an original-source audit. Counts
        # describe admitted records; maintenance and resolve check currency.
        return {'expected_sources':len(expected),'admitted_sources':len(common),
                'missing_sources':len(expected.keys()-admitted.keys()),
                'absent_sources':len(admitted.keys()-expected.keys()),
                'original_freshness':'not_checked',
                'count_mismatch_sources':sum(active_counts.get(k,0)!=admitted[k][1] for k in common)}
    def count_matches(self,query,method):
        if method=='exact':
            return self.q(self.EXACT_MATCH+" RETURN count(DISTINCT n.id)",q=query)[0][0]
        if method=='vector':
            v=vector(query)
            if v is None: return 0
            return self.q('MATCH (n:JItem) WHERE n.active=true AND n.vec IS NOT NULL AND array_cosine_similarity(n.vec,CAST($v AS FLOAT[512]))>0 RETURN count(DISTINCT n.id)',v=v)[0][0]
        if method not in ('lexical','location'): raise ValueError('unsupported_method')
        if method=='lexical': return len(self.lexical_ids(query))
        return self.q('MATCH (n:JItem) WHERE n.active=true AND n.sourceKey=$q RETURN count(DISTINCT n.id)',q=query)[0][0]
    def refresh(self,r):
        r['proximity']=deterministic_proximity(r); v=r['proximity']['vector']
        if r['lifecycle']['touch']==0: r['lifecycle']['touch']=1
        self.save(r)
        self.q('MATCH (n:JItem {id:$id}) SET n.vec=CAST($v AS FLOAT[512])',id=r['id'],v=v)
        from proximity_candidates import publish_profiles
        publish_profiles(self,r)
    def enrich_deterministic(self,id: str):
        return self._enrich_deterministic(id,self.get(id))
    def deterministic_group_edge(self,r,obs=None,groups=None):
        from deterministic_enrichment import group_edge, targets
        if r['kind'] not in ('markdown_event','office_xml_node'): return None
        if groups is None:
            if obs is None: obs=self.read_observation(r['native']['observation_id'])
            groups=targets(obs,writer_units(obs))
        return group_edge(self.authority,r['source'],r['unit_key'],r['kind'],groups.get(r['unit_key']))
    def _enrich_deterministic(self,id,r,verified=False,groups=None):
        from deterministic_enrichment import RULE, record_vector_candidate
        if not verified:
            resolved=self.resolve(id)
            if resolved['status']!='exact': return {'status':'unresolved_location'}
        if r['lifecycle']['touch']>=3: return {'status':'unchanged','reason':'frozen'}
        candidate=self.deterministic_group_edge(r,groups=groups)
        edge=candidate if candidate and candidate not in r['relations'] else None
        # Share the worker's admission-unit eligibility rule. The record's
        # lexical value is populated only for original text-output spans.
        lex=r['values']['lexical']
        p=deterministic_proximity(r) if record_vector_candidate(r) else None
        if p and not verified and resolved.get('text')!=lex:
            raise ValueError('corrupt_record')
        if p and (p['status']!='known' or (p==r['proximity'] and self.vector_ok(r))): p=None
        if not edge and p is None:
            if r['lifecycle']['touch']>0:
                from proximity_candidates import publish_profiles
                with self.tx(): publish_profiles(self,r)
            # No access delta, no touch. Even an explicit request may be an
            # assessed no-op; never manufacture a vector from a filename.
            if r['lifecycle']['touch']==0:
                with self.tx():
                    self.q('MATCH (n:JItem {id:$id}) WHERE n.deterministicAssessment IS NULL OR n.deterministicAssessment<>$rule SET n.deterministicAssessment=$rule',id=id,rule=RULE)
                    from proximity_candidates import publish_profiles
                    publish_profiles(self,r)
            return {'status':'unchanged','reason':'no_useful_delta'}
        with self.tx():
            if edge:
                r['relations'].append(edge); self.edge(edge)
            if p is not None: r['proximity']=p
            if r['lifecycle']['touch']==0: r['lifecycle']['touch']=1
            self.save(r)
            if p is not None:
                self.q('MATCH (n:JItem {id:$id}) SET n.vec=CAST($v AS FLOAT[512])',id=id,v=p['vector'])
            self.q('MATCH (n:JItem {id:$id}) SET n.deterministicAssessment=$rule',id=id,rule=RULE)
            from proximity_candidates import publish_profiles
            publish_profiles(self,r)
        return {'status':'complete','id':id,'touch':r['lifecycle']['touch'],'llm_calls':0}
    def attached_findings(self,where='',params=None):
        for id,version,record in self.q('MATCH (n:JItem)'+where+' RETURN n.id,n.version,n.record',**(params or {})):
            for stored in nullable(record).get('findings',[]):
                f=unpack_finding(stored)
                yield {'id':id,'version':version,'finding':{k:v for k,v in f.items() if k!='status'}}
    def retained_entries(self):
        """Use the existing native retention record, not a second durable store.
        The wrapper adds only identity/evidence anchors needed after projection deletion.
        Older plain finding values remain readable.
        """
        entries={}
        for i,v,raw in self.q('MATCH (n:JRetainedFinding) RETURN n.item,n.version,n.finding'):
            value=decode(raw)
            finding=unpack_finding(value.get('finding',value))
            entries[finding['operation_id']]=({'id':i,'version':v,'finding':finding},value.get('anchors',{}))
        return entries
    def refresh_retained(self,scopes):
        """Explicit reset/legacy retention is not an authorization to auto-replay."""
        replay=[]; deferred=[]
        for id,version,raw in self.q('MATCH (n:JRetainedFinding) RETURN n.item,n.version,n.finding'):
            value=decode(raw); anchors=value.get('anchors',{})
            if '.' not in scopes and not any(self.scope_match(a['source'],scopes) for a in anchors.values()): continue
            finding=unpack_finding(value.get('finding',value))
            reason=value.get('reason','legacy_unknown')
            if reason=='source_reconciliation': replay.append({'id':id,'version':version,'finding':finding})
            else: deferred.append({'operation_id':finding['operation_id'],'reason':reason})
        return replay,deferred
    def defer_reset_retained(self,scopes,ids=None,owner_only=False):
        """Keep retained evidence durable without routine Refresh reversing a reset."""
        for op,id,raw in self.q('MATCH (n:JRetainedFinding) RETURN n.operationId,n.item,n.finding'):
            value=decode(raw); anchors=value.get('anchors',{})
            if ids is not None and id not in ids: continue
            selected=([anchors[id]] if id in anchors else []) if owner_only else anchors.values()
            if '.' not in scopes and not any(self.scope_match(a['source'],scopes) for a in selected): continue
            if 'finding' not in value: value={'finding':value,'anchors':{}}
            if value.get('reason')!='explicit_reset':
                value['reason']='explicit_reset'
                self.q('MATCH (n:JRetainedFinding {operationId:$op}) SET n.finding=$f',op=op,f=encode(value))
    def unresolved_retained(self):
        out=[]
        for i,v,raw in self.q('MATCH (n:JRetainedFinding) RETURN n.item,n.version,n.finding'):
            value=decode(raw)
            if value.get('unresolved'):
                out.append({'id':i,'version':v,'operation_id':value['finding']['operation_id'],'anchors':value.get('anchors',{})})
        return out
    def events(self):
        entries=list(self.attached_findings())+[event for event,_ in self.retained_entries().values()]
        if len({e['finding']['operation_id'] for e in entries})!=len(entries):
            raise ValueError('duplicate native finding')
        return entries
    def retain_finding(self,event,anchors=None,unresolved=False,reason='source_reconciliation'):
        f=event['finding']; op=f['operation_id']
        existing=self.q('MATCH (n:JRetainedFinding {operationId:$op}) RETURN n.item,n.version,n.finding',op=op)
        if existing:
            i,v,raw=existing[0]; value=decode(raw)
            if [i,v,unpack_finding(value.get('finding',value))]!=[event['id'],event['version'],f]: raise ValueError('duplicate_conflict')
            if ((unresolved and not value.get('unresolved')) or
                (reason=='explicit_reset' and value.get('reason')!='explicit_reset')):
                if 'finding' not in value: value={'finding':pack_finding(f),'anchors':{}}
                if unresolved: value['unresolved']=True
                if reason=='explicit_reset': value['reason']=reason
                self.q('MATCH (n:JRetainedFinding {operationId:$op}) SET n.finding=$f',op=op,f=encode(value))
            return
        anchors=anchors if anchors is not None else self.lifecycle_anchors()
        ids=[event['id'],*(ref['id'] for ref in self.finding_refs(f))]
        value={'finding':pack_finding(f),'anchors':{i:anchors[i] for i in ids if i in anchors},'unresolved':unresolved,'reason':reason}
        self.q('CREATE (:JRetainedFinding {operationId:$op,item:$id,version:$version,finding:$f})',
               op=op,id=event['id'],version=event['version'],f=encode(value))
    @staticmethod
    def finding_refs(f):
        return f.get('evidence_refs') or [{'id':f['evidence_id'],'qualification':f['qualification'],'quote':f['evidence_quote']}]
    def current(self,id):
        rows=self.q('MATCH (n:JItem {id:$i}) RETURN n.active',i=id)
        return bool(rows and rows[0][0]) and self.resolve(id)['status']=='exact'
    def validate_finding(self,id,expected_version,f):
        if not f['explanation'].strip() or f['explanation'].rstrip().endswith('?') or f['category'] not in ('discovery','critical_insight','investigation') or not f['operation_id']: raise ValueError('unqualified_relation')
        r=self.get(id)
        if r['source']['version']!=expected_version or not self.current(id): raise ValueError('version_conflict')
        refs=self.finding_refs(f)
        if not refs: raise ValueError('unqualified_relation')
        for e in refs:
            if not e['quote'].strip() or not e['qualification'].strip(): raise ValueError('unqualified_relation')
            if not self.current(e['id']): raise ValueError('version_conflict')
            if e['quote'] not in self.resolve(e['id'])['text']: raise ValueError('unqualified_relation')
        structured=f.get('structured_delta',{})
        for relation in structured.get('relationships',[]):
            if relation['subject']!=id or not self.current(relation['target']): raise ValueError('unqualified_relation')
            if relation['target'] not in {e['id'] for e in refs}: raise ValueError('unqualified_relation')
        return r
    def finding_edges(self,id,version,f,reference_version=None):
        if reference_version is None:
            def reference_version(id):
                rows=self.q('MATCH (n:JItem {id:$id}) RETURN n.version',id=id)
                if not rows: raise ValueError('unknown_id')
                return rows[0][0]
        refs=self.finding_refs(f); result=[]
        for e in refs:
            result.append({'subject':id,'target':e['id'],'predicate':'derived_from','origin':'accepted-discovery','qualification':e['qualification'],'evidence':{'source_version':version,'reference_version':reference_version(e['id']),'operation_id':f['operation_id']}})
        for relation in f.get('structured_delta',{}).get('relationships',[]):
            target=relation['target']
            result.append({'subject':id,'target':target,'predicate':relation['predicate'],'origin':'accepted-discovery','qualification':relation['qualification'],'evidence':{'source_version':version,'reference_version':reference_version(target),'operation_id':f['operation_id'],'references':refs}})
        return result
    def enrich(self,id: str,expected_version: str,category: str,explanation: str,evidence_id: str,operation_id: str,qualification: str='',evidence_quote: str=''):
        f={'evidence_quote':evidence_quote,'category':category,'explanation':explanation,'evidence_id':evidence_id,'operation_id':operation_id,'qualification':qualification,'actor':os.environ.get('JITK_ACTOR','local-process')}
        return self.accept_finding(id,expected_version,f)
    def enrich_delta(self,id,expected_version,delta,evidence,operation_id):
        e=evidence[0]
        f={'evidence_quote':e['quote'],'category':delta['category'],'explanation':delta['explanation'],'evidence_id':e['id'],'operation_id':operation_id,'qualification':e['qualification'],'actor':os.environ.get('JITK_ACTOR','local-process')}
        if len(evidence)>1: f['evidence_refs']=evidence
        if any(k in delta for k in ('facts','relationships','investigation')):
            f['structured_delta']={k:delta[k] for k in ('facts','relationships','investigation') if k in delta}
        return self.accept_finding(id,expected_version,f)
    def accept_finding(self,id,expected_version,f):
        events=self.events()
        r=self.validate_finding(id,expected_version,f)
        op=f['operation_id']
        for x in r['findings']:
            if x['operation_id']==op:
                if {k:v for k,v in x.items() if k not in ('status','binding_history')}!={k:v for k,v in f.items() if k!='binding_history'}: raise ValueError('duplicate_conflict')
                return {'status':'unchanged','finding':x}
            if x['explanation']==f['explanation'] and x['evidence_id']==f['evidence_id']:
                comparable=lambda v:{k:item for k,item in v.items() if k not in ('operation_id','status','actor','binding_history')}
                if comparable(x)!=comparable(f): raise ValueError('duplicate_conflict')
                return {'status':'unchanged','finding':x}
        if r['lifecycle']['touch']>=3: raise ValueError('frozen')
        event={'id':id,'version':expected_version,'finding':f}
        existing=[e for e in events if e['finding']['operation_id']==op]
        if existing and existing!=[event]: raise ValueError('duplicate_conflict')
        durable=[e['finding'] for e in events if e['id']==id and e['version']==expected_version]
        if not existing and any(x['operation_id'] not in {y['operation_id'] for y in r['findings']} for x in durable):
            raise ValueError('version_conflict')
        with self.tx():
            r['findings'].append(f)
            for edge in self.finding_edges(id,expected_version,f):
                if edge not in r['relations']: r['relations'].append(edge); self.edge(edge)
            r['lifecycle']['touch']=max(2,r['lifecycle']['touch']+1); self.refresh(r)
            self.q('MATCH (n:JRetainedFinding {operationId:$op}) DELETE n',op=op)
        return {'status':'complete','touch':r['lifecycle']['touch'],'id':id,'finding':f}
    @staticmethod
    def vector_matches(r,actual):
        expected=r['proximity'].get('vector')
        return (actual is None if expected is None else actual is not None and len(actual)==len(expected) and all(abs(a-b)<1e-6 for a,b in zip(actual,expected)))
    def vector_ok(self,r):
        actual=self.q('MATCH (n:JItem {id:$id}) RETURN n.vec',id=r['id'])[0][0]
        return self.vector_matches(r,actual)
    def audit_batches(self):
        """Active KPs grouped into whole sources, in source order.

        One query over every record (with a global sort) exhausts the native
        buffer pool on large databases, so the audit reads one group at a time.
        A source is never split: its records share one stored observation.
        """
        counts=self.q('MATCH (n:JItem) WHERE n.active=true RETURN n.sourceKey,count(n)')
        batch=[]; size=0
        for key,count in sorted(counts,key=lambda row:(row[0] is None,row[0] or '')):
            if batch and size+count>AUDIT_BATCH_ROWS:
                yield batch
                batch=[]; size=0
            batch.append(key); size+=count
        if batch: yield batch
    def audit_snapshot(self,keys):
        """Native state of the active KPs belonging to the given source keys."""
        named=[key for key in keys if key is not None]
        def within(var):
            parts=[var+'.sourceKey IN $keys'] if named else []
            if len(named)<len(keys): parts.append(var+'.sourceKey IS NULL')
            return '('+' OR '.join(parts)+')'
        params={'keys':named} if named else {}
        rows=self.q('MATCH (n:JItem) WHERE n.active=true AND '+within('n')+' RETURN '+SELECT+',n.vec,n.candidateInput,n.ngramVec,n.semanticVec,n.semanticSpace,n.deterministicAssessment',**params)
        rows.sort(key=lambda row:(row[1] is None,row[1] or ''))
        records={}; vectors={}; profiles={}; problems=[]; source_keys={}
        cache={}; failed={}; native_ref=NAMES.index('nativeId')
        for row in rows:
            id,key=row[:2]; vec=row[-6]; profiles[id]=tuple(row[-5:])
            source_keys[id]=key; ref=row[native_ref]
            if ref in failed:
                problems.append({'id':id,'source_key':key,'issue':failed[ref]})
                continue
            try:
                r=self.unpack_row(row[:-6],cache)
                if not isinstance(r,dict) or r.get('id')!=id or not {'source','location','relations','proximity','evidence','native','findings'}<=r.keys():
                    raise ValueError('invalid record shape')
                records[id]=r; vectors[id]=vec
                stored=dict(zip(NAMES,row[:-6])); extra=nullable(stored['record'])
                if (stored['kind']!='source' and stored['lexical'] or stored['searchable'] or
                    'vector' in extra.get('proximity',{}) or extra.get('relations') or
                    any(f.get('evidence_refs') and 'evidence_id' in f for f in extra.get('findings',[]))):
                    problems.append({'id':id,'source_key':key,'issue':'duplicate_legacy_representation','repair':'authorized reset_knowledge to rebuild in place'})
            except (ValueError,TypeError,KeyError) as error:
                issue=str(error) if str(error) in ('source_changed','source_inaccessible') else 'native_payload_mismatch'
                # Missing provider access says nothing about the stored record.
                if str(error)=='dropbox_read_access_unconfigured': issue='source_inaccessible'
                problems.append({'id':id,'source_key':key,'issue':issue})
                # The shared observation itself could not load (for example an
                # unreachable original): do not retry it once per record.
                if ref not in cache: failed[ref]=issue
        links=defaultdict(set)
        declared={i:{dump(e) for e in r['relations']} for i,r in records.items()}
        edges='MATCH (a:JItem)-[e:JEdge]->(b:JItem) WHERE a.active=true AND b.active=true AND '
        for row in self.q(edges+within('a')+' RETURN '+EDGE_SELECT,**params):
            a,b=row[:2]
            try:
                parsed=unpack_edge(row,dump,sha,self.edge_references)
                if row[-1]:
                    physical=decode(row[-1])
                    if 'subject' in physical or 'references' in physical.get('evidence',{}):
                        problems.append({'id':a,'target':b,'source_key':source_keys.get(a),'issue':'duplicate_legacy_representation','repair':'authorized reset_knowledge to rebuild in place'})
                if not isinstance(parsed,dict) or parsed.get('subject')!=a or parsed.get('target')!=b:
                    raise ValueError('invalid edge endpoints')
                canonical=dump(parsed)
                if canonical in links[a]:
                    problems.append({'id':a,'target':b,'source_key':source_keys.get(a),'issue':'duplicate_edge'})
                if a in records and canonical not in declared[a]:
                    problems.append({'id':a,'target':b,'source_key':source_keys.get(a),'issue':'unexpected_edge'})
                links[a].add(canonical);links[b].add(canonical)
            except (ValueError,TypeError):
                problems.append({'id':a,'target':b,'source_key':source_keys.get(a),'issue':'corrupt_edge_payload'})
        # Edges arriving from other groups. Their faults are reported by the
        # group that owns the subject; here they only complete the target links.
        outside='(a.sourceKey IS NULL OR NOT '+within('a')+')' if named else 'a.sourceKey IS NOT NULL'
        for row in self.q(edges+within('b')+' AND '+outside+' RETURN '+EDGE_SELECT,**params):
            try: links[row[1]].add(dump(unpack_edge(row,dump,sha,self.edge_references)))
            except (ValueError,TypeError): pass
        # Relationship targets outside this group are still checked.
        foreign={}
        wanted=sorted({e['target'] for r in records.values() for e in r['relations']}-source_keys.keys())
        if wanted:
            for row in self.q('MATCH (n:JItem) WHERE n.active=true AND n.id IN $ids RETURN '+SELECT,ids=wanted):
                try: foreign[row[0]]=self.unpack_row(row,cache)
                except (ValueError,TypeError,KeyError): pass
        return {'records':records,'vectors':vectors,'profiles':profiles,'links':links,'foreign':foreign,'raw':{},'problems':problems,'source_keys':source_keys}
    def snapshot_state(self,r,snapshot):
        key=r['source']['key']; rawcache=snapshot['raw']
        if key not in rawcache:
            try:
                raw=self.source_bytes(key);rawcache[key]=(raw,'sha256:'+sha(raw))
            except (OSError,ValueError):rawcache[key]=(None,None)
        raw,version=rawcache[key]
        if raw is None:return 'source_inaccessible'
        if version!=r['source']['version']:return 'source_changed'
        span=r['location']['span']
        if span is None:return 'unresolved_location'
        start,end=span
        if not 0<=start<=end<=len(raw) or sha(raw[start:end])!=r['evidence']['span_sha256']:return 'corrupt_record'
        return 'exact'
    def maintain(self,scope: str='.',apply: bool=False):
        # Routine reconciliation is not a reset or an administrative operation.
        issues=[]; key=self.key(self.path(scope))
        selected=lambda source: key=='.' or source==key or isinstance(source,str) and source.startswith(key+'/')
        try: self.events()
        except ValueError as e: issues.append({'issue':'native_finding_integrity','detail':str(e)})
        unresolved=self.unresolved_retained()
        for finding in unresolved:
            if any(selected(a['source']) for a in finding['anchors'].values()):
                issues.append({'id':finding['id'],'issue':'unresolved_discovery_evidence','operation_id':finding['operation_id']})
        with failure_phase('retained_refresh'):
            retained,deferred=self.refresh_retained([key])
        for event in retained:
            op=event['finding']['operation_id']
            if not any(x.get('operation_id')==op and x['issue']=='unresolved_discovery_evidence' for x in issues):
                issues.append({'id':event['id'],'issue':'unresolved_discovery_evidence','operation_id':op})

        edge_repairs=[]; vector_repairs=[]; profile_repairs=[]
        deferred_edges=defaultdict(list)  # target source -> edges still to verify
        # A matching byte span alone does not establish that the recorded KP,
        # access descriptor, or declaration is correct. Diagnose independently
        # before deciding which missing/invalid physical projections to repair.
        physical_faults={'missing_edge','missing_observed_edge','missing_discovery_edge','missing_or_invalid_vector','candidate_profile_stale','candidate_profile_unbound','candidate_ngram_invalid','candidate_semantic_invalid','candidate_semantic_space_mismatch'}
        def profile_valid(r):
            p=r['proximity']
            return p.get('status')!='known' or (p.get('vector') is not None and p.get('dimensions')==512 and
                   p.get('encoder')=='sha256 signed counts; Unicode casefold word runs; L2; float32 storage')
        unresolved_ids={f['id'] for f in unresolved}
        def open_view(keys):
            with failure_phase('audit_snapshot'):
                snapshot=self.audit_snapshot(keys)
            snapshot['unresolved_ids']=unresolved_ids
            return {'snapshot':snapshot,'cache':{},'verified':{},'problem_ids':{p.get('id') for p in snapshot['problems']}}
        def verify_access(view,id,native_group=False):
            snapshot=view['snapshot']; verified=view['verified']
            if id not in verified:
                r=snapshot['records'].get(id)
                if r is None or id in view['problem_ids']:
                    return False
                found=set(self.verify_record(id,view['cache'],snapshot))
                if not profile_valid(r): found.add('vector_profile_mismatch')
                verified[id]=(self.snapshot_state(r,snapshot),found)
            return (verified[id][0]=='exact' or (native_group and verified[id][0]=='unresolved_location' and snapshot['records'][id]['kind']=='office_xml_node')) and not (verified[id][1]-physical_faults)
        integrity_ok=not any(x['issue']=='native_finding_integrity' for x in issues)
        replaying=apply and retained and integrity_ok
        problem_issues=[]; access_issues=[]; record_issues=[]; verified_ids=set()
        record_count=0; any_problem=False
        # One bounded group at a time; nothing record-sized outlives its group
        # except the issues found and the repairs it needs.
        for keys in list(self.audit_batches()):
            view=open_view(keys); snapshot=view['snapshot']
            records=[r for r in snapshot['records'].values() if selected(r['source']['key'])]
            problem_issues.extend(p for p in snapshot['problems'] if selected(p.get('source_key')))
            record_count+=sum(selected(source) for source in snapshot['source_keys'].values())
            any_problem=any_problem or bool(snapshot['problems'])
            found_here=[]
            # Originals, vectors, profiles, edges and declarations per record.
            with failure_phase('record_verification'):
                for r in records:
                    id=r['id']; state=self.snapshot_state(r,snapshot)
                    if state not in ('exact','unresolved_location'): found_here.append({'id':id,'issue':state})
                    if not self.vector_matches(r,snapshot['vectors'][id]):
                        found_here.append({'id':id,'issue':'missing_or_invalid_vector'})
                        # Do not synthesize unrecorded access on a touch-0 KP, or erase
                        # unexpected access simply because a declaration is absent.
                        if apply and integrity_ok and verify_access(view,id) and r['lifecycle']['touch']>0 and r['proximity'].get('status')=='known':
                            vector_repairs.append((id,r['proximity'].get('vector')))
                    from proximity_candidates import audit_profiles
                    with failure_phase('profile_audit'):
                        faults=audit_profiles(self,r,snapshot['profiles'][id]) if state=='exact' else []
                    if faults:
                        found_here.extend({'id':id,'issue':fault} for fault in faults)
                        if apply and integrity_ok and verify_access(view,id) and set(faults)<=physical_faults:
                            profile_repairs.append(r)
                    actual=snapshot['links'][id]
                    for edge in r['relations']:
                        if dump(edge) not in actual:
                            if edge['origin']=='accepted-discovery' and (any(f['operation_id']==edge['evidence'].get('operation_id') and any(not self.current(ref['id']) for ref in self.finding_refs(f)) for f in r['findings']) or not self.current(edge['target']) or edge['evidence'].get('reference_version')!=self.get(edge['target'])['source']['version']):
                                found_here.append({'id':id,'issue':'unresolved_discovery_evidence','edge':edge})
                                continue
                            found_here.append({'id':id,'issue':'missing_edge','edge':edge})
                            native_group=edge['origin']=='deterministic-enrichment' and edge['predicate']=='part_of' and r['kind']=='office_xml_node'
                            if apply and integrity_ok and verify_access(view,id,native_group):
                                # A target in another group needs that group's own state.
                                if edge['target'] in snapshot['foreign']:
                                    deferred_edges[snapshot['foreign'][edge['target']]['source']['key']].append((edge,native_group))
                                elif verify_access(view,edge['target'],native_group):
                                    edge_repairs.append(pack_edge(edge,dump,sha))
                access_issues.extend(found_here)
                already={(x.get('id'),x['issue']) for x in [*issues,*snapshot['problems'],*found_here]}
                for r in records:
                    id=r['id']; verify_access(view,id)
                    for issue in sorted(view['verified'][id][1] if id in view['verified'] else self.verify_record(id,view['cache'],snapshot)):
                        if (r['id'],issue) not in already: record_issues.append({'id':r['id'],'issue':issue});already.add((r['id'],issue))
                if replaying:
                    # Judge every destination while its group is loaded, ignoring only
                    # the retained event itself.
                    replay_snapshot={**snapshot,'unresolved_ids':set()}
                    verified_ids.update(id for id,r in snapshot['records'].items()
                                        if id not in view['problem_ids'] and self.snapshot_state(r,snapshot)=='exact'
                                        and not (set(self.verify_record(id,view['cache'],replay_snapshot))-physical_faults)
                                        and profile_valid(r))
        # Edge repairs are only safe when no group reported a native problem.
        if any_problem: edge_repairs=[]
        else:
            # Load each target source once, however many edges point into it.
            with failure_phase('record_verification'):
                for target_key,pending in deferred_edges.items():
                    other=open_view([target_key])
                    edge_repairs.extend(pack_edge(edge,dump,sha) for edge,native_group in pending
                                        if verify_access(other,edge['target'],native_group))
        issues=[*problem_issues,*issues,*access_issues,*record_issues]
        if apply:
            # The audit above runs beside ordinary reads. The owner supplies
            # write_gate to drain readers for the writes only.
            with (getattr(self,'write_gate',None) or nullcontext)(), failure_phase('apply_repairs'):
                if edge_repairs or vector_repairs or profile_repairs:
                    with self.tx(bulk=bool(edge_repairs)):
                        copy_table(self.c,'JEdge',edge_repairs,EDGE_SCHEMA)
                        # Use native vector-array updates in one transaction.
                        for id,v in vector_repairs:
                            self.q('MATCH (n:JItem {id:$id}) SET n.vec=CAST($v AS FLOAT[512])',id=id,v=v)
                        from proximity_candidates import publish_profiles
                        for r in profile_repairs: publish_profiles(self,r)
                # Routine replay is limited to source-lifecycle retention, never an
                # intentional reset or an ambiguous legacy archive. Verify all
                # potential destinations independently, ignoring only the retained
                # event itself (attached invalid findings still block repair).
                replay={'relinked_findings':[],'unresolved_findings':[],'deterministic_restored':[]}
                if replaying:
                    replay=self.reconcile_lifecycle(self.lifecycle_anchors([key]),retained,[key],[],routine_verified=verified_ids)
                if edge_repairs or vector_repairs or profile_repairs or replay['relinked_findings'] or replay['deterministic_restored']:
                    self.checkpoint_if_needed(force=True)
            # A second full audit only proves something when this one wrote.
            # It only reads, so readers are admitted again.
            if edge_repairs or vector_repairs or profile_repairs or replaying:
                health=self.maintain(scope)
            else:
                health={'target':'ladybug','scope':scope,'checked_at':datetime.now(timezone.utc).isoformat(),'records':record_count,'issues':issues,'health':'issues' if issues else 'ok','retained_refresh_deferred':deferred}
            return {'before':issues,'after':health['issues'],'health':health,**replay}
        return {'target':'ladybug','scope':scope,'checked_at':datetime.now(timezone.utc).isoformat(),'records':record_count,'issues':issues,'health':'issues' if issues else 'ok','retained_refresh_deferred':deferred}
    def storage_status(self):
        self.verify_file_identity()
        def file_size(path):
            try:
                st=path.stat()
            except FileNotFoundError:
                return {'apparent_bytes':0,'allocated_bytes':0}
            return {'apparent_bytes':st.st_size,'allocated_bytes':st.st_blocks*512 if hasattr(st,'st_blocks') else None}
        files={'database':file_size(self.dbpath),
               'wal':file_size(self.dbpath.with_suffix(self.dbpath.suffix+'.wal'))}
        apparent=sum(v['apparent_bytes'] for v in files.values())
        allocated=sum(v['allocated_bytes'] for v in files.values()) if all(v['allocated_bytes'] is not None for v in files.values()) else None
        return {'files':files,'apparent_bytes':apparent,'allocated_bytes':allocated,
                'native_disk':self.q('CALL disk_size_info() RETURN *'),
                'native_free_space':self.q('CALL fsm_info() RETURN *')}
    def status_summary(self):
        """Read-only native inventory; no source reads, audit, or checkpoint."""
        from deterministic_enrichment import stats
        return {'database':self.dbpath.name,'checked_at':datetime.now(timezone.utc).isoformat(),
                'storage':self.storage_status(),
                'records':{'total':self.q('MATCH (n:JItem) RETURN count(n)')[0][0],
                           'sources':self.q('MATCH (n:JReceipt) RETURN count(n)')[0][0],
                           'retained_findings':self.q('MATCH (n:JRetainedFinding) RETURN count(n)')[0][0]},
                'deterministic_enrichment':stats(self)}
    def status(self,scope: str='.'):
        result=self.maintain(scope)
        result['database']=self.dbpath.name
        from deterministic_enrichment import stats
        with failure_phase('enrichment_stats'):
            result['deterministic_enrichment']=stats(self)
        with failure_phase('storage_status'):
            storage=self.storage_status()
        result['native_storage']={'disk':storage['native_disk'],'free_space':storage['native_free_space'],
                                  **{k:v for k,v in storage.items() if k not in ('native_disk','native_free_space')}}
        return result
    def list_projects(self): return {'authority':self.authority,'root':str(self.root),'target':'ladybug'}
    def require_reset(self,confirm,operation):
        if not self.admin or confirm!=operation: raise PermissionError('explicit admin and matching confirmation required')
    def reset_enrichment(self,scope: str,confirm: str,ids=None):
        self.require_reset(confirm,'reset_enrichment_ladybug')
        rows=[]; edges=[]; retained=[]; deferred_ids=[]
        for r in self.records(scope):
            if ids is not None and r['id'] not in ids: continue
            deferred_ids.append(r['id'])
            removed=[e for e in r['relations'] if e['origin'] in ('accepted-discovery','deterministic-enrichment')]
            if not removed and r['lifecycle']['touch']==0 and not r['findings'] and r['proximity']=={'status':'unknown'}: continue
            edges.extend(sha(dump(e)) for e in removed)
            r['relations']=[e for e in r['relations'] if e not in removed]
            retained.extend({'id':r['id'],'version':r['source']['version'],'finding':{k:v for k,v in f.items() if k!='status'}} for f in r['findings'])
            r['findings']=[]; r['proximity']={'status':'unknown'}; r['lifecycle']={'touch':0}
            author=r['evolution']['author_sha256']; machine=sha(dump([])); logical=sha(dump([author,machine]))
            r['evolution'].update(machine_sha256=machine,logical_sha256=logical)
            p=pack(r,dump)
            rows.append(dict(id=p['id'],record=p['record'],machineHash=machine,logicalHash=logical))
        anchors=self.lifecycle_anchors() if rows else None
        with self.tx():
            if rows:
                for event in retained: self.retain_finding(event,anchors,reason='explicit_reset')
                if edges: self.q('MATCH ()-[e:JEdge]->() WHERE e.edgeKey IN $keys DELETE e',keys=edges)
                self.q("UNWIND $rows AS row MATCH (n:JItem {id:row.id}) SET n.record=CAST(row.record AS "+VALUE_DDL+"),n.machineHash=row.machineHash,n.logicalHash=row.logicalHash,n.touch=0,n.vec=NULL,n.ngramVec=NULL,n.semanticVec=NULL,n.candidateInput=NULL,n.semanticSpace=NULL,n.searchable=''",rows=rows)
            from deterministic_enrichment import DEFERRED
            for start in range(0,len(deferred_ids),512):
                self.q('MATCH (n:JItem) WHERE n.id IN $ids SET n.deterministicAssessment=$marker,n.ngramVec=NULL,n.semanticVec=NULL,n.candidateInput=NULL,n.semanticSpace=NULL',ids=deferred_ids[start:start+512],marker=DEFERRED)
            self.defer_reset_retained([self.key(self.path(scope))],ids,owner_only=True)
        return {'status':'complete','durable_findings_retained':True}
    def prepare_reset_dependencies(self,scopes,anchors,events,unresolved=False):
        """Retire incoming affected references before their old endpoints disappear.
        The outside owner's unrelated discoveries and touch state are unchanged.
        """
        selected={i for i,a in anchors.items() if self.scope_match(a['source'],scopes)}
        retained=self.retained_entries()
        for event in events:
            op=event['finding']['operation_id']
            if event['id'] in selected or op in retained: continue
            if any(ref['id'] in selected for ref in self.finding_refs(event['finding'])):
                self.detach_for_reconciliation(event,anchors,retained,unresolved=unresolved,reason='explicit_reset' if unresolved else 'source_reconciliation')
        # Native source-observed links are reconstructable from their parser event.
        # Clear only outside owners' links to endpoints in the reset scope, while
        # both old endpoints still exist to verify their stored relation keys.
        cache={}; changes=[]
        for row in self.q('MATCH (n:JItem) WHERE n.active=true AND n.hasLink=true RETURN '+SELECT):
            if row[0] in selected: continue
            r=self.unpack_row(row,cache)
            removed=[e for e in r['relations'] if e['origin']=='native-parser' and
                     e['predicate']=='links_to' and e['target'] in selected]
            if removed:
                r['relations']=[e for e in r['relations'] if e not in removed]
                changes.append((r,removed))
        if changes:
            with self.tx():
                for r,removed in changes:
                    self.q('MATCH ()-[e:JEdge]->() WHERE e.edgeKey IN $keys DELETE e',keys=[sha(dump(e)) for e in removed])
                    self.save(r)

    def reset_all(self,scope: str,confirm: str):
        self.require_reset(confirm,'reset_all_ladybug')
        key=self.key(self.path(scope))
        if key=='.':
            from source_inventory import write_inventory
            inventory=write_inventory(self.dbpath,self.root,self.authority,self.list_sources())
            return {**self._reset_all(scope,confirm,False),'source_inventory':inventory}
        anchors=self.lifecycle_anchors([key])
        self.prepare_reset_dependencies([key],anchors,self.events(),unresolved=True)
        return self._reset_all(scope,confirm,False,anchors)
    def _reset_all(self,scope,confirm,_preserve_use,anchors=None):
        self.require_reset(confirm,'reset_all_ladybug'); self.events()
        scopekey=self.key(self.path(scope))
        anchors=anchors if anchors is not None else self.lifecycle_anchors([scopekey])
        where='' if scopekey=='.' else ' WHERE n.sourceKey=$key OR n.sourceKey STARTS WITH $prefix'
        params={} if not where else {'key':scopekey,'prefix':scopekey+'/'}
        with self.tx():
            for event in self.attached_findings(where,params): self.retain_finding(event,anchors,reason='source_reconciliation' if _preserve_use else 'explicit_reset')
            if not _preserve_use:
                self.defer_reset_retained([scopekey])
                from rebuild_recovery import remove_scope
                remove_scope(self,scopekey)
            ids=[i for i, in self.q('MATCH (n:JItem)'+where+' RETURN n.id',**params)]
            observations=[i for i, in self.q('MATCH (n:JNative)'+where+' RETURN n.id',**params)]
            if _preserve_use:
                self.retain_use_anchors(ids,anchors)
            else:
                if scopekey=='.':
                    self.q('MATCH (n:JUse) DELETE n')
                else:
                    if ids: self.q('MATCH (n:JUse) WHERE n.item IN $ids DELETE n',ids=ids)
                    retained_ids=self.retained_use_items([scopekey])
                    if retained_ids: self.q('MATCH (n:JUse) WHERE n.item IN $ids DELETE n',ids=retained_ids)
            selected=set(ids); self.retrieved={pair for pair in self.retrieved if pair[0] not in selected}
            self.q('MATCH (n:JItem)'+where+' DETACH DELETE n',**params)
            if observations: self.q('MATCH (n:JNativeChunk) WHERE n.observationId IN $ids DELETE n',ids=observations)
            self.q('MATCH (n:JNative)'+where+' DELETE n',**params)
            self.q('MATCH (n:JReceipt)'+where+' DELETE n',**params)
            if not _preserve_use:
                for key, in self.q("MATCH (n:JConfig) WHERE n.id STARTS WITH 'remote:' RETURN n.id"):
                    if self.scope_match(key.removeprefix('remote:'),[scopekey]):
                        self.q('MATCH (n:JConfig {id:$id}) DELETE n',id=key)
        return {'status':'complete','durable_findings_retained':True}
    def reset_knowledge(self,scope: str,confirm: str):
        return self.reset_knowledge_many([scope],confirm)
    def reset_knowledge_many(self,scopes,confirm):
        self.require_reset(confirm,'reset_knowledge_ladybug')
        scopekeys=[self.key(self.path(scope)) for scope in scopes]
        import shutil
        executable=os.environ.get('JITK_LADYBUG_EXTRACTOR','jitk-ladybug-native-adapter')
        has_sources=any(self.path(scope).is_file() or (self.path(scope).is_dir() and self.files(scope)) or self.remote_meta(scope) for scope in scopes) or any(self.scope_match(key,scopekeys) for key, in self.q("MATCH (r:JReceipt) RETURN r.sourceKey"))
        if has_sources and not shutil.which(executable): raise ValueError('universal_extractor_unavailable')
        inventory=None
        if '.' in scopekeys:
            from source_inventory import write_inventory
            inventory=write_inventory(self.dbpath,self.root,self.authority,self.list_sources())
        for key,version in self.q("MATCH (r:JReceipt) WHERE r.sourceKey STARTS WITH 'remote/' RETURN r.sourceKey,r.version"):
            if self.scope_match(key,scopekeys) and self.remote_meta(key):
                if 'sha256:'+sha(self.source_bytes(key))!=version: raise ValueError('source_changed')
        old=self.lifecycle_anchors(scopekeys)
        events=self.events()
        self.prepare_reset_dependencies(scopekeys,old,events)
        # Clear all selected sources before rebuilding any, so cross-source
        # discovery edges are not deleted by a later source reset.
        for scope in scopes: self._reset_all(scope,'reset_all_ladybug',True,old)
        results=[]; seconds=0
        for scope in scopes:
            if self.path(scope).exists():
                receipt=self.scan(scope); results.extend(receipt['results']); seconds+=receipt['seconds']
            scopekey=self.key(self.path(scope))
            for key,value in self.q("MATCH (n:JConfig) WHERE n.id STARTS WITH 'remote:' RETURN n.id,n.value"):
                source=key.removeprefix('remote:')
                if not self.scope_match(source,[scopekey]): continue
                meta=decode(value)
                try: results.append(self.scan_remote(meta['url'],meta['mode']))
                except (ValueError,PermissionError) as error: results.append({'key':source,'status':'failed','error':str(error),**remote.failure_details(error)})
        result={'status':'partial' if any(r['status']=='failed' for r in results) else 'complete','results':results,'seconds':seconds,'llm_calls':0}
        reconciliation=self.reconcile_lifecycle(old,events,scopekeys,results)
        return {'scan':result,**reconciliation,**({'source_inventory':inventory} if inventory else {})}
    def native_observation(self,id: str):
        r=self.get(id)
        return self.read_observation(r['native']['observation_id'])
    def verify(self,scope: str='.'):
        return self.maintain(scope)
    def capabilities(self):
        return {'target':'ladybug','runtime':'ladybug 0.23.1','extractor':PARSER,'vector_space':SPACE,'unsupported':['full universal Rust scanner fidelity verification','schema reset','native HNSW extension','complete resonance conformance']}
    def verify_record(self,id,cache=None,snapshot=None):
        r=snapshot['records'][id] if snapshot is not None else self.get(id); issues=[]
        status=self.snapshot_state(r,snapshot) if snapshot is not None else self.resolve(id)['status']
        if snapshot is None:
            rows=self.q('MATCH (n:JItem {id:$id}) RETURN n.active',id=id)
            if not rows or not rows[0][0]: issues.append('inactive_record')
        if status not in ('exact','unresolved_location'): return issues+[status]
        if snapshot is not None:
            if id in snapshot.get('unresolved_ids',set()): issues.append('unresolved_discovery_evidence')
        elif any(f['id']==id for f in self.unresolved_retained()):
            issues.append('unresolved_discovery_evidence')

        if cache is None: cache={}
        key=(r['source']['key'],r['source']['version'])
        if key not in cache:
            raw=snapshot['raw'][key[0]][0] if snapshot is not None else self.source_bytes(r['source']['key'])
            obs=parse(raw,self.extractor_key(r['source']['key']))
            try:
                stored=self.read_observation(r['native']['observation_id'])
                native_matches=stable_observation(obs)==stable_observation(stored)
                expected=self.make_records(r['source']['key'],raw,stored) if native_matches else self.make_records(r['source']['key'],raw,obs)
            except (ValueError,KeyError,TypeError,AttributeError):
                native_matches=False; expected=self.make_records(r['source']['key'],raw,obs)
            from deterministic_enrichment import targets
            cache[key]=(native_matches,{x['id']:x for x in expected},targets(obs,writer_units(obs)))
        native_matches,expected_records,groups=cache[key]
        if not native_matches: issues.append('native_payload_mismatch')
        expected=expected_records.get(id)
        if expected is None: return issues+['invalid_identity']
        for field in ('schema','id','source','kind','unit_key','normalization','location','values','native','evidence'):
            actual,wanted=r.get(field),expected.get(field)
            # Parser node ids are process-local memory addresses. A reference
            # source is reparsed on read, so comparing them reports healthy
            # records as mismatched and blocks their repair.
            if field=='native': actual,wanted=({**x,'value':stable_unit(x.get('value'))} for x in (actual,wanted))
            if actual!=wanted: issues.append('record_field_mismatch:'+field)
        actual_edges=snapshot['links'][id] if snapshot is not None else {dump(e) for e in self.neighbors(id)}
        stored_edges={dump(e) for e in r['relations']}
        for edge in expected['relations']:
            if dump(edge) not in stored_edges or dump(edge) not in actual_edges: issues.append('missing_observed_edge')
        for f in r['findings']:
            if f.get('status')=='unresolved':
                issues.append('unresolved_discovery_evidence'); continue
            try:
                self.validate_finding(id,r['source']['version'],f)
                if any(dump(e) not in stored_edges or dump(e) not in actual_edges for e in self.finding_edges(id,r['source']['version'],f)): issues.append('missing_discovery_edge')
            except (ValueError,KeyError): issues.append('unresolved_discovery_evidence')
        for edge in r['relations']:
            if edge['subject']!=id: issues.append('relation_subject_mismatch')
            try:
                other=(snapshot['records'].get(edge['target']) or snapshot['foreign'].get(edge['target'])) if snapshot is not None else self.get(edge['target'])
                if other is None: raise ValueError('unknown_id')
                if edge.get('evidence',{}).get('reference_version') not in (None,other['source']['version']): issues.append('relation_version_mismatch')
                if dump(edge) not in actual_edges: issues.append('missing_edge')
            except ValueError: issues.append('unresolved_relation')
        if r['lifecycle']['touch']>0 and status in ('exact','unresolved_location'):
            group=self.deterministic_group_edge(r,groups=groups)
            declared_groups={dump(e) for e in r['relations'] if e['origin']=='deterministic-enrichment' and e['predicate']=='part_of'}
            expected_groups={dump(group)} if group else set()
            # Do not retroactively require new Office shortcuts on legacy touched
            # records that were never assessed under this rule. Check all recorded
            # groups, and preserve the established Markdown audit.
            if (r['kind']=='markdown_event' and status=='exact' or declared_groups) and declared_groups!=expected_groups:
                issues.append('deterministic_scope_mismatch')
            if (r['proximity']!={'status':'unknown'} or not declared_groups) and r['proximity'].get('input_sha256')!=sha(self.search_text(r)):
                issues.append('deterministic_access_unverified')
        if r['proximity'].get('status')=='known':
            text=self.search_text(r)
            if r['proximity'].get('space')!=SPACE or r['proximity'].get('input_sha256')!=sha(text) or r['proximity'].get('vector')!=vector(text): issues.append('vector_profile_mismatch')
        if not (self.vector_matches(r,snapshot['vectors'][id]) if snapshot is not None else self.vector_ok(r)): issues.append('missing_or_invalid_vector')
        if status=='exact':
            from proximity_candidates import audit_profiles
            profile=snapshot['profiles'][id] if snapshot is not None else tuple(self.q('MATCH (n:JItem {id:$id}) RETURN n.candidateInput,n.ngramVec,n.semanticVec,n.semanticSpace,n.deterministicAssessment',id=id)[0])
            issues.extend(audit_profiles(self,r,profile))
        return sorted(set(issues))
    def export_okf(self,id: str):
        r=self.get(id)
        # JSON is a YAML 1.2 core-schema mapping. Deterministic unique keys,
        # no YAML aliases, coercions or custom tags.
        return '---\n'+dump({'type':'SourceUnit','x-ukc':r})+'\n---\n'
    def export_asset(self,id):
        r=self.get(id)
        issues=self.verify_record(id)
        if issues: raise ValueError('corrupt_record' if any(x not in ('source_changed','source_inaccessible','inactive_record','unresolved_discovery_evidence') for x in issues) else issues[0])
        raw=self.source_bytes(r['source']['key'])
        obs=self.native_observation(id)
        obj_hash=id.split(':')[-1]
        concept='concepts/'+obj_hash+'.md'
        source='assets/'+sha(raw)+'.bin'
        native='assets/'+sha(dump(obs))+'.json'
        md='---\n'+dump({'type':'SourceUnit','x-ukc':r,'sources':[{'resource':'/'+source}],'x-ladybug-native':'/'+native})+'\n---\n'
        bundle={'index.md':'---\n'+dump({'okf_version':'0.3'})+'\n---\n\n# Knowledge\n\n* [Source unit]('+concept+') - Source-backed knowledge position\n',concept:md,source:base64.b64encode(raw).decode(),native:dump(obs)}
        original=self.resolve(id)
        asset={'id':id,'format':'OKF 0.3','content':md,'native_payload':obs,'source':r['source'],'original_span_base64':original.get('bytes_base64'),'integrity':r['evidence'],'bundle':{'root':'index.md','concept':concept,'source_asset':source,'native_asset':native,'files':bundle,'binary_encoding':'base64'}}
        self.validate_okf_asset(asset)
        return asset
    @staticmethod
    def validate_okf_asset(asset):
        b=asset['bundle']; files=b['files']
        def frontmatter(s):
            lines=s.splitlines()
            if not lines or lines[0]!='---' or '---' not in lines[1:]: raise ValueError('corrupt_record')
            value=yaml.safe_load('\n'.join(lines[1:lines.index('---',1)]))
            if not isinstance(value,dict): raise ValueError('corrupt_record')
            return value
        meta=frontmatter(files[b['root']]); concept=frontmatter(files[b['concept']])
        if meta.get('okf_version')!='0.3' or not isinstance(concept.get('type'),str) or not concept['type']: raise ValueError('corrupt_record')
        r=concept['x-ukc']; raw=base64.b64decode(files[b['source_asset']],validate=True); obs=json.loads(files[b['native_asset']])
        if concept['sources']!=[{'resource':'/'+b['source_asset']}] or concept['x-ladybug-native']!='/'+b['native_asset']: raise ValueError('corrupt_record')
        if r['id']!=asset['id'] or r['id']!=identity(r['source']['authority'],r['source']['key'],r['source']['version'],r['kind'],r['unit_key']) or r['evidence']!=asset['integrity'] or r['source']!=asset['source'] or r['evidence']['source_sha256']!=sha(raw) or files[b['concept']]!=asset['content'] or b['concept'] not in files[b['root']] or r['schema']!='ukc/1' or r['source']['version']!='sha256:'+sha(raw) or obs!=asset['native_payload']: raise ValueError('corrupt_record')
        if r['location']['span'] is not None:
            start,end=r['location']['span']
            if not 0<=start<=end<=len(raw) or sha(raw[start:end])!=r['evidence']['span_sha256'] or base64.b64decode(asset['original_span_base64'],validate=True)!=raw[start:end]: raise ValueError('corrupt_record')
        return r
    def reset_schema(self): return {'status':'unsupported','reason':'preserve existing schema; administrative deployment not implemented'}

OPERATIONS=['scan','rescan','get','resolve','neighbors','search','enrich_deterministic','enrich','maintain','status','list_projects','list_sources','reset_enrichment','reset_all','reset_knowledge','reset_schema','capabilities','export_okf','retrieve','reinforce','activation','reset_resonance','native_observation','verify']
def cooperative_scan(db,root,authority,admin,scope='.'):
    """One native owner at a time; publish each source before the next opens.
    No secondary server/store. A pending consumer can read between sources.
    """
    from deterministic_enrichment import begin_cooperative, finish_cooperative
    start=time.monotonic(); results=[]
    k=Kit(db,root,authority,admin,wait_lock=True,allow_create=False)
    try:
        sources=[k.key(p) for p in k.files(scope)]
        run=begin_cooperative(k,scope)
    finally: k.close()
    for key in sources:
        k=Kit(db,root,authority,admin,wait_lock=True,allow_create=False)
        try:
            try: result=k.scan_one(k.path(key))
            except Exception as e: result={'key':key,'status':'failed','error':str(e)}
            results.append(result)
        finally: k.close()
        # A receipt is visible after the owning database closes, before the
        # next source opens. Waiting CLI readers can acquire the same lock.
        if os.environ.get('JITK_SCAN_PROGRESS'): print(dump(result),file=sys.stderr,flush=True)
    k=Kit(db,root,authority,admin,wait_lock=True,allow_create=False)
    try:
        repaired=k.finalize_scan(results,scope)
        # Clear only after terminal intake finalization. An interrupted scan
        # leaves the guard durable; resume the original exact scope.
        finish_cooperative(k,run)
    finally: k.close()
    return {'status':'partial' if any(r['status']=='failed' for r in results) else 'complete','results':results,'seconds':time.monotonic()-start,'llm_calls':0,'reconciled_observed_edges':repaired}
def main():
    p=argparse.ArgumentParser(); p.add_argument('--db',required=True); p.add_argument('--root'); p.add_argument('--authority'); p.add_argument('--admin',action='store_true'); p.add_argument('--cooperative',action='store_true',help='release native owner after each scanned source'); p.add_argument('--wait-lock',action='store_true',help='wait for current native owner'); p.add_argument('operation'); p.add_argument('args',nargs='?',default='{}'); a=p.parse_args()
    legacy_op=a.operation.removesuffix('_ladybug')
    if not Path(a.db).is_file():
        raise SystemExit('Database does not exist; create it explicitly before connecting')
    legacy_admin={'scan','rescan','enrich_deterministic','reset_enrichment','reset_all','reset_knowledge','reset_schema','reset_resonance','clean_rebuild'}
    if legacy_op in legacy_admin and not a.admin:
        print(json.dumps({'status':'blocked','code':'unauthorized','message':'Administrative execution context required'})); return
    if a.cooperative:
        if legacy_op!='scan': p.error('--cooperative applies to the standalone scan operation')
        print(json.dumps(cooperative_scan(a.db,a.root,a.authority,a.admin,**json.loads(a.args)),ensure_ascii=False)); return
    try: kit=Kit(a.db,a.root,a.authority,a.admin,wait_lock=a.wait_lock,allow_create=False)
    except ValueError as e:
        if str(e).startswith(('database_busy:','native_layout_upgrade_required:')):
            if a.operation=='mcp':
                print(str(e),file=sys.stderr); raise SystemExit(1)
            print(json.dumps({'status':'blocked','code':str(e).split(':',1)[0],'message':str(e)})); return
        raise
    except RuntimeError as e:
        if a.operation=='mcp':
            print('native database unavailable: '+str(e),file=sys.stderr); raise SystemExit(1)
        print(json.dumps({'status':'failed','code':'native_failure','message':'Native database open failed; preserve authoritative source and native accepted findings','detail':str(e)})); return
    try:
        if legacy_op=='clean_rebuild':
            from clean_rebuild import rebuild
            print(json.dumps(rebuild(kit,**json.loads(a.args)),ensure_ascii=False))
        elif a.operation=='session':
            from mcp_seam import serve_session
            serve_session(kit)
        elif a.operation=='request':
            from mcp_seam import Seam
            seam=Seam(kit)
            lines=[a.args]
            for line in lines:
                try:
                    request=json.loads(line)
                    result=seam.invoke(request['operation'].removesuffix('_ladybug'),request['args'])
                except (ValueError,KeyError,TypeError,AttributeError):
                    result={'status':'failed','code':'invalid_input','message':'Expected JSON operation and args'}
                print(json.dumps(result,ensure_ascii=False),flush=True)
        elif a.operation=='mcp':
            from mcp_seam import serve, serve_http
            options=json.loads(a.args)
            if options=={}: serve(kit)
            elif isinstance(options,dict) and set(options)=={'transport','port'} and options['transport']=='http':
                serve_http(kit,options['port'])
            else: raise ValueError('Unsupported MCP transport options')
        else:
            op=a.operation.removesuffix('_ladybug')
            if op not in OPERATIONS: raise ValueError('unsupported operation')
            print(json.dumps(getattr(kit,op)(**json.loads(a.args)),ensure_ascii=False))
    finally: kit.close()
if __name__=='__main__': main()
