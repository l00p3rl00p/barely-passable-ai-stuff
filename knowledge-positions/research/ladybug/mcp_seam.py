"""SDF 1.3.0 wire adapter for the existing Ladybug kit.

Single bound project; no partition support. Native storage and algorithms stay
in Kit. Incomplete backend capabilities are reported rather than invented.
"""
import asyncio, base64, json, uuid, hmac, secrets, os, logging
from collections import Counter, OrderedDict
from threading import RLock
from time import monotonic
from retrieval_metrics import RetrievalMetrics, OUTCOMES as FEEDBACK_OUTCOMES
from contextvars import ContextVar
from contextlib import asynccontextmanager, contextmanager
from pathlib import Path
from urllib.parse import urlparse, unquote
import jsonschema
from native_values import encode, decode
from native_query import (NativeQueryTimeout, NativeQueryCancelled, QueryCancellation, native_call, profile_operation, policy as native_query_policy)
from mcp.server.lowlevel import Server
from mcp.server.stdio import stdio_server
from mcp.types import Tool, ToolAnnotations
from mcp import types as mt
import remote_sources as remote
from skill_resources import skill_manifest, read_skill, skill_bundle, skill_discovery, guidance
from retrieval import DEFAULT_HYBRID_METHODS, METHODS, BASE, ALGORITHMS, VECTOR_METHODS, VECTOR_METRICS, VECTOR_METRIC_GUIDANCE, search as compound_search, traverse
from ranked_pages import RankedPages, TTL_SECONDS, DEFAULT_ROWS, PAGE_ROWS, PAGE_BYTES, SNAPSHOT_ROWS, SNAPSHOT_BYTES
from jitk_ladybug import dump, sha, SPACE, parse, identity, stable_observation, stable_unit, vector

DEST='ladybug'
REV='effb8fb2a03ad4e5094e7bd6345e0b2ef27d35eb'
TEXT={'type':'string','minLength':1,'pattern':r'\S'}
ID={'type':'string','pattern':'^ukc:v1:[a-f0-9]{64}$'}
BOOL={'type':'boolean'}
OBJ={'type':'object'}
LIMIT={'type':'integer','minimum':1,'maximum':100}
def arr(item): return {'type':'array','items':item,'minItems':1,'uniqueItems':True}
def obj(props,required=()): return {'type':'object','properties':props,'required':list(required),'additionalProperties':False}
SCOPE=obj({'project':TEXT,'partition':TEXT},['project'])
SOURCES=arr(TEXT); IDS=arr(ID)
HOPS={'type':'integer','minimum':1,'maximum':3}
BOUNDED={'type':'integer','minimum':1,'maximum':5000}
GRAPH_FILTERS=obj({'relation_types':arr(TEXT),'direction':{'enum':['incoming','outgoing','both']},'limit':LIMIT,'hops':HOPS,'node_limit':LIMIT,'algorithm':{'enum':list(ALGORITHMS)},'target':ID})
SEARCH_OPTIONS=obj({'cursor':TEXT,'limit':{'type':'integer','minimum':1,'maximum':PAGE_ROWS,'default':DEFAULT_ROWS},'batch_size':{'type':'integer','minimum':1},'source_prefix':TEXT,'kind':TEXT,'threshold':{'type':'number','minimum':0,'maximum':1},'vector_metric':{'enum':list(VECTOR_METRICS)},'candidate_limit':{'type':'integer','minimum':1},'remote_limit':{'type':'integer','minimum':0},'methods':arr({'enum':list(BASE)}),'hops':HOPS,'node_limit':LIMIT,'edge_limit':LIMIT,'relation_types':arr(TEXT),'direction':{'enum':['incoming','outgoing','both']},
    # original (default, unchanged): candidates are verified against originals.
    # candidate: recorded leads only; no original acquisition; ranked excluded.
    'verification':{'enum':['original','candidate']}})
# verification:candidate is search-only: answer results carry no data.verification marker.
ANSWER_SEARCH_OPTIONS=obj({key:value for key,value in SEARCH_OPTIONS['properties'].items() if key not in ('cursor','verification')})
SUGGESTIONS={'ranked': 'Returns ranked, verified original-source passages with canonical positions, versions and '
           'coverage, including reference-only content. Useful evidence for any question; can supply '
           'starting IDs for other methods.',
 'exact': 'Returns identities matching canonical KP ID, indexed exact path or name. Deterministic '
          'identity/location match, not a full-text phrase search.',
 'structural': 'Returns positions for indexed source/file/path structure. Supplies canonical IDs, '
               'source location and structural context for resolving, comparing or traversing KPs.',
 'graph': 'Returns recorded typed relationships and bounded neighborhood paths from known KP '
          'identities. Reveals connections, containment, dependencies and other recorded relations; '
          'does not invent semantic edges.',
 'fuzzy': 'Returns approximate matches to available indexed names, paths or text despite spelling '
          'variation. Scores are matching strength, not evidence confidence; reference-only text may be '
          'absent.',
 'token_overlap': 'Returns results sharing indexed tokens/terms without requiring embeddings. Scores '
                  'are word overlap, not truth or meaning; reference-only text may be absent.',
 'lexical': 'Returns literal indexed text/name matches. Coverage depends on available indexed text; '
            'reference-only body content may be absent. Zero hits are not proof of absence.',
 'vector': 'Returns similarity leads from compatible enriched vectors. Current lexical-hash proximity '
           'is not semantic confidence; unenriched positions lack vectors. Leads can be combined with '
           'other methods and resolved.',
 'hybrid': 'Returns combined results from the native default combination when options.methods is omitted, or explicitly selected methods, with per-method '
           'contributions and optional bounded graph expansion. Different methods may discover '
           'complementary positions; duplicate KPs are not independent evidence.',
 'resonance': 'Returns recorded learned-use observations matching a cue: experience and potentially '
              'useful prior evidence, not current authority. No match means no recorded matching '
              'experience, not absence of knowledge.'}
GRAPH_ALGORITHM_GUIDANCE={'bfs': 'Returns breadth-first node order from the root, by successive distance layers.',
 'dfs': 'Returns depth-first preorder from the root.',
 'shortest_path': 'Returns a minimum-hop path to a known target (unit edge costs), or none within the '
                  'bounded graph.',
 'reachable': 'Returns whether a target is reachable, or the reachable node set without a target, '
              'within the bounded graph.',
 'topological_sort': 'Returns a dependency-compatible ordering of directed edges if acyclic, or null '
                     'when a cycle prevents it.',
 'union_find': 'Returns disjoint groups joined by recorded edges, ignoring edge direction.',
 'cycle': 'Returns one directed cycle if present in the bounded graph, otherwise an empty list.',
 'connected_components': 'Returns undirected connected groups in the bounded graph.',
 'bipartite': 'Returns whether the bounded undirected graph can be partitioned into two groups with no '
              'same-group edge.',
 'flood_fill': 'Returns all nodes in the root’s undirected connected component.',
 'minimum_spanning_forest': 'Returns a connecting set of existing edges with minimum total unit costs; '
                            'not a weighted optimization or semantic importance score.',
 'ancestors': 'Returns nodes with a directed path to the root, preserving recorded edge direction.',
 'descendants': 'Returns nodes reachable by a directed path from the root, preserving recorded edge '
                'direction.',
 'neighborhood': 'Returns the root and bounded reachable neighbors in breadth-first order.'}
TOOL_DESCRIPTIONS={'capabilities': 'Discover available native operations, retrieval methods, graph algorithms, outcome '
                 'types, limits and composition. Scope and permissions are explicit. Choose or combine '
                 'capabilities according to the evolving use case, not a fixed method-to-task mapping.',
 'search': 'For broad knowledge discovery, prefer method=hybrid with options.methods omitted to invoke the existing native composite search; choose explicit individual methods when the investigation warrants them. Discover canonical KPs using ranked (verified original passages), exact (identity/path/name '
           'match), structural (indexed source positions), graph (recorded relations), fuzzy '
           '(approximate matches), token_overlap (shared terms), lexical (literal indexed text), vector '
           '(legacy lexical-hash similarity), ngram_vector (signed word/character ngram proximity), '
           'semantic_vector (pinned local Model2Vec semantic proximity), hybrid (combined '
           'methods and optional graph expansion), resonance (recorded learned experience). Select '
           'methods or combinations as the evolving use case calls for; preserve the original wording when terminology is uncertain. Consider semantic_vector for paraphrase/concept associations and ngram_vector for fragments/spelling; explicitly select them in hybrid options.methods when useful. Check live availability and coverage before interpreting empty hits; carry returned canonical IDs '
           'into other searches, native set operations, graph algorithms or original resolution. Method '
           'contributions, bounds and coverage describe results, not truth or a mandated sequence. Vector options.vector_metric selects cosine, distance, dot_product or inner_product, with native raw values and normalized ranking scores. For '
           'ranked running/ready pages, repeat the same query, method, scope and selection with the '
           'actual data.pagination.next_cursor in options.cursor. Default 50, max 200 KPs per page; '
           'never restart or invent a cursor.',
 'get': 'Returns recorded metadata, position, relationships and available enrichment for a known '
        'canonical KP ID. Can be composed directly with comparison, graph traversal or original '
        'resolution without repeating discovery.',
 'resolve': 'Returns verified original source bytes, exact source version, span, integrity and receipt '
            'for a canonical KP. Inaccessible or changed original sources fail explicitly. Provides '
            'evidence, not inference.',
 'neighbors': 'Returns typed recorded edges and bounded graph outcomes: bfs (distance-layer order), dfs '
              '(depth preorder), shortest_path (minimum-hop path), reachable (reachability/set), '
              'topological_sort (acyclic ordering), union_find/connected_components (disjoint connected '
              'groups), cycle (a directed cycle), bipartite (two-colorability), flood_fill (root '
              'component), minimum_spanning_forest (unit-cost connecting edges), ancestors/descendants '
              '(directed reachability sets), neighborhood (bounded neighbors). Compose any outcomes or '
              'algorithms according to the use case via canonical IDs, direction, relation filters, '
              'target and limits. No fixed application, global absence claim or invented links.',
 'native_working_set': 'Returns deterministic filters, groups, set intersections/differences and '
                       'bounded induced existing edges for already obtained canonical KP IDs, including '
                       'results from different methods in the same explicit scope. Supply ids, optional '
                       'compare_ids, filters, group_by, include_graph and bounds; up to 2,000 selected '
                       'IDs across sets. Supports iterative analysis and caller-side algorithms without '
                       'inference, fresh original verification, touch or persistent working-set '
                       'storage.',
 'answer': 'Returns deterministic native count/list/get/resolve/neighbor outcomes expressible in the '
           'supported question shape, with evidence, leads and coverage. Not a general LLM answer. '
           'Compose these outcomes with other capabilities.',
 'native_observation': 'Returns a canonical KP’s stored parser observation, including '
                       'extraction/reconstruction evidence. Combine with resolve to compare recorded '
                       'position with original source bytes.',
 'resonance_activate': 'Returns recorded learned-use observations for a cue, offering potentially '
                       'reusable prior experience. Compose with other evidence discovery and '
                       'verification; absence is not a knowledge gap.',
 'resonance_reinforce': 'Records genuinely useful, successfully resolved evidence for a future cue only '
                        'when authorized. Requires real canonical ID and retrieval_id; never reinforce '
                        'an unverified hit or invent experience.',
 'native_retrieval_feedback': 'Records actual caller use of one retrieval receipt: sufficient from '
                              'JITK, independently verified, or external fallback. Report once after '
                              'use. No knowledge write; never fabricate feedback.',
 'status': 'Read-only native storage and touch counts (mode:summary), fresh maintenance audit (default), or inspect an explicit operation ID in the same authorized '
           'scope. Live mutation state distinguishes queued/running and elapsed/wait time; stored '
           'terminal receipts remain authoritative. Poll status_ladybug with the operation ID. '
           'An interrupted mutation without a confirmed receipt is unknown; reconcile before retry. '
           'No repair or cached-health substitution.',
 'maintain': 'Refresh the bound knowledge base: apply:false audits; apply:true deterministically '
             'repairs recorded access and reports unresolved findings. No LLM enrichment, new source '
             'admission or reset.'}
# Explain expansive working knowledge without prescribing a retrieval sequence.
TOOL_DESCRIPTIONS['capabilities'] += ' Practice exaptation through structural isomorphism: reuse capabilities when their governing relationships transfer; test the correspondence. JITK enables expansive intelligence: immediate answers, expanded understanding, generative questions, transferable principles and ephemeral working knowledge to bring order to complexity. Explore all four known/unknown categories and challenge concept blindness; no guarantee of completeness. The five values can interact to support intuition: noticing a promising possibility before a question is formed. Explore it as a lead; verify before asserting. The human prompt supplies the starting question, hypothesis or direction. Combining two, three, four or more available methods and algorithms can increase task-specific intuition by revealing previously unrecognized connections and possibilities. Premature filtering can reduce success by excluding the evidence that would prompt a new insight; preserve useful expansive context and focus when appropriate. No combination or order is mandatory.'
TOOL_DESCRIPTIONS['search'] += ' When hybrid options.methods is omitted, the default is structural, ngram_vector, semantic_vector, resonance over recorded knowledge; selected originals are resolved for evidence. Explicitly select ranked to search original content across sources; explicit selections override the default.  Expand or narrow as needed. Investigate connections, clusters and outliers; returned KPs can inform later questions even when they do not answer this one. Retain useful IDs in bounded task context. Use dual, triple, quadruple or larger supported combinations to expand task-specific intuition from the human prompt; premature filtering can hide the evidence that prompts the next insight.'
TOOL_DESCRIPTIONS['native_working_set'] += ' Filter selected evidence without losing useful leads for later inquiry; grouping and connectivity are not truth or relevance.'
SUGGESTIONS['ngram_vector']='Signed word and character ngram proximity using its own deterministic Touch 1 profile; useful for fragments or spelling variation. Explicitly include in hybrid options.methods when useful. Returns candidate leads, not factual evidence.'
SUGGESTIONS['semantic_vector']='Local static semantic proximity using its own compatible Touch 1 profile; useful for paraphrases or approximate concept recollections, including the original human wording. Explicitly include in hybrid options.methods when useful. Actual model availability and profile coverage are reported. Scores are not factual evidence.'
SUGGESTIONS['hybrid'] += ' Expand, combine or refine as the inquiry evolves; unexpected KPs may inform the next question.'
SUGGESTIONS['hybrid'] += ' The human prompt is the starting direction. Combining any supported methods and algorithms, in any number, can improve task-specific intuition by revealing unexpected possibilities; filtering too early can hide the knowledge that prompts the next question.'

# required keys and optional properties are explicitly specified for every operation.
FIELDS={
 'capabilities':({},[]),'list_projects':({},[]),'status':({'operation_id':TEXT,'mode':{'type':'string','enum':['summary','audit']}},[]),
 'scan':({'sources':SOURCES,'source_mode':{'enum':list(remote.MODES)}},[]),'rescan':({'sources':SOURCES,'source_mode':{'enum':list(remote.MODES)}},[]),
 'admit':({'source':OBJ,'observations':{'type':'array','items':OBJ}},['source','observations']),
 'enrich_deterministic':({'ids':IDS,'sources':SOURCES},[]),
 'enrich':({'target':obj({'id':ID,'expected_source_version':TEXT},['id','expected_source_version']),
            'delta':obj({'category':{'enum':['discovery','critical_insight','investigation']},'explanation':TEXT,'facts':{'type':'array','items':OBJ},'relationships':{'type':'array','items':obj({'subject':ID,'target':ID,'predicate':TEXT,'qualification':TEXT},['subject','target','predicate','qualification'])},'investigation':OBJ},['category','explanation']),
            'evidence':arr(obj({'id':ID,'qualification':TEXT,'quote':TEXT},['id','qualification','quote']))},['target','delta','evidence']),
 'put_vector':({'id':ID,'descriptor':OBJ,'values':{'type':'array','items':{'type':'number'}}},['id','descriptor','values']),
 'upsert_relation':({'edge':OBJ,'evidence':{'type':'array','items':OBJ}},['edge','evidence']),
 'maintain':({'apply':BOOL},[]),'verify':({'ids':IDS},['ids']),
 'get':({'id':ID},['id']),'resolve':({'id':ID},['id']),
 'neighbors':({'id':ID,'filters':GRAPH_FILTERS},['id']),
 'answer':({'question':{'oneOf':[
     obj({'kind':{'const':'count'},'query':TEXT,'method':{'enum':['exact','lexical','structural','vector','ngram_vector','semantic_vector']},'options':obj({})},['kind','query','method']),
     obj({'kind':{'const':'list'},'query':TEXT,'method':{'enum':list(METHODS)},'options':ANSWER_SEARCH_OPTIONS},['kind','query','method']),
     *[obj({'kind':{'const':kind},'id':ID},['kind','id']) for kind in ('get','resolve')],
     obj({'kind':{'const':'neighbors'},'id':ID,'filters':GRAPH_FILTERS},['kind','id'])
 ]}},['question']),
 'search':({'query':TEXT,'method':{'enum':list(METHODS)},'options':SEARCH_OPTIONS},['query','method']),
 'reset_knowledge':({'confirm':BOOL,'sources':SOURCES},['confirm']),
 'reset_enrichment':({'confirm':BOOL,'ids':IDS},['confirm']),
 'reset_all':({'confirm':BOOL},['confirm']),'reset_schema':({'confirm':BOOL},['confirm']),
 'rebuild':({'sources':SOURCES,'accepted_findings':{'type':'array','items':OBJ},'confirm':BOOL},['sources','accepted_findings','confirm']),
 'export_okf':({'ids':IDS},['ids']),'import_okf':({'assets':arr(OBJ)},['assets']),
 'resonance_activate':({'cue':TEXT,'date':{'type':'string','format':'date'},'limit':LIMIT},['cue']),
 'resonance_reinforce':({'id':ID,'cue':TEXT,'retrieval_id':TEXT},['id','cue','retrieval_id']),
 'resonance_reset':({'confirm':BOOL,'ids':IDS},['confirm'])}
EXTENSIONS={
 'guide':({'intent':{'enum':['help','find','connect','reset','replace']},'target':TEXT},['intent'],'Explain live intent choices and consequences; ask the human to select; never perform a mutation'),
 'native_skill':({'name':{'enum':['jitk','jitk-ladybug','ladybug-skill']}},['name'],'Return release-owned JITK skill files in prerequisite order, or the official ladybug-skill reference for authorized engine development; use only when relevant'),
 'native_observation':({'id':ID},['id'],'Read stored parser observation'),
 'native_tree_query':({'id':ID,'query':{'type':'string','minLength':1,'maxLength':16384},'limit':{'type':'integer','minimum':1,'maximum':200,'default':50}},['id','query'],'Invoke native Tree-sitter grammar queries against the current original source selected by an active canonical KP. Returns grouped native captures with verified canonical KP IDs, coordinates and evidence. Whole selected source; no new parser, source admission, mutation or inferred relationship. Bounds and unsupported host predicates are explicit.'),
 'native_working_set':({'ids':{**IDS,'maxItems':2000},'compare_ids':{**IDS,'maxItems':2000},
     'filters':obj({'source_prefix':TEXT,'kind':TEXT,'min_touch':{'type':'integer','minimum':0,'maximum':3},'max_touch':{'type':'integer','minimum':0,'maximum':3}}),
     'group_by':{'enum':['source','source_version','kind','touch']},'include_graph':BOOL,'relation_types':arr(TEXT),
     'limit':{'type':'integer','minimum':1,'maximum':PAGE_ROWS,'default':DEFAULT_ROWS},'edge_limit':LIMIT},['ids'],
     'Deterministically filter, group, compare ID sets and return recorded induced graph edges for selected active KPs; max 2000 selected IDs, no original read, inference, touch or persistent working set.'),
 'native_retrieval_feedback':({'event_id':{'type':'string','pattern':'^[a-f0-9]{32}$'},'outcome':{'enum':list(FEEDBACK_OUTCOMES)}},['event_id','outcome'],'Report actual caller use of one retrieval receipt: JITK sufficient, independently verified, or external fallback; no knowledge write'),
 'list_sources':({},[],'List registered native source tags, locators, modes and admission versions without reading sources'),
 'list_databases':({},[],'List exact managed knowledge databases, authorities and availability; use scope.project to select one'),
 'create_database':({'name':TEXT,'root':TEXT,'confirm':BOOL},['name','confirm'],'Create one independent named managed knowledge database; optional root binds an existing local directory; does not change default or active binding'),
 'register_database':({'name':TEXT,'client':{'enum':['codex','claude','antigravity']},'confirm':BOOL},['name','client','confirm'],'Register existing local database using its exact filename stem as the MCP name; restart client')}
LOCAL_MANAGEMENT={'list_databases','create_database','register_database'}
WORKSPACE_OPERATIONS={'scan','rescan','enrich_deterministic','list_databases','create_database'}
_workspace_authorized=ContextVar('workspace_authorized',default=False)
UNSCOPED={'capabilities','list_projects','native_skill','guide'} | LOCAL_MANAGEMENT
MUTATIONS={'create_database','scan','rescan','admit','enrich_deterministic','enrich','put_vector','upsert_relation','maintain','reset_knowledge','reset_enrichment','reset_all','reset_schema','rebuild','import_okf','resonance_reinforce','resonance_reset'}
ADMIN={'scan','rescan','admit','enrich_deterministic','put_vector','upsert_relation','reset_knowledge','reset_enrichment','reset_all','reset_schema','rebuild','import_okf','resonance_reset'}
# Only the existing scan/rescan operations, not native administrative access.
SOURCE_ADMISSION=frozenset({'scan','rescan'})
SOURCE_FAILURES=frozenset({'source_inaccessible','source_changed','version_conflict','dropbox_read_access_unconfigured','dropbox_read_access_unavailable','invalid_source_mode'})
_remote_source_authorized=ContextVar('remote_source_authorized',default=False)
UNSUPPORTED={'admit':'External scanner observation admission not wired', 'put_vector':'External profile validation not implemented','upsert_relation':'External edge admission not implemented','reset_schema':'Existing schema preserved; no administrative schema reset'}
OUTCOMES=['completed','no_op','accepted','running','partial','failed','blocked','unsupported','unknown']
ENVELOPE=obj({'operation':TEXT,'destination':{'const':DEST},'scope':{'anyOf':[SCOPE,{'type':'null'}]},'outcome':{'enum':OUTCOMES},'data':OBJ,'errors':{'type':'array','items':obj({'code':TEXT,'message':TEXT},['code','message'])},'operation_id':{'type':['string','null']}},['operation','destination','scope','outcome','data','errors','operation_id'])
# Operation-specific successful data requirements.
DATA_FIELDS={'guide':['guidance'],'native_skill':['skills'],'capabilities':['identity','operations','extensions','methods','profiles'],'list_projects':['projects'],'list_sources':['sources'],'status':['identity','status'],'maintain':['health','findings','repairs','verification'],'verify':['findings','valid'],'get':['record'],'resolve':['source'],'neighbors':['edges'],'search':['results'],'answer':['answer','evidence','leads','coverage'],'export_okf':['assets'],'resonance_activate':['results'],'native_observation':['observation'],'native_tree_query':['results','coverage'],'native_working_set':['results','groups','comparison','graph','coverage']}
def schema(op):
    fields,required=(FIELDS.get(op) or EXTENSIONS[op][:2]); fields=dict(fields); required=list(required)
    if op not in UNSCOPED: fields['scope']=SCOPE; required.append('scope')
    if op in MUTATIONS: fields['request_id']=TEXT
    return obj(fields,required)
def output_schema(op):
    result=json.loads(json.dumps(ENVELOPE)); result['properties']['operation']={'const':op}
    fields=DATA_FIELDS.get(op,['receipt'])
    data_types={'skills':'array','evidence':'array','leads':'array','extensions':'array','methods':'array','profiles':'array','projects':'array','sources':'array','findings':'array','repairs':'array','valid':'boolean','edges':'array','results':'array','assets':'array','groups':'array'}
    result['allOf']=[{'if':{'properties':{'outcome':{'enum':['completed','no_op']}}},'then':{'properties':{'data':{'required':fields,'properties':{k:{'type':data_types.get(k,'object')} for k in fields}}}}}]
    return result
class Fault(Exception):
    def __init__(self,code,message,outcome='failed',*,access=None):
        self.code=code; self.message=message; self.outcome=outcome; self.access=access
TOUCH1_INTAKE={'scan','rescan','import_okf','rebuild','reset_knowledge'}
# Deliberate initial concurrency boundary: ordinary retrieval and receipt
# inspection can overlap committed source intake. Multi-stage lifecycle
# reconciliation, repair and signing-key reset remain exclusive.
SNAPSHOT_READS={'get','resolve','search','answer','neighbors','list_sources',
                'native_observation','native_tree_query','native_working_set','export_okf','resonance_activate','verify'}

# Most findings listed per maintenance result; counts always cover all of them.
FINDING_LIMIT=500

async def native_worker(fn,*args,interrupt_read=False):
    """Do not release an owner/reader permit while its thread is still native."""
    from anyio import CancelScope, to_thread
    cancellation=QueryCancellation() if interrupt_read else None
    task=asyncio.create_task(to_thread.run_sync(native_call,fn,args,cancellation))
    try: return await asyncio.shield(task)
    except asyncio.CancelledError:
        if cancellation is not None: cancellation.cancel()
        # AnyIO uses level cancellation; asyncio.cancel() can also be issued
        # repeatedly. Neither may cancel the worker or release its permit.
        with CancelScope(shield=True):
            while not task.done():
                try: await asyncio.shield(task)
                except asyncio.CancelledError: continue
                except Exception: break
        if task.done() and not task.cancelled(): task.exception()
        raise

class IntakeGate:
    """Bounded shared intakes, exclusive graph/lifecycle boundaries.

    Only used on the owner event loop. State release is synchronous so a
    repeatedly cancelled task cannot leak a lease. A waiting exclusive task
    permits the current cohort to reach its two-intake bound, then drains it;
    successive short intakes cannot starve Refresh or Touch 1.
    """
    def __init__(self,limit=2):
        self.limit=limit
        self.active=0
        self.admitted=0
        self.keys=set()
        self.exclusive=False
        self.waiting_exclusive=0
        self.changed=asyncio.Event()

    def signal(self):
        self.changed.set()
        self.changed=asyncio.Event()

    async def __aenter__(self):
        self.waiting_exclusive+=1
        try:
            while self.exclusive or self.active:
                await self.changed.wait()
            self.exclusive=True
            return self
        finally:
            self.waiting_exclusive-=1
            self.signal()

    async def __aexit__(self,*exc):
        self.exclusive=False
        self.signal()

    @asynccontextmanager
    async def shared(self,keys=()):
        keys=set(keys)
        while (self.exclusive or self.active>=self.limit or self.keys.intersection(keys)
               or self.waiting_exclusive and (not self.active or self.admitted>=self.limit)):
            await self.changed.wait()
        if not self.active: self.admitted=0
        self.active+=1
        self.admitted+=1
        self.keys.update(keys)
        try:
            yield
        finally:
            self.keys.difference_update(keys)
            self.active-=1
            self.signal()

class Seam:
    def __init__(self,kit,local_management=False,remote_source_enabled=False,workspace=None,workspace_local=False,ranked_pages=None):
        if not kit.authority.strip(): raise ValueError('project authority must be nonempty')
        # Validate owner policy before publishing any MCP readiness.
        native_query_policy()
        self._owner_kit=kit
        self._request_kit=ContextVar('ladybug_request_kit',default=None)
        if not hasattr(kit,'retrieval_metrics'): kit.retrieval_metrics=RetrievalMetrics()
        self.metrics=kit.retrieval_metrics
        self.idle_metrics=OrderedDict()
        self.idle_metrics_lock=RLock()
        self.local_management=local_management
        self.remote_source_enabled=remote_source_enabled
        self.workspace=workspace; self.workspace_local=workspace_local
        self.sdk_anchor_lock=IntakeGate()
        self.sdk_publication_gate=IntakeGate()
        self.sdk_read_gate=asyncio.Lock()
        self.sdk_read_slots=asyncio.Semaphore(2)
        # Separate bounded native receipt reads from long retrievals, but drain
        # them before exclusive lifecycle operations may change storage.
        self.sdk_receipt_slot=asyncio.Semaphore(1)
        # Only active requests: no terminal cache, source payload or second store.
        self.live_requests={}
        self.live_request_lock=RLock()
        from deterministic_enrichment import Worker
        self.touch1_worker=Worker()
        self.touch1_wake=asyncio.Event()
        self.touch1_idle_worker=Worker()
        self.touch1_idle_path=None
        self.touch1_idle_retry={}
        # Read-only audit jobs are owner-local, bounded and never persisted as knowledge.
        self.status_jobs={}
        self.search_jobs={}
        self.ranked_pages=ranked_pages if ranked_pages is not None else RankedPages()
        # Native operational signing key, not a second knowledge store. Created
        # once at server initialization; resolving a record performs no write.
        key=kit.q("MATCH (n:JConfig {id:'mcp_receipt_key'}) RETURN n.value")
        if not key:
            secret=secrets.token_hex(32)
            kit.q("CREATE (n:JConfig {id:'mcp_receipt_key',value:$v})",v=encode(secret))
        else: secret=decode(key[0][0])
        self.receipt_key=bytes.fromhex(secret)
    @property
    def k(self):
        return self._request_kit.get() or self._owner_kit
    @asynccontextmanager
    async def exclusive_reads(self):
        # Close admission before draining both native readers. This also
        # prevents a continuous stream of new reads from starving a reset.
        async with self.sdk_read_gate, self.sdk_read_slots, self.sdk_read_slots, self.sdk_receipt_slot:
            yield
    def invoke_maintain(self,args):
        """Refresh on a native worker thread; readers drain only while it writes."""
        from anyio import from_thread
        @contextmanager
        def write_gate():
            gate=self.exclusive_reads()
            from_thread.run(gate.__aenter__)
            try: yield
            finally: from_thread.run(gate.__aexit__,None,None,None)
        kit=self._owner_kit; kit.write_gate=write_gate
        try: return self.invoke('maintain',args)
        finally: kit.write_gate=None
    def invoke_snapshot(self,op,args):
        try:
            with self._owner_kit.read_snapshot() as reader:
                token=self._request_kit.set(reader)
                try: return self.invoke(op,args)
                finally: self._request_kit.reset(token)
        except Exception:
            return self.envelope(op,args.get('scope') if isinstance(args,dict) else None,'failed',
                errors=[{'code':'native_failure','message':'Native read snapshot failed; retry this read or inspect status'}])
    def explicit_intake_keys(self,op,args):
        # Only independent, explicit scan sources can share the anchor. Broad
        # directory scans and every rescan/reset/import/enrichment stay exclusive.
        if op!='scan' or not isinstance(args,dict) or not args.get('sources'):
            return None
        if list(jsonschema.Draft202012Validator(schema(op)).iter_errors(args)):
            return None
        try:
            selections=args['sources']
            if any(remote.is_remote(s) for s in selections) and not all(remote.is_remote(s) for s in selections):
                return None
            # sources resolves local aliases and normalizes remote locators;
            # never acquire a lease using raw request text.
            keys={('source',key) for key in self.sources(selections)}
            if args.get('request_id'):
                keys.add(('request',args['request_id']))
            return keys
        except (ValueError,Fault,PermissionError):
            return None

    def check_intake_keys(self,selections):
        # Local aliases may have been retargeted while waiting for a lease.
        # Recheck the exact resolved selection before recording any intent.
        reserved=getattr(self.k,'intake_source_keys',None)
        if reserved is not None and frozenset(selections or ())!=reserved:
            raise Fault('source_changed','Explicit source identity changed while queued; retry using the intended exact source')

    def invoke_intake(self,op,args,keys):
        try:
            with self._owner_kit.intake_connection() as intake:
                intake.intake_source_keys=frozenset(key for kind,key in keys if kind=='source')
                token=self._request_kit.set(intake)
                try: return self.invoke(op,args)
                finally: self._request_kit.reset(token)
        except Exception:
            return self.envelope(op,args.get('scope') if isinstance(args,dict) else None,'unknown',
                errors=[{'code':'unknown_outcome','message':'Native intake did not return a confirmed outcome; inspect status before retry'}],
                operation_id=args.get('request_id') if isinstance(args,dict) else None)

    async def snapshot_sdk(self,op,args):
        async with self.sdk_read_gate:
            await self.sdk_read_slots.acquire()
        try:
            return await native_worker(self.invoke_snapshot,op,args,interrupt_read=True)
        finally: self.sdk_read_slots.release()
    @staticmethod
    def requires_finalized_intake(op,args):
        # Cross-source links are materialized at finalization, after individual
        # source publications. Absence/coverage answers must not race that
        # boundary, even on a perfectly coherent native transaction snapshot.
        if op in ('neighbors','export_okf','verify'): return True
        if not isinstance(args,dict): return False
        if op=='answer':
            question=args.get('question')
            # Count/list assert project-wide coverage; neighbors assert
            # finalized edges. Exact ID get/resolve assert neither.
            return not isinstance(question,dict) or question.get('kind') not in ('get','resolve')
        if op=='native_working_set': return args.get('include_graph') is True
        if op=='search':
            options=args.get('options')
            return args.get('method')=='graph' or isinstance(options,dict) and bool(options.get('hops'))
        return False
    def receipt(self,id,version):
        nonce=uuid.uuid4().hex
        msg=dump([self.k.authority,id,version,nonce]).encode()
        return nonce+'.'+hmac.new(self.receipt_key,msg,'sha256').hexdigest()
    def valid_receipt(self,id,receipt):
        try:
            nonce,signature=receipt.split('.')
            if len(nonce)!=32 or len(signature)!=64: return False
            version=self.k.get(id)['source']['version']
            msg=dump([self.k.authority,id,version,nonce]).encode()
            return hmac.compare_digest(signature,hmac.new(self.receipt_key,msg,'sha256').hexdigest())
        except (ValueError,KeyError): return False
    def identity(self):
        from shared_service import database_binding
        return {**json.loads(Path(__file__).with_name('implementation.json').read_text()), 'database': self.k.dbpath.name,'database_binding':database_binding(self.k.dbpath)}
    def workspace_authorized(self):
        return self.workspace_local or self.workspace is not None and _workspace_authorized.get()
    def workspace_grant(self,op):
        return self.workspace_authorized() and op in WORKSPACE_OPERATIONS
    def source_authorized(self):
        return self.remote_source_enabled and _remote_source_authorized.get()
    def source_grant(self,op):
        return op in SOURCE_ADMISSION and not self.k.admin and self.source_authorized()
    def request_authority(self,op):
        return {'admin':self.k.admin,
                **({'source_admission':True} if self.source_grant(op) else {}),
                **({'workspace_operation':True} if self.workspace_grant(op) else {})}
    def availability(self,op):
        if op in LOCAL_MANAGEMENT and not self.local_management and not (self.workspace is not None and self.workspace_grant(op)): return {'availability':'blocked','reason':'local installation management or explicitly enabled owner workspace required'}
        if op in ADMIN and not self.k.admin and not self.source_grant(op) and not self.workspace_grant(op): return {'availability':'blocked','reason':'administrative execution context or applicable source admission authorization required'}
        if op in UNSUPPORTED: return {'availability':'unsupported','reason':UNSUPPORTED[op]}
        if self.workspace_grant(op): return {'availability':'supported','reason':'authorized ordinary operation on explicitly selected managed knowledge domain'}
        if self.source_grant(op): return {'availability':'supported','reason':'authorized source admission for explicit remote locators only; no local path or implicit scope'}
        if op=='export_okf': return {'availability':'supported','reason':'source-backed assets; stale evidence reported partial'}
        if op=='import_okf': return {'availability':'supported','reason':'source-backed producer assets only; exact current authoritative source required; no source replacement'}
        return {'availability':'supported'}
    def allowed(self,op): return (op not in LOCAL_MANAGEMENT or self.local_management or (self.workspace is not None and self.workspace_grant(op))) and not (op in ADMIN and not self.k.admin and not self.source_grant(op) and not self.workspace_grant(op))
    def tools(self):
        return [Tool(name=op+'_ladybug',description=TOOL_DESCRIPTIONS.get(op,('Ladybug canonical '+op if op in FIELDS else EXTENSIONS[op][2])),inputSchema=schema(op),outputSchema=output_schema(op),annotations=ToolAnnotations(readOnlyHint=op not in MUTATIONS and op not in {'create_database','register_database','native_retrieval_feedback'},destructiveHint=op.startswith('reset') or op=='rebuild',idempotentHint=op not in MUTATIONS and op!='register_database',openWorldHint=False)) for op in [*FIELDS,*EXTENSIONS] if self.allowed(op)]
    def envelope(self,op,scope, outcome='completed',data=None,errors=None,operation_id=None):
        data = dict(data or {})
        from shared_service import database_binding
        data['database'] = self.k.dbpath.name
        data['database_binding'] = database_binding(self.k.dbpath)
        hint = guidance(op,outcome,data,errors or [])
        if hint: data['skill_guidance'] = hint
        # Only the selected owner's observations belong to this domain.
        if scope==self.project() or op=='native_skill':
            observed=self.metrics.observe(op,outcome,data) if outcome not in ('accepted','running') else None
            if observed: data['retrieval_receipt']=observed
            if op=='status':
                if data.get('status',{}).get('mode')!='summary': data['retrieval_metrics']=self.metrics.snapshot()
                data['deterministic_enrichment']={**data.get('deterministic_enrichment',{}),'last_batch':self.touch1_worker.last,
                                                   # Current skip list, independent of the last batch outcome.
                                                   'blocked':self.touch1_worker.blocked_summary()}
        return {'operation':op,'destination':DEST,'scope':scope,'outcome':outcome,'data':data,'errors':errors or [],'operation_id':operation_id}
    def project(self): return {'project':self.k.authority}
    def check_scope(self,scope):
        if scope['project']!=self.k.authority or 'partition' in scope: raise Fault('invalid_scope','Unknown project or unsupported partition')
    def get(self,id): return self.k.get(id)
    def active(self,id):
        rows=self.k.q('MATCH (n:JItem {id:$i}) RETURN n.active',i=id)
        return bool(rows and rows[0][0])
    def require_active(self,id):
        rec=self.get(id)
        if not self.active(id): raise Fault('version_conflict','Historical record is inactive; authoritative rescan required')
        return rec
    def sources(self,selection,*,allow_dirs=False):
        if selection is None: return None
        out=[]; directories=[]
        for source in selection:
            if source.startswith('file:'):
                u=urlparse(source)
                if u.netloc not in ('','localhost') or u.query or u.fragment: raise Fault('invalid_scope','Invalid local source URI')
                source=unquote(u.path)
            elif remote.is_remote(source):
                key=remote.locator(source)
                if key in out: raise Fault('invalid_input','Duplicate source locator')
                out.append(key); continue
            elif '://' in source: raise Fault('unsupported_adapter','Only local file and approved HTTPS or private Dropbox sources are supported','unsupported')
            try: p=self.k.path(source)
            except ValueError: raise Fault('invalid_scope','Source escapes bound project')
            if p==self.k.root:
                if not allow_dirs: raise Fault('invalid_input','An explicit source cannot select the entire project')
                key='.'
                directories.append(key)
            elif p.is_dir():
                if not allow_dirs: raise Fault('invalid_input','Explicit sources must identify individual files')
                key=self.k.key(p)
                directories.append(key)
            else:
                key=self.k.key(p)
            if key in out: raise Fault('invalid_input','Duplicate source locator')
            out.append(key)
        # An explicit directory and a contained selection would scan the same
        # source twice and inflate the receipt. Reject before publishing.
        if any(d!=key and self.k.scope_match(key,[d]) for d in directories for key in out):
            raise Fault('invalid_input','Overlapping source selections')
        return out
    def active_index(self,keys=None,*,directories=()):
        # Scope/corruption preflight must not deserialize the projections being repaired.
        condition='n.active=true'
        params={}
        if keys is not None and '.' not in keys:
            params['keys']=keys
            clauses=['n.sourceKey IN $keys']
            for i,key in enumerate(directories):
                param='prefix'+str(i)
                clauses.append('n.sourceKey STARTS WITH $'+param)
                params[param]=key+'/'
            condition+=' AND ('+' OR '.join(clauses)+')'
        return dict(self.k.q('MATCH (n:JItem) WHERE '+condition+' RETURN n.id,n.sourceKey',**params))
    def selected(self,ids=None,sources=None):
        keys=self.sources(sources)
        if ids is not None:
            records=[self.require_active(i) for i in ids]
            if keys is not None: records=[r for r in records if r['source']['key'] in keys]
            return records
        return [r for r in self.k.records() if keys is None or r['source']['key'] in keys]
    def request_visible(self,job):
        return bool(job and not (
            job.get('admin') and not self.k.admin or
            job.get('source_admission') and not (self.k.admin or self.source_authorized() or self.workspace_authorized()) or
            job.get('workspace_operation') and not (self.k.admin or self.workspace_authorized())))
    def request_digest(self,op,args):
        # Preserve the existing native authorization-bound digest byte for byte.
        return sha(dump([op,args,self.k.admin]+(['workspace-operation'] if self.workspace_grant(op) else ['remote-source-admission'] if self.source_grant(op) else [])))
    def validation_scope(self,args):
        scope=args.get('scope') if isinstance(args,dict) else None
        return scope if isinstance(scope,dict) and not list(jsonschema.Draft202012Validator(SCOPE).iter_errors(scope)) else None
    def validate_call(self,op,args,scope):
        try: self.k.verify_file_identity()
        except ValueError as error: raise Fault('database_unavailable',str(error)) from error
        if op not in FIELDS and op not in EXTENSIONS: raise Fault('unsupported_operation','Unknown operation','unsupported')
        try: jsonschema.validate(args,schema(op),format_checker=jsonschema.Draft202012Validator.FORMAT_CHECKER)
        except jsonschema.ValidationError as e:
            candidate=args.get('method') if op=='search' else args.get('question',{}).get('method') if op=='answer' and isinstance(args.get('question'),dict) else None
            if isinstance(candidate,str) and candidate not in METHODS:
                raise Fault('unsupported_method','Method is not advertised by this target','unsupported')
            raise Fault('invalid_input',e.message)
        if op not in UNSCOPED: self.check_scope(scope)
        if not self.allowed(op): raise Fault('unauthorized','Administrative execution context or applicable source admission authorization required','blocked')
        if self.source_grant(op) and not self.workspace_grant(op) and (not args.get('sources') or not all(remote.is_remote(s) for s in args['sources'])):
            raise Fault('unauthorized','Source admission authorization requires explicit remote locators','blocked')
        if op in UNSUPPORTED: raise Fault('unsupported_operation',UNSUPPORTED[op],'unsupported')
        if 'confirm' in args and args['confirm'] is not True: raise Fault('confirmation_required','Explicit true confirmation required')
    def fault_envelope(self,op,scope,error,oid=None):
        recovery={'operation_conflict':'choose_distinct_request_id',
                  'unknown_outcome':'reconcile_native_state',
                  'database_busy':'retry_after_owner_available'}.get(error.code)
        data={'recovery':{'action':recovery,'automatic_retry':False}} if recovery else {}
        if error.access is not None: data['access']=error.access
        return self.envelope(op,scope,error.outcome,data,errors=[{'code':error.code,'message':error.message}],operation_id=oid)
    def live_response(self,op,scope,oid,job):
        now=monotonic()
        started=job.get('started_at')
        status={'operation_id':oid,'state':'running' if started is not None else 'queued',
                'outcome':'running','elapsed_ms':round((now-job['queued_at'])*1000),
                'queue_wait_ms':round(((started if started is not None else now)-job['queued_at'])*1000),
                **({'run_elapsed_ms':round((now-started)*1000)} if started is not None else {})}
        return self.envelope(op,scope,'running',{'identity':self.identity(),'status':status,
            'recovery':{'action':'poll_status','automatic_retry':False,'retry_after_ms':250}},operation_id=oid)
    def live_status(self,op,args):
        oid=args.get('operation_id'); scope=args['scope']
        try: self.validate_call(op,args,scope)
        except Fault as error: return self.fault_envelope(op,scope,error)
        with self.live_request_lock:
            job=self.live_requests.get(oid)
            if job is None: return None
            if not self.request_visible(job):
                return self.fault_envelope(op,scope,Fault('invalid_input','Unknown operation ID'))
            return self.live_response(op,scope,oid,job)
    def live_duplicate(self,op,scope,oid,digest):
        # Caller validated its identity, scope and authorization first.
        with self.live_request_lock:
            job=self.live_requests.get(oid)
            if job is None: return None
            if not self.request_visible(job):
                return self.fault_envelope(op,scope,Fault('invalid_input','Unknown operation ID'),oid)
            if job['digest']!=digest:
                return self.fault_envelope(op,scope,Fault('operation_conflict','Request ID was used with different request'),oid)
            return self.live_response(op,scope,oid,job)
    def live_request_running(self,oid,digest):
        with self.live_request_lock:
            job=self.live_requests.get(oid)
            if job and job['digest']==digest and 'started_at' not in job:
                job['started_at']=monotonic()
    async def receipt_read_sdk(self,fn,*args):
        async with self.sdk_read_gate:
            await self.sdk_receipt_slot.acquire()
        try: return await native_worker(fn,*args)
        finally: self.sdk_receipt_slot.release()
    def probe_committed_request(self,op,args,scope,oid,digest):
        """Read the exact native ledger, never execute the requested mutation."""
        try:
            with self._owner_kit.read_snapshot() as reader:
                token=self._request_kit.set(reader)
                try:
                    self.validate_call(op,args,scope)
                    previous=self.request(oid)
                    if previous is None: return None
                    if not self.request_visible(previous):
                        raise Fault('invalid_input','Unknown operation ID')
                    if previous['digest']!=digest:
                        raise Fault('operation_conflict','Request ID was used with different request')
                    if previous.get('result'): return self.replay_request(previous)
                    raise Fault('unknown_outcome','Prior request has no confirmed result; reconcile before retry','unknown')
                finally: self._request_kit.reset(token)
        except Fault as error: return self.fault_envelope(op,scope,error,oid)
        except Exception:
            # Failed receipt read cannot justify starting or replaying a write.
            return self.fault_envelope(op,scope,Fault('unknown_outcome','Native receipt could not be verified; inspect status before retry','unknown'),oid)
    async def explicit_mutation_sdk(self,op,args):
        scope=self.validation_scope(args)
        try: self.validate_call(op,args,scope)
        except Fault as error: return self.fault_envelope(op,scope,error)
        oid=args['request_id']; digest=self.request_digest(op,args)
        # Do not let a mutation shadow a currently issued audit handle.
        if oid in self.status_jobs:
            return self.fault_envelope(op,scope,Fault('operation_conflict','Request ID identifies an existing read-only audit'),oid)
        duplicate=self.live_duplicate(op,scope,oid,digest)
        if duplicate is not None: return duplicate
        previous=await self.receipt_read_sdk(self.probe_committed_request,op,args,scope,oid,digest)
        # Another request may have reserved its job since our snapshot.
        with self.live_request_lock:
            duplicate=self.live_duplicate(op,scope,oid,digest)
            if duplicate is not None: return duplicate
            if previous is not None: return previous
            if len(self.live_requests)>=64:
                return self.fault_envelope(op,scope,Fault('database_busy','Owner has 64 outstanding explicit mutations; wait or poll existing requests','blocked'),oid)
            job={'digest':digest,'queued_at':monotonic(),**self.request_authority(op)}
            self.live_requests[oid]=job
        try:
            # Ordinary execution rechecks the durable ledger at the native
            # intent boundary. Absence in a snapshot never authorizes replay.
            return await self.local_sdk(op,args)
        finally:
            # native_worker shields cancellation until its native work stops.
            with self.live_request_lock:
                if self.live_requests.get(oid) is job: del self.live_requests[oid]
    def request(self,key):
        rows=self.k.q('MATCH (n:JConfig {id:$k}) RETURN n.value',k='mcp:'+key)
        return decode(rows[0][0]) if rows else None
    def put_request(self,key,value):
        with self.k.scan_publish_lock.receipt_write():
            self.k.q('MERGE (n:JConfig {id:$k}) SET n.value=$v',k='mcp:'+key,v=encode(value))
    def confirmed_request(self,key,digest,op,result):
        # Keep retry metadata in Ladybug, not a second copy of accepted intelligence.
        stored=json.loads(dump(result))
        value={'digest':digest,'operation':op,'state':result['outcome'],'result':stored,**self.request_authority(op)}
        if op=='enrich' and result['outcome'] in ('completed','no_op'):
            receipt=stored['data']['receipt']
            value['finding_operation_id']=receipt.pop('finding')['operation_id']
            receipt.pop('evidence')
        self.put_request(key,value)
    def replay_request(self,previous):
        result=previous['result']
        # Earlier release receipts did not include the binding in their
        # envelope. Identity is verified against this already-selected native
        # database on every replay, not inferred from the historical label.
        from shared_service import database_binding
        result['data'].update(database=self.k.dbpath.name,database_binding=database_binding(self.k.dbpath))
        finding_op=previous.get('finding_operation_id')
        if finding_op:
            matches=[e for e in self.k.events() if e['finding']['operation_id']==finding_op]
            if len(matches)!=1:
                raise Fault('unknown_outcome','Accepted finding is not currently recoverable; inspect native state','unknown')
            event=matches[0]; f=event['finding']
            receipt=result['data']['receipt']
            receipt.update(finding=f,evidence=self.k.finding_refs(f))
            if event['id']!=receipt['id']:
                receipt.update(current_id=event['id'],visibility='prior acknowledgement; finding rebound to current identity')
        return result
    def invoke_workspace_local(self,kit,op,args):
        # Exact selected native Kit; no nested routing and no administrator elevation.
        # Temporary idle Kits close after each call. Preserve bounded counters
        # in this existing routing owner, keyed by exact database binding.
        if kit is not self.k:
            from shared_service import database_binding
            binding=(database_binding(kit.dbpath),kit.authority)
            with self.idle_metrics_lock:
                if binding not in self.idle_metrics:
                    self.idle_metrics[binding]=RetrievalMetrics()
                self.idle_metrics.move_to_end(binding)
                if len(self.idle_metrics)>32: self.idle_metrics.popitem(last=False)
                kit.retrieval_metrics=self.idle_metrics[binding]
        local=Seam(kit,workspace_local=True,ranked_pages=self.ranked_pages)
        # Routed status reads the idle domain's persistent background worker
        # (its blocked sources and backoff), not an empty per-call worker.
        worker=self.__dict__.get('touch1_idle_workers',{}).get(kit.dbpath.stem)
        if worker is not None and kit is not self.k: local.touch1_worker=worker
        return local.invoke(op,args)
    def routed_scope(self,op,args):
        if self.workspace is not None and self.workspace_authorized() and op in FIELDS.keys()|EXTENSIONS.keys() and op not in UNSCOPED and self.allowed(op):
            scope=args.get('scope') if isinstance(args,dict) else None
            if isinstance(scope,dict) and set(scope)=={'project'} and isinstance(scope.get('project'),str) and scope['project']!=self.k.authority:
                # Validate before touching another owner; invalid calls stay local.
                if not list(jsonschema.Draft202012Validator(schema(op)).iter_errors(args)):
                    return scope
        return None
    async def wait_status_jobs(self):
        # Do not close the native Kit while a detached read-only audit owns it.
        jobs=[*self.status_jobs.values(),*self.search_jobs.values()]
        if jobs:
            await asyncio.gather(*(job['task'] for job in jobs),return_exceptions=True)

    def audit_response(self,job):
        scope=job['scope']; oid=job['id']; task=job['task']
        if task.done():
            # Preserve the selected owner's exact identity and any downstream
            # operation ID (a routed shared owner may itself be auditing).
            result=task.result()
            if result.get('operation_id') is not None: return result
            return {**result,'operation_id':oid}
        identity={**self.identity(),**job['binding']}
        result=self.envelope('status',scope,'running',data={'identity':identity,
            'status':{'state':'running','operation_id':oid,'outcome':'running',
                      'health':'unknown','freshness':{'state':'checking'}}},operation_id=oid)
        result['data'].update(job['binding'])
        return result

    async def status_sdk(self,args,route):
        from anyio import to_thread
        from shared_service import database_binding
        scope=args['scope']; oid=args.get('operation_id')
        if args.get('mode')=='summary' and not oid: return None
        if oid:
            job=self.status_jobs.get(oid)
            if job is not None and job['scope']==scope:
                return self.audit_response(job)
            # Route remote polls normally. Native ledger lookup must precede
            # interpreting the historical audit prefix: old clients could
            # use arbitrary TEXT for a mutation ID.
            return None
        for job in self.status_jobs.values():
            if job['scope']==scope and not job['task'].done(): return self.audit_response(job)
        # Verify an explicitly routed database before publishing its job ID.
        if route is not None:
            from workspace import WorkspaceError
            try: path=await to_thread.run_sync(self.workspace.path_for_project,scope['project'])
            except WorkspaceError:
                return await to_thread.run_sync(self.invoke,'status',args)
        else: path=self.k.dbpath
        # At most eight retained job results, and at most one active per scope.
        # Do not evict running jobs; a new request after completion is fresh.
        for key in list(self.status_jobs):
            if len(self.status_jobs)<8: break
            if self.status_jobs[key]['task'].done(): del self.status_jobs[key]
        if len(self.status_jobs)>=8:
            result=self.envelope('status',scope,'blocked',errors=[{'code':'database_busy','message':'Owner is already processing status audits; poll an existing operation'}])
            result['data'].update(database=path.name,database_binding=database_binding(path)); return result
        for job in self.status_jobs.values():
            if job['scope']==scope and not job['task'].done(): return self.audit_response(job)
        oid='status-audit-'+uuid.uuid4().hex
        async def run():
            if route is not None:
                from workspace import WorkspaceError
                try:
                    return await to_thread.run_sync(self.workspace.invoke,path,'status',args,self.invoke_workspace_local)
                except WorkspaceError as error:
                    result=self.envelope('status',scope,error.outcome,errors=[{'code':error.code,'message':str(error)}])
                except Exception:
                    result=self.envelope('status',scope,'failed',errors=[{'code':'native_failure','message':'Native status audit failed'}])
                result['data'].update(database=path.name,database_binding=database_binding(path)); return result
            async with self.sdk_anchor_lock:
                return await native_worker(self.invoke,'status',args)
        task=asyncio.create_task(run())
        job={'id':oid,'scope':scope,'binding':{'database':path.name,'database_binding':database_binding(path)},'task':task}
        self.status_jobs[oid]=job
        # Small audits retain their ordinary synchronous result. Large audits
        # acknowledge while the worker runs; no transport timeout is extended.
        await asyncio.wait({task},timeout=1.0)
        return self.audit_response(job)

    def search_job_response(self,job):
        task=job['task']
        if task.done():
            result=task.result()
            # Preserve a downstream active owner's own continuation.
            return result if result.get('operation_id') is not None else {**result,'operation_id':job['id']}
        data={'results':[],'pagination':{'state':'running','next_cursor':job['id'],
            'has_more':True,'retry_after_seconds':2,'instruction':'Poll the same query, method and options with options.cursor; do not restart.'}}
        result=self.envelope('search',job['scope'],'running',data=data,operation_id=job['id'])
        result['data'].update(job['binding'])
        return result

    @staticmethod
    def background_search(args):
        """Searches that read originals across sources get the existing bounded
        job/poll continuation instead of blocking until transport timeout:
        ranked, and hybrid whose effective methods include ranked. Candidate
        verification reads no originals and stays synchronous."""
        method=args.get('method'); options=args.get('options') or {}
        if method=='ranked': return True
        if method!='hybrid' or not isinstance(options,dict) or options.get('verification')=='candidate': return False
        methods=options.get('methods',DEFAULT_HYBRID_METHODS)
        return isinstance(methods,(list,tuple)) and 'ranked' in methods
    async def search_sdk(self,args,route):
        from anyio import to_thread
        from shared_service import database_binding
        scope=args['scope']; options=args.get('options',{}); cursor=options.get('cursor')
        request={**args,'options':{k:v for k,v in options.items() if k!='cursor'}}
        for key,job in list(self.search_jobs.items()):
            if job['task'].done() and job['finished_at'] is not None and monotonic()-job['finished_at']>TTL_SECONDS:
                del self.search_jobs[key]
        if cursor:
            job=self.search_jobs.get(cursor)
            if job is not None:
                if job['request']!=request:
                    return self.envelope('search',scope,'failed',errors=[{'code':'retrieval_cursor_scope_mismatch','message':'Poll the identical search, scope and options.'}])
                return self.search_job_response(job)
            # Route an unknown handle to its actual selected owner. A local
            # expired handle or page cursor never starts another search.
            return None
        for job in self.search_jobs.values():
            if job['request']==request and not job['task'].done(): return self.search_job_response(job)
        for key in list(self.search_jobs):
            if len(self.search_jobs)<4: break
            if self.search_jobs[key]['task'].done(): del self.search_jobs[key]
        if route is not None:
            from workspace import WorkspaceError
            try: path=await to_thread.run_sync(self.workspace.path_for_project,scope['project'])
            except WorkspaceError: return await to_thread.run_sync(self.invoke,'search',args)
        else: path=self.k.dbpath
        # Recheck after route selection yielded to another request.
        for job in self.search_jobs.values():
            if job['request']==request and not job['task'].done(): return self.search_job_response(job)
        if len(self.search_jobs)>=4:
            result=self.envelope('search',scope,'blocked',errors=[{'code':'database_busy','message':'Ranked retrieval jobs are at capacity; poll an existing cursor.'}])
            result['data'].update(database=path.name,database_binding=database_binding(path))
            return result
        oid=('ranked-search-' if args.get('method')=='ranked' else 'hybrid-search-')+uuid.uuid4().hex
        job={'id':oid,'scope':scope,'request':request,'binding':{'database':path.name,'database_binding':database_binding(path)},'finished_at':None}
        async def run():
            try:
                if route is not None:
                    from workspace import WorkspaceError
                    try:
                        return await to_thread.run_sync(self.workspace.invoke,path,'search',args,self.invoke_workspace_local)
                    except WorkspaceError as error:
                        result=self.envelope('search',scope,error.outcome,errors=[{'code':error.code,'message':str(error)}])
                    except Exception:
                        result=self.envelope('search',scope,'failed',errors=[{'code':'native_failure','message':'Native ranked search failed'}])
                    result['data'].update(job['binding'])
                    return result
                # Same publication gate local_sdk applies: hybrid graph hops
                # must not read cross-source links before scan finalization.
                if self.requires_finalized_intake('search',args):
                    async with self.sdk_publication_gate:
                        return await self.snapshot_sdk('search',args)
                return await self.snapshot_sdk('search',args)
            finally: job['finished_at']=monotonic()
        job['task']=asyncio.create_task(run()); self.search_jobs[oid]=job
        await asyncio.wait({job['task']},timeout=1.0)
        # Preserve normal immediate results for fast search and the same
        # immutable completed envelope (receipt included) for slow polls.
        return self.search_job_response(job)

    async def invoke_sdk(self,op,args):
        from anyio import to_thread
        # Reciprocal owner/catalog calls must never block the MCP event loop.
        # Long operations on this owner must not block its HTTP readiness or
        # immutable identity/capability probes. Use the same locked worker
        # boundary already used by scheduled native maintenance.
        # AnyIO's default cancellation behavior waits for the worker to finish
        # rather than permitting a concurrent anchor mutation after disconnect.
        route=self.routed_scope(op,args)
        if op=='status' and isinstance(args,dict) and not list(jsonschema.Draft202012Validator(schema(op)).iter_errors(args)) and (route is not None or args['scope']==self.project()):
            if route is None and args.get('operation_id'):
                result=self.live_status(op,args)
                if result is not None: return result
            result=await self.status_sdk(args,route)
            if result is not None: return result
        if op=='search' and isinstance(args,dict) and self.background_search(args) and not list(jsonschema.Draft202012Validator(schema(op)).iter_errors(args)) and (route is not None or args['scope']==self.project()):
            result=await self.search_sdk(args,route)
            if result is not None: return result
        if route is not None:
            result=await to_thread.run_sync(self.invoke,op,args)
            if op in TOUCH1_INTAKE and result['outcome'] in ('completed','partial','no_op'):
                self.touch1_wake.set()
            return result
        if op=='list_projects' and self.workspace is not None and self.workspace_authorized():
            # Owner-authorized workspace discovery uses the existing native
            # inventory. Ordinary bound-owner handshakes remain local.
            return await to_thread.run_sync(self._invoke,op,args)
        if op in ('capabilities','list_projects'):
            # Owner handshake reads immutable identity/capability metadata and
            # does not access the native connection or mutable retrieval caches.
            return self._invoke(op,args)
        if op=='list_databases' and self.workspace is not None and self.workspace_authorized():
            return await to_thread.run_sync(self._invoke,op,args)
        if op in MUTATIONS and isinstance(args,dict) and 'request_id' in args and (op!='maintain' or args.get('apply',False)):
            return await self.explicit_mutation_sdk(op,args)
        return await self.local_sdk(op,args)
    async def local_sdk(self,op,args):
        if op=='status' and isinstance(args,dict) and args.get('operation_id'):
            return await self.receipt_read_sdk(self.invoke_snapshot,op,args)
        if op in SNAPSHOT_READS:
            if self.requires_finalized_intake(op,args):
                async with self.sdk_publication_gate:
                    return await self.snapshot_sdk(op,args)
            return await self.snapshot_sdk(op,args)
        keys=self.explicit_intake_keys(op,args)
        if keys is not None:
            async with self.sdk_anchor_lock.shared(keys), self.sdk_publication_gate.shared():
                result=await native_worker(self.invoke_intake,op,args,keys)
            if result['outcome'] in ('completed','partial','no_op'):
                self.touch1_wake.set()
            return result
        async with self.sdk_anchor_lock:
            if op=='scan':
                # A broad scan spans native source publication and cross-source link
                # finalization. Completeness-sensitive readers wait here, not
                # behind unrelated full audits or other read-only work.
                async with self.sdk_publication_gate:
                    result=await native_worker(self.invoke,op,args)
            elif op=='status' or op=='maintain' and isinstance(args,dict) and not args.get('apply',False):
                result=await native_worker(self.invoke,op,args)
            elif op=='maintain':
                result=await native_worker(self.invoke_maintain,args)
            else:
                async with self.exclusive_reads():
                    result=await native_worker(self.invoke,op,args)
        if op in TOUCH1_INTAKE and result['outcome'] in ('completed','partial','no_op'):
            self.touch1_wake.set()
        return result
    def invoke(self,op,args):
        scope=self.routed_scope(op,args)
        if scope is not None:
            from workspace import WorkspaceError
            from shared_service import database_binding
            selected=(None,None)
            try:
                path=self.workspace.path_for_project(scope['project'])
                selected=(path.name,database_binding(path))
                return self.workspace.invoke(path,op,args,self.invoke_workspace_local)
            except WorkspaceError as e:
                result=self.envelope(op,scope,e.outcome,errors=[{'code':e.code,'message':str(e)}],operation_id=getattr(e,'operation_id',None))
                result['data'].update(database=selected[0],database_binding=selected[1])
                return result
        self.k.remote_cache.clear(); self.k.remote_observation_cache.clear(); self.k.remote_fetches=0; self.k.remote_fetch_budget=None
        try: return self._invoke(op,args)
        finally: self.k.remote_cache.clear(); self.k.remote_observation_cache.clear(); self.k.remote_fetch_budget=None
    @profile_operation
    def _invoke(self,op,args):
        scope=self.validation_scope(args)
        opid=None; intent=False
        try:
            self.validate_call(op,args,scope)
            if op=='status': opid=args.get('operation_id')
            if getattr(self.k,'intake_source_keys',None) is not None:
                try: selections=self.sources(args['sources'])
                except (Fault,ValueError,PermissionError):
                    raise Fault('source_changed','Explicit source identity changed while queued; retry using the intended exact source') from None
                self.check_intake_keys(selections)
            mutation=op in MUTATIONS and (op!='maintain' or args.get('apply',False))
            if mutation:
                opid=args.get('request_id') or uuid.uuid4().hex
                # Preserve prior request IDs; remote source grants are distinct
                # from consumer and local administrative execution contexts.
                digest=self.request_digest(op,args)
                # Serialize the same exact operation identity, not independent receipts.
                with self.k.request_locks[int(sha(opid)[:8],16)%len(self.k.request_locks)]:
                    previous=self.request(opid)
                    if previous:
                        if not self.request_visible(previous):
                            raise Fault('invalid_input','Unknown operation ID')
                        if previous['digest']!=digest: raise Fault('operation_conflict','Request ID was used with different request')
                        if previous.get('result'): return self.replay_request(previous)
                        raise Fault('unknown_outcome','Prior request has no confirmed result; reconcile before retry','unknown')
                    self.put_request(opid,{'digest':digest,'operation':op,'state':'pending',**self.request_authority(op)})
                    intent=True
                self.live_request_running(opid,digest)
            outcome,data=self.execute(op,args,opid)
            errors=[]
            if outcome=='partial' and op!='answer':
                receipt=data.get('receipt',{})
                if receipt.get('unresolved_findings'):
                    errors.append({'code':'version_conflict','message':'Retained findings could not all be verified against current evidence'})
                if receipt.get('prune_blocked_sources'):
                    errors.append({'code':'native_failure','message':'Obsolete native projections could not be fully pruned; inspect receipt'})
                if receipt.get('failures') or data.get('failures'):
                    failures=receipt.get('failures',[]) or data.get('failures',[])
                    codes={r.get('error','').split(':',1)[0] for r in failures if isinstance(r,dict) and isinstance(r.get('error'),str)}
                    known_source_failures=codes & SOURCE_FAILURES
                    for code in sorted(known_source_failures):
                        errors.append({'code':code,'message':'Source operation could not be completed; inspect per-item failures'})
                    if not known_source_failures or codes-known_source_failures:
                        errors.append({'code':'incomplete_native_payload' if op in ('scan','rescan','reset_knowledge','rebuild') else 'native_failure','message':'Operation completed partially; inspect per-item failures'})

            result=self.envelope(op,scope,outcome,data,errors,operation_id=opid)
            if intent: self.confirmed_request(opid,digest,op,result)
            return result
        except Fault as e:
            result=self.fault_envelope(op,scope,e,opid)
            if intent:
                try: self.put_request(opid,{'digest':digest,'operation':op,'state':e.outcome,'result':result,**self.request_authority(op)})
                except Exception: return self.fault_envelope(op,scope,Fault('unknown_outcome','Native terminal receipt could not be confirmed; inspect status before retry','unknown'),opid)
            return result
        except (ValueError,PermissionError) as e:
            code=str(e)
            known={'unknown_id','source_inaccessible','source_changed','unresolved_location','corrupt_record','unqualified_relation','version_conflict','duplicate_conflict','frozen','unsupported_method','incomplete_native_payload','universal_extractor_unavailable','retrieval_cursor_expired','retrieval_cursor_scope_mismatch','retrieval_snapshot_changed','retrieval_page_item_too_large'} | SOURCE_FAILURES
            code='invalid_identity' if code=='unknown_id' else 'operation_conflict' if code=='duplicate_conflict' else code if code in known else ('unauthorized' if isinstance(e,PermissionError) else 'invalid_input')
            if intent and str(e) not in known and not isinstance(e,PermissionError):
                return self.fault_envelope(op,scope,Fault('unknown_outcome','Native operation did not return a confirmed outcome; inspect status before retry','unknown'),opid)
            result=self.envelope(op,scope,'failed',errors=[{'code':code,'message':str(e)}],operation_id=opid)
            if intent:
                try: self.put_request(opid,{'digest':digest,'operation':op,'state':'failed','result':result,**self.request_authority(op)})
                except Exception: return self.fault_envelope(op,scope,Fault('unknown_outcome','Native terminal receipt could not be confirmed; inspect status before retry','unknown'),opid)
            return result
        except NativeQueryTimeout:
            # Even receipt publication may have been committed before a native
            # interruption. Preserve the stable operation ID and never replay.
            uncertain = opid is not None
            return self.envelope(op,scope,'unknown' if uncertain else 'failed',errors=[
                {'code':'unknown_outcome' if uncertain else 'native_query_timeout',
                 'message':'Native query exceeded its cooperative deadline; inspect operation status before any retry' if uncertain else
                           'Native query exceeded its cooperative deadline; narrow the read or retry after inspecting status'}],operation_id=opid)
        except NativeQueryCancelled:
            # Only a read-scoped worker requests cancellation; never write
            # an artificial failure receipt for a dispatched mutation.
            return self.envelope(op,scope,'unknown' if opid is not None else 'failed',errors=[
                {'code':'unknown_outcome' if opid is not None else 'native_query_cancelled',
                 'message':'Native query cancelled; inspect status before attempting another mutation' if opid is not None else
                           'Native read cancelled'}],operation_id=opid)
        except Exception as error:
            # A native exception after intent may have committed effects. No automatic retry.
            # Diagnose without masking: fixed phase name, exception class and
            # category only. Exception text may echo provider/request detail,
            # so it is neither returned nor logged.
            from jitk_ladybug import failure_category
            failure={'phase':getattr(error,'jitk_phase',None) or 'unclassified','exception':type(error).__name__,
                     'category':failure_category(error)}
            if failure['category']=='native_buffer_pool_exhausted':
                failure['configured_buffer_pool_bytes']=getattr(self.k,'buffer_pool_bytes',None)
                failure['query_sha256']=getattr(error,'jitk_query_sha256',None)
            import logging
            logging.getLogger(__name__).warning('JITK native operation failed: operation=%s phase=%s exception=%s category=%s',
                                                op,failure['phase'],failure['exception'],failure['category'])
            if failure['category']=='native_buffer_pool_exhausted':
                logging.getLogger(__name__).warning('JITK native allocation: configured_buffer_pool_bytes=%s query_sha256=%s',failure['configured_buffer_pool_bytes'],failure['query_sha256'])
            result=self.fault_envelope(op,scope,Fault('unknown_outcome' if intent else 'native_failure',
                f"Native operation failed during {failure['phase']} ({failure['category']}); inspect status and reconcile before retry",
                'unknown' if intent else 'failed'),opid)
            result['data']['failure']=failure
            return result
    def validate_external(self,events,existing):
        refs=arr(obj({'id':ID,'qualification':TEXT,'quote':TEXT},['id','qualification','quote']))
        delta_props={key:FIELDS['enrich'][0]['delta']['properties'][key] for key in ('facts','relationships','investigation')}
        version={'type':'string','pattern':'^sha256:[a-f0-9]{64}$'}
        optional_hash={'anyOf':[{'type':'string','pattern':'^[a-f0-9]{64}$'},{'type':'null'}]}
        optional_offset={'type':['integer','null'],'minimum':0}
        anchor=obj({'source':TEXT,'kind':TEXT,'hash':optional_hash,'start':optional_offset,
                    'end':optional_offset,'context':optional_hash},['source','kind','hash','start','end','context'])
        history={'type':'array','items':obj({'id':ID,'version':version,'anchor':anchor,
            'evidence':arr(obj({'id':ID,'version':{'anyOf':[version,{'type':'null'}]},'anchor':anchor},['id','version']))},['id','version','evidence'])}
        finding=obj({'evidence_quote':TEXT,'category':{'enum':['discovery','critical_insight','investigation']},'explanation':TEXT,'evidence_id':ID,'operation_id':TEXT,'qualification':TEXT,'actor':TEXT,'evidence_refs':refs,'structured_delta':obj(delta_props),'binding_history':history},['evidence_quote','category','explanation','evidence_id','operation_id','qualification','actor'])
        spec=obj({'id':ID,'version':version,'finding':finding},['id','version','finding'])
        known={e['finding']['operation_id']:e for e in existing}; out=[]
        for event in events:
            try: jsonschema.validate(event,spec)
            except jsonschema.ValidationError as e: raise Fault('invalid_input','Invalid durable discovery: '+e.message)
            f=event['finding']; op=f['operation_id']; refs=self.k.finding_refs(f)
            if refs[0]!={'id':f['evidence_id'],'qualification':f['qualification'],'quote':f['evidence_quote']}:
                raise Fault('invalid_input','Primary evidence and reference list disagree')
            if any(rel['subject']!=event['id'] or rel['target'] not in {e['id'] for e in refs} for rel in f.get('structured_delta',{}).get('relationships',[])):
                raise Fault('unqualified_relation','Durable relationship lacks qualified target evidence')
            if op in known and known[op]!=event: raise Fault('operation_conflict','Conflicting durable discovery operation ID')
            if op not in known: known[op]=event; out.append(event)
            elif event not in out: out.append(event)
        return out
    def import_assets(self,assets):
        """Source-backed OKF import; no source creation, conversion or shadow store.
        Verify the full portable assets and current actual parser output before
        entering the same native emitter/KP writer boundary as normal admission.
        """
        k=self.k; groups={}; wanted={}; bases={}; events=[]; pending=[]
        for asset in assets:
            try:
                r=k.validate_okf_asset(asset)
                if set(r)!= {'schema','id','source','kind','unit_key','normalization','location','relations','proximity','values','native','evidence','lifecycle','findings','evolution'}:
                    raise ValueError('unmapped fields')
                b=asset['bundle']; raw=base64.b64decode(b['files'][b['source_asset']],validate=True)
                obs=asset['native_payload']
                key=r['source']['key']; version=r['source']['version']; id=r['id']
                if id in wanted: raise ValueError('duplicate asset identity')
            except Exception as e:
                raise Fault('corrupt_record','Malformed or inconsistent OKF asset: '+type(e).__name__)
            if r['source']['authority']!=k.authority:
                raise Fault('invalid_scope','Asset authority differs from bound project')
            try: source=k.path(key)
            except ValueError: raise Fault('invalid_scope','Asset source escapes bound project')
            if k.key(source)!=key: raise Fault('invalid_scope','Asset source key is not canonical')
            try: current=source.read_bytes()
            except OSError: raise Fault('source_inaccessible','Authoritative source must already exist: '+key)
            if current!=raw: raise Fault('source_changed','Asset bytes do not match current authoritative source: '+key)
            if key not in groups:
                actual=parse(current,key)
                if actual.get('completion')!='complete' or obs.get('completion')!='complete':
                    raise Fault('incomplete_native_payload','Native observation is incomplete: '+key)
                # Process-local Tree-sitter IDs are intentionally excluded from
                # reparse comparisons only; the original asset IDs are preserved
                # exactly by the existing emitter and writer.
                if stable_observation(actual)!=stable_observation(obs):
                    raise Fault('corrupt_record','Asset native observation differs from actual extractor output: '+key)
                records=k.make_records(key,current,obs)
                groups[key]=(identity(k.authority,key,version,'native','source'),key,version,obs,current)
                bases.update({item['id']:item for item in records})
            elif groups[key][3]!=obs:
                raise Fault('operation_conflict','Conflicting exact native observations for one source: '+key)
            base=bases.get(id)
            if base is None or any(r[field]!=base[field] for field in ('schema','id','source','kind','unit_key','normalization','location','values','native','evidence')):
                raise Fault('corrupt_record','Asset logical record does not match native writer mapping: '+id)
            try:
                touch=r['lifecycle']['touch']
                if type(touch) is not int or not 0<=touch<=3 or not isinstance(r['findings'],list) or not isinstance(r['relations'],list):
                    raise ValueError('invalid lifecycle or access')
                if touch<2 and r['findings'] or len(r['findings'])>max(0,touch-1):
                    raise ValueError('invalid accepted touch state')
                if any(f.get('status')=='unresolved' for f in r['findings']):
                    raise ValueError('unresolved finding')
                author=sha(dump({'kind':r['kind'],'values':r['values'],'native':stable_unit(r['native']['value'])}))
                machine=sha(dump(r['findings']))
                if r['evolution']!={'profile':'ladybug-logical-v1','author_sha256':author,'machine_sha256':machine,'logical_sha256':sha(dump([author,machine]))}:
                    raise ValueError('logical hashes disagree')
                text=k.search_text(r); v=vector(text)
                proximity={'status':'unknown'} if touch==0 else {'status':'known' if v else 'unknown','space':SPACE,
                    'dimensions':512,'encoder':'sha256 signed counts; Unicode casefold word runs; L2; float32 storage',
                    'input_sha256':sha(text),'vector':v}
                if r['proximity']!=proximity: raise ValueError('derived proximity disagrees')
                if any(e not in r['relations'] for e in base['relations']) or any(e['subject']!=id or e['origin'] not in ('native-parser','deterministic-enrichment','accepted-discovery') for e in r['relations']):
                    raise ValueError('invalid relations')
            except (ValueError,KeyError,TypeError,AttributeError):
                raise Fault('corrupt_record','Asset derived fields or lifecycle disagree with target contract: '+id)
            wanted[id]=r
            events.extend({'id':id,'version':version,'finding':f} for f in r['findings'])
        existing_events=k.events()
        events=self.validate_external(events,existing_events)
        # Verify evidence and dependencies against supplied native writer records OR
        # already-admitted current native records, never an invented external source.
        for event in events:
            f=event['finding']
            if f['explanation'].rstrip().endswith('?'):
                raise Fault('unqualified_relation','Unqualified accepted finding')
            for ref in k.finding_refs(f):
                item=bases.get(ref['id'])
                if item:
                    span=item['location']['span']; raw=groups[item['source']['key']][4]
                    text=raw[span[0]:span[1]].decode('utf-8',errors='replace') if span else ''
                else:
                    try: out=k.resolve(ref['id'])
                    except ValueError: out={'status':'unknown'}
                    text=out.get('text','') if out['status']=='exact' and self.active(ref['id']) else ''
                if not ref['quote'] or ref['quote'] not in text:
                    raise Fault('unqualified_relation','Accepted evidence is missing or not current: '+ref['id'])
        # Validate the exact supported relation candidates *before* admission.
        # Reuse the normal writer/enricher's own pure generators, never trust
        # an artifact-supplied predicate, target or qualification by itself.
        def current_root(key):
            if key in groups:
                return identity(k.authority,key,groups[key][2],'source','source')
            receipts=k.q('MATCH (n:JReceipt {sourceKey:$k}) RETURN n.version',k=key)
            if not receipts: return None
            version=receipts[0][0]
            try: actual='sha256:'+sha(k.path(key).read_bytes())
            except (ValueError,OSError): return None
            candidate=identity(k.authority,key,version,'source','source')
            return candidate if actual==version and self.active(candidate) else None
        def reference_version(id):
            if id in bases: return bases[id]['source']['version']
            return self.require_active(id)['source']['version']
        for id,r in wanted.items():
            expected=list(bases[id]['relations'])
            _,observed=k.observed_link(r,current_root)
            if observed: expected.append(observed)
            group=k.deterministic_group_edge(r,obs=groups[r['source']['key']][3])
            if group and (r['lifecycle']['touch']==1 or r['lifecycle']['touch']>1 and group in r['relations']):
                expected.append(group)
            for finding in r['findings']:
                expected.extend(k.finding_edges(id,r['source']['version'],finding,reference_version))
            if Counter(map(dump,expected))!=Counter(map(dump,r['relations'])):
                raise Fault('corrupt_record','Asset relations differ from verified native/evidence-backed candidates: '+id)
        for id,r in wanted.items():
            for edge in r['relations']:
                target=edge['target']
                if target not in bases:
                    try: target_rec=self.require_active(target)
                    except (ValueError,Fault): raise Fault('version_conflict','Relationship dependency must be admitted or included: '+target)
                    if 'sha256:'+sha(k.path(target_rec['source']['key']).read_bytes())!=target_rec['source']['version']:
                        raise Fault('source_changed','Relationship dependency is stale: '+target)
        # Existing source records are not rewritten on import; differing state is
        # an explicit conflict. A fresh source follows normal native admission.
        for key,p in groups.items():
            native_id,_,version,obs,_=p
            current_ids=self.active_index([key])
            receipt=k.q('MATCH (r:JReceipt {sourceKey:$k}) RETURN r.version,r.count',k=key)
            if current_ids or receipt:
                if receipt!=[[version,len(current_ids)]] or not current_ids or k.read_observation(native_id)!=obs:
                    raise Fault('operation_conflict','Existing source differs from exact imported observation: '+key)
                for id,r in wanted.items():
                    if r['source']['key']==key and (id not in current_ids or k.get(id)!=r):
                        raise Fault('operation_conflict','Existing logical record differs; import will not overwrite it: '+id)
                continue
            if k.q('MATCH (n:JItem) WHERE n.sourceKey=$key RETURN count(n)',key=key)[0][0]:
                raise Fault('operation_conflict','Historical native records require explicit knowledge reconciliation: '+key)
            pending.append(p)
        results=[]; batch=[]; byte_count=0
        for p in pending:
            size=len(p[4])
            if batch and (len(batch)>=16 or byte_count+size>2*1024*1024):
                results.extend(k.admit_pending(batch)); batch=[]; byte_count=0
            batch.append(p); byte_count+=size
        if batch: results.extend(k.admit_pending(batch))
        if pending: k.finalize_scan(results)
        failures=[row for row in results if row['status']=='failed']
        new_keys={p[1] for p in pending}
        if not failures:
            for id,r in wanted.items():
                if r['source']['key'] in new_keys and (r['lifecycle']['touch']==1 or any(e['origin']=='deterministic-enrichment' for e in r['relations'])):
                    response=k.enrich_deterministic(id)
                    if response['status'] not in ('complete','unchanged'): failures.append({'id':id,'error':'deterministic access unresolved'})
            known={e['finding']['operation_id'] for e in existing_events}
            with k.tx():
                for event in events:
                    if event['finding']['operation_id'] not in known: k.retain_finding(event)
            reconciliation=k.reconcile_lifecycle({},events,list(groups),results)
        else: reconciliation={'unresolved_findings':[e['finding']['operation_id'] for e in events]}
        unresolved=reconciliation['unresolved_findings']
        checks=[]
        for id,r in wanted.items():
            try:
                actual=k.get(id)
                preservation=actual==r
                native=k.native_observation(id)==groups[r['source']['key']][3]
                issues=k.verify_record(id)
            except (ValueError,KeyError,TypeError,AttributeError):
                preservation=native=False; issues=['incomplete_native_payload']
            checks.append({'id':id,'logical_record_preserved':preservation,'native_preserved':native,'issues':issues})
            if not preservation or not native or issues: failures.append({'id':id,'error':'literal preservation verification failed'})
        return ('partial' if failures or unresolved else 'completed' if pending else 'no_op'),{'receipt':{
            'identities':sorted(wanted),'admitted':len(wanted)-len({x.get('id') for x in failures if x.get('id') in wanted}),
            'native_source_records_admitted':sum(row.get('count',0) for row in results if row['status']=='admitted'),
            'preservation_checks':checks,'conflicts':[],'failures':failures,'unresolved_findings':unresolved,
            'retained_sources':True}}
    def execute(self,op,a,oid):
        k=self.k; done='completed'; no='no_op'
        if op=='guide':
            from operation_guidance import guide
            return done,{'guidance':guide(self,a['intent'],a.get('target'))}
        if op=='native_skill': return done,{'skills':skill_bundle(a['name'])}
        if op=='native_retrieval_feedback':
            try: changed=self.metrics.report(a['event_id'],a['outcome'])
            except ValueError as error: raise Fault(str(error),'Feedback requires an actual recent receipt from this owner and a non-conflicting outcome')
            return (done if changed else no),{'receipt':{'event_id':a['event_id'],'outcome':a['outcome']}}
        if op=='capabilities':
            from proximity_candidates import profile_descriptors
            return done,{'identity':self.identity(),'native_query_policy':native_query_policy(),'workspace':{'enabled':bool(self.workspace is not None and self.workspace_authorized()),'selection':'explicit scope.project; no implicit federation'},'deterministic_enrichment':{'trigger':'automatic independent hosted owner worker after acknowledged intake and on restart','scope':'all admitted active pending KPs in exact owned scope; verified no-ops and prior touches skipped; reset deferrals preserved','batch_size':256,'llm_calls':0,'access':'native groups, useful bounded lexical entry points; no forced vector per item','status':'status_ladybug.data.deterministic_enrichment'},'status_audit':{'summary':'status_ladybug mode:summary reads native size, free space, record and touch counts without source verification or writes','mode':'fresh read-only maintenance verification','slow_response':'running with operation_id; poll the same explicit scope using the returned ID','retention':'bounded owner-process jobs; no cached health substitute'},'mutation_receipts':{'request_id':'Supply a stable explicit ID for progress and safe identical retry. Committed identical retry returns its original native receipt; a live identical retry returns running with the same operation ID.','status':'status_ladybug with the same scope and operation_id returns queued/running elapsed and queue time, or authoritative terminal state. Unknown pending after restart requires reconciliation, not retry.','limits':{'owner_live_explicit_requests':64,'receipt_read_slots':1},'visibility':'Exact native owner and authorized scope; live progress is transient, not a durable queue or knowledge. Exclusive lifecycle operations may defer receipt reads.'},'operations':{n:self.availability(n) for n in FIELDS},'extensions':[{'name':n+'_ladybug','inputSchema':schema(n),'outputSchema':output_schema(n),'purpose':TOOL_DESCRIPTIONS.get(n,v[2]),'effects':'local state change' if n in {'create_database','register_database'} else 'owner-local operational counter' if n=='native_retrieval_feedback' else 'read-only','availability':self.availability(n)['availability']} for n,v in EXTENSIONS.items() if self.allowed(n)],'methods':list(METHODS),'method_guidance':SUGGESTIONS,'skills':skill_manifest(),'skill_discovery':skill_discovery(),'retrieval_metrics':{'status':'status_ladybug.data.retrieval_metrics','feedback':'native_retrieval_feedback_ladybug; report once per actual receipt after using the result','scope':'owner-local, bounded, not stored as knowledge; unreported is unknown'},'skill_resonance':{'mechanism':'existing explicit evidence reinforcement with manifest resonance_cue; use only after successful source-backed resolution and useful guidance; not a skill effectiveness score','activation':'resonance_activate with the same cue; no implicit feedback'},'remote_sources':{'modes':list(remote.MODES),'default':remote.default_mode(),'locator':'explicit HTTPS URL or dropbox://file/id:<id>/<rev>/<encoded-name>; public HTTPS without per-host provisioning; actual destination validated; protected resources separately authorized; no redirects; content digest pinned','source_admission':{'authorized':bool(k.admin or self.source_authorized() or self.workspace_authorized()),'remote_scope':'ordinary owner workspace operations on explicit selected project' if self.workspace_authorized() else 'explicit remote locators only; legacy separate database-bound bearer grant for shared HTTP'},'private_provider':'Dropbox reference mode only: explicit provider-authorized account scope or specified file IDs; read-only download of exact provider revision and content hash; credentials configured separately for this database','source_access':{'boundary':'authorized original read before parser in the selected owner process','configured_readers':bool(os.environ.get('JITK_LADYBUG_SOURCE_READERS')),'github':'owner-approved exact commit-pinned raw GitHub locators may reuse installed gh after an HTTP access denial; availability checked on read','failure':'source_inaccessible with safe known access reason and action for admission and exact resolution; no interactive credential input'},'reference_search':'ranked searches all scoped source roots in batches of 20 by default; caller controls batch size and return limit independently; coverage reports matching and returned counts; explicit candidate/remote limits can produce partial coverage; offline content discovery is unavailable', 'refresh':'Ordinary scan and resolution fail closed on changed content. Explicit rescan verifies and publishes a new digest for the same locator and reconciles retained findings; commit-pinned raw GitHub locators, pinned provider revisions and modes remain immutable.','mode_change':'Existing source cannot silently change mode; explicit reset/re-admission required','limitations':['Remote cross-document URL links not yet materialized','Direct HTTPS response bytes, not dynamic browser DOM','Ranked retrieves exact UTF-8 original spans and verified native Office XML, PDF page and transcoded text positions; metadata-only images have no searchable body without a supported native text observation']},'ranked_continuation':{'parameter':'search.options.cursor','background':'ranked, and hybrid whose explicitly selected methods include ranked, on the bound or an explicitly routed workspace project; candidate verification stays synchronous','running':'poll same query, scope and options with pagination.next_cursor; no duplicate search; the poll returns the original operation result','ready':'next_cursor enumerates same bounded verified snapshot; limit may change between ready pages','default_page_rows':DEFAULT_ROWS,'maximum_page_rows':PAGE_ROWS,'maximum_page_bytes':PAGE_BYTES,'maximum_snapshot_rows':SNAPSHOT_ROWS,'maximum_snapshot_bytes':SNAPSHOT_BYTES,'cursor_ttl_seconds':TTL_SECONDS,'storage':'owner-local transient result excerpts, no original or persistent index','freshness':'snapshot-time original verification; continuation validates admitted versions and identities, not renewed provider access','timings':'native phase timings; excludes HTTP transport', 'example':{'initial':{'scope':self.project(),'query':'topic','method':'ranked','options':{'limit':DEFAULT_ROWS}},'poll_or_page':'Repeat the same scope, query, method and options; add options.cursor equal to actual data.pagination.next_cursor.'}},'candidate_verification':{'parameter':'search.options.verification','values':['original','candidate'],'default':'original','candidate':'recorded leads only, no original source reads; marks results verification:candidate and currency unverified; excludes ranked (ranked reads originals); search only, not answer','use':'fast broad discovery across many sources; resolve chosen IDs for verified evidence'},'iterative_discovery':{'hybrid_default_methods':list(DEFAULT_HYBRID_METHODS),'sequence':'none; each query may use accumulated canonical KPs and evidence to select another method or supported combination','composition':'hybrid options.methods plus bounded graph hops; explicitly include available semantic_vector/ ngram_vector when useful; implicit hybrid default uses structural, ngram_vector, semantic_vector, resonance; resolves selected originals, not all source roots; choose exact IDs for native get, resolve and traversal','working_analysis':'native_working_set_ladybug selects explicit IDs, filters by source/kind/touch, groups by source/version/kind/touch, compares identity sets and returns bounded induced existing graph; callers can delegate additional deterministic computations to code/native tools; no persistent change from retrieval','enrichment':'enrich_deterministic for selected admitted IDs; enrich accepts qualified proposed deltas and verifies current source evidence; no touch for mere retrieval or hypothetical links','stop':'when evidence is sufficient, additional retrieval has low value, or explicit coverage/access limits apply'},'graph_algorithms':list(ALGORITHMS),'graph_algorithm_guidance':{a:GRAPH_ALGORITHM_GUIDANCE[a] for a in ALGORITHMS if a in GRAPH_ALGORITHM_GUIDANCE},'profiles':[{'space':SPACE,'dimensions':512,'method':'vector','available':True},*profile_descriptors()],'vector_metrics':list(VECTOR_METRICS),'vector_metric_guidance':VECTOR_METRIC_GUIDANCE,'limitations':k.capabilities()['unsupported']}
        if op in LOCAL_MANAGEMENT:
            import database_management as dm
            if op=='list_databases':
                if self.workspace is not None and self.workspace_authorized(): return done,{'receipt':{'databases':self.workspace.inventory()}}
                return done,{'receipt':{'databases':dm.list_databases(k.dbpath)}}
            if op=='create_database':
                if self.workspace is not None and self.workspace_authorized():
                    from workspace import WorkspaceError
                    try: r=self.workspace.create(a['name'],root=a.get('root'))
                    except WorkspaceError as e: raise Fault(e.code,str(e),e.outcome) from e
                else:
                    if dm.named_database(a['name'])[1].exists():
                        raise Fault('name_in_use','Same name blocked: a database named '+a['name'].removesuffix('.lbdb')+' already exists; choose a distinct name','blocked')
                    try: r=dm.create_database(a['name'],root=a.get('root'))
                    except (FileNotFoundError,NotADirectoryError,ValueError) as e: raise Fault('invalid_input',str(e)) from e
                return (done if r['created'] else no),{'receipt':r}
            return done,{'receipt':dm.register_database(a['name'],a['client'],active=k.dbpath)}
        if op=='list_projects':
            if self.workspace is not None and self.workspace_authorized():
                rows=self.workspace.inventory()
                projects={self.project()['project']}
                projects.update(row['project'] for row in rows if row.get('available') and row.get('project'))
                unavailable=[{'name':row['name'],'reason':row.get('error','database_unavailable')} for row in rows if not row.get('available')]
                return done,{'projects':[{'project':name} for name in sorted(projects)],
                             'coverage':{'complete':not unavailable,'unavailable':unavailable,'basis':'verified authorized native workspace scopes'}}
            return done,{'projects':[self.project()]}
        if op=='list_sources': return done,{'sources':k.list_sources()}
        if op=='status':
            if a.get('operation_id'):
                job=self.request(a['operation_id'])
                if not job and a['operation_id'].startswith('status-audit-'):
                    raise Fault('unknown_outcome','Audit or operation receipt is no longer available on this owner; inspect native state or request a fresh audit','unknown')
                if not self.request_visible(job):
                    raise Fault('invalid_input','Unknown operation ID')
                state='unknown' if job['state']=='pending' else job['state']
                result={'identity':self.identity(),'status':{'operation_id':a['operation_id'],'state':state,'outcome':job.get('result',{}).get('outcome','unknown')}}
                if state=='unknown': result['recovery']={'action':'reconcile_native_state','automatic_retry':False}
                return done,result
            if a.get('mode')=='summary':
                h=k.status_summary()
                counts=h.pop('deterministic_enrichment')
                identity={key:value for key,value in self.identity().items() if key in ('implementation','implementation_version','database','database_binding','sdf_version','sdf_revision')}
                return done,{'identity':identity,'status':{'mode':'summary','state':'ready','health':'unknown','freshness':{'state':'not_checked'},'checked_at':h['checked_at'],'summary':h},'deterministic_enrichment':counts}
            h=k.status()
            # Same bound as maintain: every finding was 84 MB on a 600k database.
            counts={}
            for finding in h['issues']: counts[finding['issue']]=counts.get(finding['issue'],0)+1
            h={**h,'finding_counts':counts,'issue_total':len(h['issues']),'issues':h['issues'][:FINDING_LIMIT]}
            return done,{'identity':self.identity(),'status':{'state':'ready','health':h['health'],'freshness':{'issues':h['issues']},'coverage':{'records':h['records']},'checked_at':h['checked_at'],'maintenance':h},'deterministic_enrichment':h['deterministic_enrichment']}
        if op in ('scan','rescan'):
            selections=a.get('sources',[])
            if any(remote.is_remote(x) for x in selections):
                if len(selections)>50: raise Fault('invalid_input','Remote scan allows at most 50 explicit sources per request')
                if not all(remote.is_remote(x) for x in selections): raise Fault('invalid_input','Use separate local and remote requests')
                report={}
                if op=='rescan':
                    report=k.rescan_remote_many(selections,a.get('source_mode'),remote_admission=self.source_grant(op) or self.workspace_grant(op),owner_readers=self.workspace_grant(op))
                    rows=report['results']
                else:
                    rows=[]
                    for url in selections:
                        try:
                            key=remote.locator(url); registered=k.remote_meta(key)
                            mode=a.get('source_mode',registered['mode'] if registered else 'reference' if remote.kind(url)=='dropbox' else remote.default_mode())
                            rows.append(k.scan_remote(url,mode,remote_admission=self.source_grant(op) or self.workspace_grant(op),owner_readers=self.workspace_grant(op)))
                        except (ValueError,PermissionError) as error: rows.append({'status':'failed','error':str(error),'source_index':len(rows),**remote.failure_details(error)})
                failures=[r for r in rows if r['status']=='failed']; admitted=sum(r.get('count',0) for r in rows if r['status']=='admitted')
                lifecycle={name:report[name] for name in ('relinked_findings','unresolved_findings','pruned_records','pruned_observations','prune_blocked_sources') if name in report}
                partial=bool(failures or report.get('status')=='partial')
                return ('partial' if partial else done if admitted or report.get('pruned_records') or report.get('pruned_observations') or report.get('relinked_findings') else no),{'receipt':{'emitted':sum(r['status']=='admitted' for r in rows),'admitted':admitted,'sources_completed':len(rows)-len(failures),'sources':rows,'failures':failures,'completion':not partial,**lifecycle}}
            if a.get('source_mode')=='reference': raise Fault('invalid_input','Reference mode requires explicit remote sources')
            keys=self.sources(a.get('sources'),allow_dirs=(op=='scan')); selections=keys if keys is not None else ['.']
            self.check_intake_keys(keys)
            directories=[key for key in selections if key!='.' and k.path(key).is_dir()] if op=='scan' else []
            before=self.active_index(keys,directories=directories)
            # Preflight explicit selection before any native writes.
            for key in selections:
                if key!='.' and not (k.path(key).is_file() or k.path(key).is_dir()) and op=='scan': raise Fault('source_inaccessible','Selected source is absent')
                if key!='.' and op=='rescan' and not k.path(key).exists() and key not in before.values(): raise Fault('source_inaccessible','Selected source was never admitted')
            rows=[]; unresolved=[]; relinked=[]; prune={}
            if op=='rescan':
                report=k.rescan_many(selections,remote_admission=self.workspace_grant(op))
                rows=report['results']; unresolved=report.get('unresolved_findings',[]); relinked=report.get('relinked_findings',[])
                prune={name:report[name] for name in ('pruned_records','pruned_observations','prune_blocked_sources') if name in report}
            else:
                for key in selections: rows.extend(k.scan(key)['results'])
            failures=[r for r in rows if r['status']=='failed']; admitted=sum(r['count'] for r in rows if r['status']=='admitted')
            after=self.active_index(keys,directories=directories)
            receipt={'emitted':sum(r['status']=='admitted' for r in rows),'admitted':admitted,'sources_completed':len(rows)-len(failures),'failures':failures,'sources':rows,'changed':sum(r['status']=='admitted' for r in rows),'unchanged':sum(r['status']=='unchanged' for r in rows),'removed':len(before.keys()-after.keys()),'completion':not failures and not unresolved and not prune.get('prune_blocked_sources'),'relinked_findings':sorted(set(relinked)),'unresolved_findings':sorted(set(unresolved)),**prune}
            return ('partial' if failures or unresolved or prune.get('prune_blocked_sources') else no if not admitted and not receipt['removed'] and not relinked and not prune.get('pruned_records') and not prune.get('pruned_observations') else done),{'receipt':receipt}
        if op=='get':
            record=self.get(a['id']); resolved=k.resolve(a['id'])
            return done,{'record':record,'source_status':resolved['status'],'active':self.active(a['id']),**({'access':resolved['access']} if 'access' in resolved else {})}
        if op=='resolve':
            rec=k.source_position(a['id']) or self.get(a['id']); out=k.resolve(a['id'])
            if out['status']!='exact': raise Fault(out['status'],'Original span could not be resolved',access=out.get('access'))
            retrieval_id=self.receipt(a['id'],rec['source']['version']) if self.active(a['id']) else None
            return done,{'source':{'id':a['id'],'kind':rec['kind'],'locator':{**rec['source'],**({'url':k.remote_meta(rec['source']['key'])['url']} if rec['source']['key'].startswith('remote/') and k.remote_meta(rec['source']['key']) else {})},'version':rec['source']['version'],'integrity':out.get('integrity',rec['evidence']),'span':out.get('location',rec['location']),'bytes_base64':out['bytes_base64'],'text':out['text'],'retrieval_id':retrieval_id}}
        if op=='neighbors':
            if not k.source_position(a['id']): raise ValueError('unknown_id')
            f=a.get('filters',{})
            if any(x in f for x in ('hops','algorithm','target','node_limit')):
                result=traverse(k,a['id'],{**f,'verification':f.get('verification','candidate')}); return ('completed' if result['coverage']['complete'] else 'partial'),result
            edges,more=k.bounded_neighbors(a['id'],f.get('direction','both'),f.get('relation_types',[]),f.get('limit',20))
            return ('partial' if more else done),{'edges':edges,'coverage':{'complete':not more,'limitations':['Bounded neighbors result limit reached'] if more else [],'basis':'recorded native relationships; original freshness not checked'}}
        if op=='answer':
            question=a['question']; kind=question['kind']; leads=[]; limitations=[]
            coverage=k.admission_coverage() if kind in ('count','list') else {}
            if any(coverage.get(key) for key in ('missing_sources','absent_sources','stale_sources','unavailable_sources','count_mismatch_sources','remote_freshness_unverified')): limitations.append('Project admission incomplete or reconciliation required')
            if kind=='count':
                method=question['method']; query=question['query']
                if method in VECTOR_METHODS:
                    data=compound_search(k,query,method,{'limit':200,'candidate_limit':200})
                    limitations.extend(data['coverage']['limitations'])
                    coverage['search_coverage']=data['coverage']; coverage['context']=data.get('context',{})
                    value=len(data['results'])
                    if limitations:
                        return 'partial',{'answer':{'kind':kind,'value':None},'evidence':[{'method':method,'query':query,'verified_matching_positions_lower_bound':value}],'leads':[],'coverage':{'complete':False,'limitations':list(dict.fromkeys(limitations)),**coverage}}
                else:
                    value=k.count_matches(query,'location' if method=='structural' else method)
                if method=='lexical' and k.q("MATCH (n:JItem),(s:JNative) WHERE s.id=n.nativeId AND n.active=true AND n.kind='source' AND s.sourceText IS NULL RETURN count(n)")[0][0]:
                    limitations.append('Lexical native text not present in columns; full count unknown; use ranked')
                if limitations:
                    return 'partial',{'answer':{'kind':kind,'value':None},'evidence':[{'method':method,'query':query,'admitted_matches':value}],'leads':[],'coverage':{'complete':False,'limitations':limitations,**coverage}}
            elif kind=='list':
                method=question['method']; query=question['query']; limit=question.get('options',{}).get('limit',DEFAULT_ROWS); coverage['limit']=limit
                if 'cursor' in question.get('options',{}): raise ValueError('cursor applies to ranked search only')
                if method=='ranked':
                    if 'vector_metric' in question.get('options',{}): raise ValueError('vector_metric requires a vector retrieval method')
                    # Preserve the preexisting synchronous answer-list contract;
                    # continuation belongs to the dedicated search operation.
                    data=compound_search(k,query,method,question.get('options',{'limit':limit}))
                else:
                    _,data=self.execute('search',{'query':query,'method':method,'options':question.get('options',{'limit':limit})},oid)
                value=data['results']; leads=value
                coverage['search_coverage']=data.get('coverage',{})
                ranked_cov=data.get('coverage',{}) if method=='ranked' else data.get('context',{}).get('ranked_coverage')
                if ranked_cov and ranked_cov.get('complete') and not question.get('options',{}).get('source_prefix') and ranked_cov.get('sources_searched')==coverage.get('admitted_sources') and ranked_cov.get('remote_attempted')==coverage.get('remote_freshness_unverified'):
                    coverage['remote_freshness_unverified']=0
                    if not any(coverage.get(key) for key in ('missing_sources','absent_sources','stale_sources','unavailable_sources','count_mismatch_sources')):
                        limitations=[x for x in limitations if x!='Project admission incomplete or reconciliation required']
                if data.get('context'): coverage['context']=data['context']
                if data.get('graph'): coverage['graph']=data['graph']
                if method in ('exact','structural','lexical') and not set(question.get('options',{}))-{'limit'} and k.count_matches(query,'location' if method=='structural' else method)>limit: limitations.append('Bounded list limit='+str(limit))
                limitations.extend(data.get('coverage',{}).get('limitations',[]))
            else:
                if kind=='resolve':
                    rec=k.source_position(question['id']) or self.get(question['id']); resolved=k.resolve(question['id'])
                    if resolved['status']!='exact': raise Fault(resolved['status'],'Original span could not be resolved',access=resolved.get('access'))
                    value={'id':question['id'],'kind':rec['kind'],'locator':rec['source'],'version':rec['source']['version'],'integrity':resolved.get('integrity',rec['evidence']),'span':resolved.get('location',rec['location']),'bytes_base64':resolved['bytes_base64'],'text':resolved['text']}
                else:
                    _,data=self.execute(kind,{key:v for key,v in question.items() if key!='kind'},oid)
                    value=data[{'get':'record','neighbors':'edges'}[kind]]
                if kind=='neighbors':
                    f=question.get('filters',{}); limit=f.get('limit',20); coverage['limit']=limit
                    if any(x in f for x in ('hops','algorithm','target','node_limit')):
                        value=data['edges']; limitations.extend(data.get('coverage',{}).get('limitations',[])); return ('partial' if limitations else done),{'answer':{'kind':kind,'value':value},'evidence':[{'question':question,'algorithm':data.get('algorithm'),'result':data.get('result'),'view':data.get('view')}],'leads':[{'id':question['id'],'source':k.get(question['id'])['source']}],'coverage':{'complete':not limitations,'limitations':limitations,**coverage}}
                    all_edges=[e for e in k.neighbors(question['id']) if (not f.get('relation_types') or e['predicate'] in f['relation_types']) and (f.get('direction','both')=='both' or (e['subject'] if f['direction']=='outgoing' else e['target'])==question['id'])]
                    if len(all_edges)>limit: limitations.append('Bounded neighbors limit='+str(limit))
                    expected=[]
                    for edge in k.expected_observed_neighbors(question['id']):
                        if f.get('relation_types') and edge['predicate'] not in f['relation_types']: continue
                        if f.get('direction','both')!='both' and (edge['subject'] if f['direction']=='outgoing' else edge['target'])!=question['id']: continue
                        expected.append(edge)
                    if any(edge not in all_edges for edge in expected):
                        limitations.append('Expected observed native relationships missing or stale; graph maintenance required')
                leads=[{'id':question['id'],'source':k.get(question['id'])['source']}]
            return ('partial' if limitations else done),{'answer':{'kind':kind,'value':value},'evidence':([] if kind=='list' and not value else [{'operation':kind,'question':question,'scope':self.project()}]),'leads':leads,'coverage':{'complete':not limitations,'limitations':limitations,**coverage}}
        if op=='search':
            method=a['method']; options={'limit':DEFAULT_ROWS,**a.get('options',{})}
            if 'cursor' in options and method!='ranked':
                # A background job handle this owner no longer holds (TTL or
                # capacity eviction) is expired; the search is never re-run.
                if isinstance(options['cursor'],str) and options['cursor'].startswith(('hybrid-search-','ranked-search-')): raise ValueError('retrieval_cursor_expired')
                raise ValueError('cursor applies to ranked pages or an active background search job')
            if 'vector_metric' in options and method not in (*VECTOR_METHODS,'hybrid'): raise ValueError('vector_metric requires a vector retrieval method')
            if method=='ranked' and options.get('verification')=='candidate':
                raise ValueError('candidate verification excludes ranked, which reads originals')
            if method=='ranked':
                result=self.ranked_pages.advance(k,a['query'],options) if 'cursor' in options else self.ranked_pages.start(k,a['query'],options)
                result['coverage']['basis']='admitted native knowledge; original evidence verified at snapshot creation'
                result['suggested_methods']=[{'method':m,'reason':SUGGESTIONS[m]} for m in SUGGESTIONS if m!=method] if not result['results'] else []
                return ('completed' if result['coverage']['complete'] else 'partial'),result
            if method not in ('exact','structural') or set(options)-{'limit'}:
                result=k.search_context(a['query'],options) if method=='hybrid' else compound_search(k,a['query'],method,options)
                if method=='lexical' and not set(options)-{'limit'}: result['coverage']['matching_records']=k.count_matches(a['query'],'lexical')
                result['coverage']['basis']='admitted native knowledge; use answer/status for source admission completeness'; result['suggested_methods']=[{'method':m,'reason':SUGGESTIONS[m]} for m in SUGGESTIONS if m!=method] if not result['results'] else []; return ('completed' if result['coverage']['complete'] else 'partial'),result
            out=k.search(a['query'],'location' if method=='structural' else method,options.get('limit',20))
            for row in out: row['method']=method; row['source']=k.source_position(row['id'])['source']
            return done,{'results':out,'coverage':{'complete':True,'basis':'admitted native knowledge; use answer/status for source admission completeness','matching_records':k.count_matches(a['query'],'location' if method=='structural' else method),'returned_results':len(out)},'suggested_methods':[{'method':m,'reason':SUGGESTIONS[m]} for m in SUGGESTIONS if m!=method] if not out else []}
        if op=='enrich_deterministic':
            records=self.selected(a.get('ids'),a.get('sources')); results=[]
            for r in records: results.append({'id':r['id'],**k.enrich_deterministic(r['id'])})
            failures=[r for r in results if r['status'] not in ('complete','unchanged')]
            return ('partial' if failures else done if any(r['status']=='complete' for r in results) else no),{'receipt':{'affected':sum(r['status']=='complete' for r in results),'access_coverage':len(results)-len(failures),'no_op':sum(r['status']=='unchanged' for r in results),'failures':failures,'results':results}}
        if op=='enrich':
            t=a['target']; d=a['delta']; evidence=a['evidence']
            self.require_active(t['id'])
            for e in evidence: self.require_active(e['id'])
            # No synthetic evidence: all endpoints are checked before the native atomic write.
            for relation in d.get('relationships',[]):
                self.require_active(relation['target'])
                if relation['subject']!=t['id'] or relation['target'] not in {e['id'] for e in evidence}:
                    raise Fault('unqualified_relation','Relationship must be from the target to a qualified evidence identity')
            out=k.enrich_delta(t['id'],t['expected_source_version'],d,evidence,oid)
            finding=out['finding']
            return (no if out['status']=='unchanged' else done),{'receipt':{'status':'no_op' if out['status']=='unchanged' else 'accepted','id':t['id'],'touch':k.get(t['id'])['lifecycle']['touch'],'evidence':k.finding_refs(finding),'finding':finding,'visibility':'native record and evidence edges' if out['status']!='unchanged' else 'existing accepted record'}}
        if op=='maintain':
            apply=a.get('apply',False)
            replay={'relinked_findings':[],'unresolved_findings':[],'deterministic_restored':[]}
            if apply:
                result=k.maintain(apply=True)
                findings=result['before']; remaining=result['after']
                health=result['health']
                replay={key:result[key] for key in replay}
                # Set lookup: comparing the two lists directly is quadratic and ran for
                # hours with a few hundred thousand source_changed findings.
                left={dump(x) for x in remaining}
                repairs=[x for x in findings if dump(x) not in left]
            else:
                health=k.maintain()
                findings=remaining=health['issues']; repairs=[]
            # The envelope is also saved as the operation receipt. Hundreds of
            # thousands of findings, listed several times, exhaust native memory
            # and leave the outcome unknown: list a bounded sample, count all.
            counts={}
            for finding in findings: counts[finding['issue']]=counts.get(finding['issue'],0)+1
            health={**health,'issues':health['issues'][:FINDING_LIMIT]}
            data={'health':health,'findings':findings[:FINDING_LIMIT],'repairs':repairs[:FINDING_LIMIT],'replay':replay,
                  'finding_counts':counts,'repair_total':len(repairs),
                  'verification':{'applied':apply,'remaining':remaining[:FINDING_LIMIT],'remaining_total':len(remaining),'valid':not remaining}}
            if self.workspace is not None:
                # Deterministic naming rule for manually copied databases:
                # report on diagnosis, rename unmanaged copy names only on
                # Refresh, never rewrite KP identities, never in retrieval.
                from workspace import WorkspaceError
                try: data['workspace_naming']=self.workspace.reconcile_names(apply=apply)
                except (WorkspaceError,ValueError,OSError):
                    data['workspace_naming']={'applied':False,'error':'workspace naming check could not run'}
            return done,data
        if op=='verify':
            ids=set(a['ids']); records=[]; findings=[]
            for i in ids:
                if not k.q('MATCH (n:JItem {id:$id}) RETURN n.id',id=i): raise Fault('invalid_identity','Unknown record ID')
                try:
                    position=k.source_position(i)
                    if position:
                        state=k.resolve(i)['status']
                        if state not in ('exact','unresolved_location'):
                            findings.append({'id':i,'issue':state}); continue
                    records.append(self.get(i))
                except (ValueError,KeyError,TypeError,AttributeError) as error:
                    findings.append({'id':i,'issue':str(error) if str(error) in ('source_changed','source_inaccessible') else 'native_payload_mismatch'})
            try: k.events()
            except ValueError as e: findings.append({'issue':'native_finding_integrity','detail':str(e)})
            for r in records:
                id=r['id']
                for issue in k.verify_record(id):
                    if not any(x.get('id')==id and x.get('issue')==issue for x in findings): findings.append({'id':id,'issue':issue})
                if not any(x.get('id')==id for x in findings):
                    try:
                        if k.validate_okf_asset(k.export_asset(id))!=r: findings.append({'id':id,'issue':'okf_roundtrip_mismatch'})
                    except (ValueError,KeyError): findings.append({'id':id,'issue':'okf_roundtrip_failed'})
            return done,{'findings':findings,'valid':not findings}
        if op in ('reset_enrichment','resonance_reset'):
            ids=a.get('ids'); active=k.records(); active_ids={r['id'] for r in active}
            if ids is not None and not set(ids)<=active_ids: raise Fault('invalid_input','Reset selection must contain active IDs in the bound project')
            selected=active if ids is None else [r for r in active if r['id'] in ids]
            learned_before=k.q('MATCH (u:JUse) RETURN count(u)')[0][0]
            before_digest=sha(dump(active))
            derived_before=sum(r['lifecycle']['touch']>0 or r['proximity'].get('status')=='known' or bool(r['findings']) for r in selected)
            if op=='reset_enrichment': k.reset_enrichment('.','reset_enrichment_ladybug',ids)
            else:
                k.reset_resonance('.','reset_resonance_ladybug',ids)
                secret=secrets.token_hex(32)
                k.q("MATCH (n:JConfig {id:'mcp_receipt_key'}) SET n.value=$v",v=encode(secret))
                self.receipt_key=bytes.fromhex(secret)
            learned_cleared=learned_before-k.q('MATCH (u:JUse) RETURN count(u)')[0][0]
            knowledge_same=before_digest==sha(dump(k.records()))
            return (no if (op=='resonance_reset' and not learned_cleared or op=='reset_enrichment' and not derived_before) else done),{'receipt':{'scope':self.project(),'removed_derived_state':derived_before if op=='reset_enrichment' else 0,'cleared_learned_use':learned_cleared,'retained_knowledge':len(k.records()),'retained_discoveries':len(k.events()),'resonance_effect':'unchanged' if op=='reset_enrichment' else 'cleared','unchanged_knowledge':knowledge_same}}
        if op in ('reset_all','reset_knowledge','rebuild'):
            keys=self.sources(a.get('sources'))
            selections=keys if keys is not None else ['.']
            for key in selections:
                if key!='.' and not k.remote_meta(key) and not k.path(key).is_file(): raise Fault('source_inaccessible','Selected source is missing')
            before=self.active_index(keys); findings=k.events()
            supplied=[]
            if op=='rebuild':
                supplied=self.validate_external(a['accepted_findings'],findings)
                existing={e['finding']['operation_id'] for e in findings}
                with k.tx():
                    for event in supplied:
                        if event['finding']['operation_id'] not in existing:
                            k.retain_finding(event); existing.add(event['finding']['operation_id'])
                findings=k.events()
            if op=='reset_all':
                counts={table:k.q(f'MATCH (n:{table}) RETURN count(n)')[0][0] for table in ('JItem','JNative','JNativeChunk','JReceipt','JUse')}
                reset=k.reset_all('.','reset_all_ladybug')
                after_counts={table:k.q(f'MATCH (n:{table}) RETURN count(n)')[0][0] for table in counts}
                cleared={table:counts[table]-after_counts[table] for table in counts}
                return done,{'receipt':{'scope':self.project(),'cleared':cleared,'active_records_cleared':len(before),'retained_sources':True,'retained_findings':len(findings),'source_inventory':reset['source_inventory']}}
            r=k.reset_knowledge_many(selections,'reset_knowledge_ladybug')
            unresolved=set(r['unresolved_findings']); failed=[x for x in r['scan']['results'] if x['status']=='failed']
            after=self.active_index(keys)
            relinked=set(r['relinked_findings'])
            # Explicit supplied discoveries outside the reconstructed scope are not a
            # completed replay. Never infer reconciliation from an old canonical ID.
            unresolved.update(e['finding']['operation_id'] for e in supplied if e['finding']['operation_id'] not in relinked)
            return ('partial' if unresolved or failed else done),{'receipt':{'scope':self.project(),'removed':len(before),'rebuilt':len(after),'retained_findings':len(findings),'relinked':len(relinked),'relinked_findings':sorted(relinked),'unresolved_findings':sorted(unresolved),'failures':failed,'retained_sources':True,**({'source_inventory':r['source_inventory']} if 'source_inventory' in r else {})}}
        if op=='import_okf': return self.import_assets(a['assets'])
        if op=='export_okf':
            assets=[]; failures=[]
            for id in a['ids']:
                try: assets.append(k.export_asset(id))
                except (ValueError,KeyError) as e: failures.append({'id':id,'code':str(e)})
            return ('partial' if failures else done),{'assets':assets,'failures':failures}
        if op=='resonance_activate':
            return done,{'results':k.activation(a['cue'],a.get('date'),a.get('limit',20))}
        if op=='resonance_reinforce':
            self.require_active(a['id'])
            key=sha(dump([a['id'],a['retrieval_id']]))
            existing=k.q('MATCH (n:JUse {id:$k}) RETURN n.cue',k=key)
            if not existing and not self.valid_receipt(a['id'],a['retrieval_id']): raise Fault('invalid_input','Independent successful retrieval receipt required')
            pair=(a['id'],a['retrieval_id']); k.retrieved.add(pair)
            try: res=k.reinforce(a['id'],a['cue'],a['retrieval_id'])
            finally: k.retrieved.discard(pair)
            key=sha(dump([a['id'],a['retrieval_id']]))
            day=k.q('MATCH (n:JUse {id:$k}) RETURN n.day',k=key)[0][0]
            count=k.q('MATCH (n:JUse) WHERE n.item=$i AND n.cue=$c AND n.day=$d RETURN count(n)',i=a['id'],c=a['cue'],d=day)[0][0]
            return (no if res['status']=='unchanged' else done),{'receipt':{'id':a['id'],'date':day,'cue':a['cue'],'count':count}}
        if op=='native_working_set':
            from working_set import analyze
            result=analyze(k,a)
            return ('completed' if result['coverage']['complete'] else 'partial'),result
        if op=='native_tree_query':
            from native_tree_query import execute as tree_query
            return tree_query(k,a,Fault)
        if op=='native_observation': return done,{'observation':k.native_observation(a['id'])}
        raise Fault('unsupported_operation','Operation not implemented','unsupported')

def make_server(kit,local_management=False,remote_source_enabled=False,seam=None):
    if seam is None: seam=Seam(kit,local_management=local_management,remote_source_enabled=remote_source_enabled)
    instructions="For ambiguous human operational intents (reset, replace, find or connect), call guide_ladybug and present its numbered choices and consequences before asking for explicit selection. Never infer consent from an ambiguous intent. Discover capabilities and the bound project first. When workspace access is enabled, list managed databases, create only upon explicit request and select each named project explicitly in scope; never search across projects implicitly. Reuse known context; resolve known IDs directly. The native_skill_ladybug tool and jitk://skills resources provide the optional jitk prerequisite and jitk-ladybug usage guide. Reuse skill content already loaded; fetch only a relevant missing or changed skill when guidance is needed. Short guidance is conditional, not a full skill. If available, report actual retrieval receipt use through native_retrieval_feedback_ladybug; never infer external verification or fallback. The upstream ladybug-skill reference is for authorized engine development, never a substitute for JITK operations. For broad knowledge discovery, prefer hybrid with options.methods omitted so the native composite executes without caller-side orchestration. Choose any supported retrieval method or custom hybrid combination as the investigation evolves; there is no prescribed sequence. Preserve uncertain original human wording as a query candidate. Consider semantic_vector for paraphrases and ngram_vector for fragments or spelling when available; explicitly select these methods in hybrid options.methods. Inspect profiles, coverage and native vector_metric guidance; similarity is a lead, not fact. Default search 50 KPs, maximum 200. Ranked search, and hybrid search that includes ranked, may be running; poll or page using pagination.next_cursor as options.cursor with the same query, scope and options. options.verification:candidate returns recorded leads without reading originals (not with ranked). Treat retrieval as expansive working knowledge: pursue clusters or outliers when useful, reuse previously returned KPs in later inquiries, and practice exaptation through structural isomorphism by testing transferred governing relationships. Use accumulated canonical IDs and deterministic computation for the next inquiry; commit only qualified enrichment, never inferred links from retrieval alone. Compare distinct source evidence and distinguish signal convergence from factual agreement. Literal lexical search is explicit fallback only. Resolve source evidence; do not use every method unnecessarily."
    resource_uri="jitk://capabilities"
    prompt_name="investigate"
    async def result(name,arguments):
        op=name.removesuffix('_ladybug')
        if name!=op+'_ladybug': return seam.envelope(op,None,'unsupported',errors=[{'code':'unsupported_operation','message':'Unknown target tool'}])
        return await seam.invoke_sdk(op,arguments)
    # Official SDK v2 handles both the 2026 stateless request envelope and legacy
    # initialization. Keep the exact same existing SDF operation seam.
    async def tools(ctx,params): return mt.ListToolsResult(tools=seam.tools())
    async def call(ctx,params):
        data=await result(params.name,params.arguments or {})
        return mt.CallToolResult(content=[mt.TextContent(type='text',text=dump(data))],structuredContent=data,isError=False)
    async def resources(ctx,params):
        return mt.ListResourcesResult(resources=[mt.Resource(name='JITK capability guide',uri=resource_uri,description=instructions,mimeType='application/json'), *[mt.Resource(name=e['name']+'/'+f['path'],uri=f['uri'],description='Release-owned skill file; prerequisite: '+(', '.join(e['requires']) or 'none'),mimeType='text/markdown' if f['path'].endswith('.md') else 'text/plain') for e in skill_manifest() for f in e['files']]])
    async def read(ctx,params):
        if str(params.uri)!=resource_uri:
            uri=str(params.uri)
            content=read_skill(uri); seam.metrics.resource(uri)
            return mt.ReadResourceResult(contents=[mt.TextResourceContents(uri=uri,mimeType='text/markdown' if uri.endswith('.md') else 'text/plain',text=content)])
        return mt.ReadResourceResult(contents=[mt.TextResourceContents(uri=resource_uri,mimeType='application/json',text=dump((await seam.invoke_sdk('capabilities',{}))['data']))])
    async def prompts(ctx,params):
        return mt.ListPromptsResult(prompts=[mt.Prompt(name=prompt_name,description=instructions,arguments=[mt.PromptArgument(name='question',description='Investigation goal',required=True),mt.PromptArgument(name='method',description='Optional retrieval method',required=False)])])
    async def prompt(ctx,params):
        if params.name!=prompt_name or not (params.arguments or {}).get('question'): raise ValueError('invalid prompt')
        return mt.GetPromptResult(messages=[mt.PromptMessage(role='user',content=mt.TextContent(type='text',text=instructions+'\nQuestion: '+params.arguments['question']))])
    async def completion(ctx,params):
        arg=params.argument; values=[m for m in METHODS if m.startswith(arg.value)] if arg.name=='method' and getattr(params.ref,'name',None)==prompt_name else []
        return mt.CompleteResult(completion=mt.Completion(values=values,total=len(values),hasMore=False))
    return Server('just-in-time-knowledge-ladybug',version=seam.identity()['implementation_version'],instructions=instructions,
                  on_list_tools=tools,on_call_tool=call,on_list_resources=resources,on_read_resource=read,on_list_prompts=prompts,on_get_prompt=prompt,on_completion=completion)

def configured_workspace(kit):
    if os.environ.get('JITK_MCP_WORKSPACE')!='1': return None
    from workspace import Workspace
    return Workspace(kit)

def serve(kit):
    workspace=configured_workspace(kit)
    seam=Seam(kit,local_management=bool(os.environ.get('JITK_HOME')),workspace=workspace,workspace_local=workspace is not None)
    server=make_server(kit,seam=seam)
    async def run():
        worker=asyncio.create_task(owner_touch1(kit,seam))
        try:
            async with stdio_server() as (r,w): await server.run(r,w,server.create_initialization_options())
        finally:
            worker.cancel()
            await asyncio.gather(worker,return_exceptions=True)
            await seam.wait_status_jobs()
    asyncio.run(run())


def serve_session(kit):
    """The existing persistent JSON-lines owner has the same intake lifecycle."""
    import sys
    from anyio import to_thread
    seam=Seam(kit)
    async def run():
        task=asyncio.create_task(owner_touch1(kit,seam))
        try:
            while line:=await asyncio.to_thread(sys.stdin.readline):
                try:
                    request=json.loads(line)
                    op=request['operation'].removesuffix('_ladybug')
                    # Preserve the CLI session's synchronous response semantics.
                    async with seam.sdk_anchor_lock:
                        result=await to_thread.run_sync(seam.invoke,op,request['args'])
                    if op in TOUCH1_INTAKE and result['outcome'] in ('completed','partial','no_op'):
                        seam.touch1_wake.set()
                except (ValueError,KeyError,TypeError,AttributeError):
                    result={'status':'failed','code':'invalid_input','message':'Expected JSON operation and args'}
                print(json.dumps(result,ensure_ascii=False),flush=True)
        finally:
            task.cancel()
            await asyncio.gather(task,return_exceptions=True)
    asyncio.run(run())


async def owner_touch1(kit,seam):
    """Independent bounded post-admission worker on the existing owner lock.

    The native KP acknowledgement precedes work. A brief yield lets foreground
    callers queue between batches; cancellation waits for the current worker
    before the existing owner releases its database.
    """
    import logging
    log=logging.getLogger(__name__)
    idle_turn=0
    await asyncio.sleep(.25)
    while True:
        try:
            async with seam.sdk_anchor_lock:
                # A Touch 1 batch already publishes its complete delta in one
                # native transaction. Read snapshots can see either committed
                # state; the worker still serializes with every other mutation.
                from rebuild_recovery import step as rebuild_step, active as rebuild_active
                result={'state':'idle'}
                if await native_worker(rebuild_active,kit):
                    # A rebuild admission finalizes links like any other scan.
                    async with seam.sdk_publication_gate.shared():
                        result=await native_worker(rebuild_step,kit)
                if result['state']!='working':
                    result=await native_worker(seam.touch1_worker.step,kit)
            new=result.get('newly_blocked')
            if new:
                # One credential-safe line per newly blocked source (key, code,
                # stage); still-blocked sources are not re-logged each poll.
                log.warning('JITK Touch 1 source blocked: source=%s code=%s stage=%s',new['source_key'],new['code'],new['stage'])
            idle_work=False
            if seam.workspace is not None:
                if idle_turn%8==0 or result['state']!='working':
                    idle=await native_worker(seam.workspace.touch1_idle_step,seam)
                    # A newly blocked idle source leaves its domain's healthy sources to take promptly.
                    idle_work=idle is not None and (idle.get('state')=='working' or bool(idle.get('newly_blocked')))
                    idle_new=(idle or {}).get('newly_blocked')
                    if idle_new:
                        log.warning('JITK Touch 1 idle domain source blocked: domain=%s source=%s code=%s stage=%s',
                                    idle.get('domain'),idle_new['source_key'],idle_new['code'],idle_new['stage'])
                idle_turn+=1
            # A single failed source is now skipped; healthy pending sources
            # may remain, so take the next one promptly. Only "blocked" without
            # a new failure (nothing outside the skip set) or idle waits.
            if result['state']=='working' or idle_work or (result['state']=='blocked' and new):
                await asyncio.sleep(.05)
                continue
        except Exception as error:
            log.warning('JITK Touch 1 worker pending; next retry or owner restart resumes (%s)',type(error).__name__)
        # Wake after intake; poll is also restart/backlog/retry recovery.
        try: await asyncio.wait_for(seam.touch1_wake.wait(),timeout=10)
        except TimeoutError: pass
        seam.touch1_wake.clear()
        await asyncio.sleep(.1)

async def owner_maintenance(kit,seam,sleep=asyncio.sleep):
    """Keep the existing owner and daily registry cadence; run the same Refresh as MCP."""
    import logging
    from datetime import datetime, timezone, timedelta
    from source_inventory import snapshot_registry
    log=logging.getLogger(__name__)
    def snapshot():
        kit.verify_file_identity()
        snapshot_registry(kit.dbpath,kit.root,kit.authority,kit.list_sources())
    first=True
    if seam.workspace is not None:
        # Auto-run the naming rule at owner start, not only at the next
        # midnight Refresh: a manual copy is flagged (and an idle unmanaged
        # copy name made unique) as soon as the owner starts.
        try:
            naming=await native_worker(seam.workspace.reconcile_names,True)
            for finding in naming['findings']:
                log.warning('JITK database naming: %s',finding)
        except Exception:
            log.exception('Workspace naming check failed; Refresh reports it again')
    while True:
        if not first:
            try:
                async with seam.sdk_anchor_lock:
                    result=await native_worker(seam.invoke_maintain,{'scope':seam.project(),'apply':True})
                data=result.get('data',{})
                if result['outcome']!='completed' or not data.get('verification',{}).get('valid'):
                    log.warning('Scheduled JITK Refresh: %s; remaining=%s; errors=%s; failure=%s',result['outcome'],
                                data.get('verification',{}).get('remaining_total'),
                                [e['code'] for e in result['errors']],data.get('failure'))
                else:
                    log.info('Scheduled JITK Refresh: checked=%s repaired=%s',data['health']['records'],data['repair_total'])
            except Exception:
                log.exception('Scheduled JITK Refresh failed; manual Refresh remains available')
        if not first and seam.workspace is not None:
            try:
                results=await native_worker(lambda:list(seam.workspace.refresh_idle(seam.invoke_workspace_local)))
                for result in results:
                    data=result.get('data',{})
                    verification=data.get('verification',{})
                    # Same rule as the anchor: a failed or incomplete Refresh
                    # must be visible in the owner log and name its database.
                    ok=result.get('outcome')=='completed' and verification.get('valid')
                    log.log(logging.INFO if ok else logging.WARNING,
                            'Scheduled idle domain Refresh: database=%s %s; remaining=%s; errors=%s; failure=%s',
                            data.get('database'),result.get('outcome'),verification.get('remaining_total'),
                            [e['code'] for e in result.get('errors',[])],data.get('failure'))
            except Exception:
                log.exception('Idle domain Refresh failed; manual Refresh remains available')
        try:
            async with seam.sdk_anchor_lock:
                await native_worker(snapshot)
        except Exception:
            log.exception('Operational inventory backup failed; existing inventory preserved')
        first=False
        now=datetime.now(timezone.utc)
        tomorrow=(now+timedelta(days=1)).replace(hour=0,minute=0,second=0,microsecond=0)
        await sleep((tomorrow-now).total_seconds())


def serve_http(kit,port,binding=None):
    """Loopback-only transport; reuse exactly the stdio server and scoped grants."""
    import hmac, os
    import uvicorn
    from mcp.server.streamable_http_manager import StreamableHTTPSessionManager
    from mcp.server.transport_security import TransportSecuritySettings
    from starlette.responses import JSONResponse
    if kit.admin: raise ValueError('HTTP MCP is consumer-only')
    token=os.environ.get('JITK_MCP_TOKEN','')
    if len(token)<32: raise ValueError('HTTP MCP requires JITK_MCP_TOKEN (at least 32 characters)')
    if type(port) is not int or not 1<=port<=65535: raise ValueError('Invalid MCP HTTP port')
    seam=Seam(kit,remote_source_enabled=(binding is not None),workspace=configured_workspace(kit) if binding is not None else None)
    manager=StreamableHTTPSessionManager(make_server(kit,seam=seam),json_response=True,stateless=True,
        security_settings=TransportSecuritySettings(allowed_hosts=[f'127.0.0.1:{port}',f'localhost:{port}']))
    async def app(scope,receive,send):
        if scope['type']=='lifespan':
            import asyncio
            shutdown=False
            async with manager.run():
                if (await receive())['type']=='lifespan.startup':
                    maintenance = asyncio.create_task(owner_maintenance(kit,seam))
                    touch1 = asyncio.create_task(owner_touch1(kit,seam))
                    try:
                        await send({'type':'lifespan.startup.complete'})
                        shutdown = (await receive())['type']=='lifespan.shutdown'
                    finally:
                        logging.getLogger(__name__).warning('JITK shutdown: draining native workers and jobs')
                        maintenance.cancel()
                        touch1.cancel()
                        await asyncio.gather(maintenance,touch1,return_exceptions=True)
                        await seam.wait_status_jobs()
            if shutdown:
                # Uvicorn has stopped accepting requests; the manager and all
                # native jobs have drained. Only now checkpoint the owner.
                log=logging.getLogger(__name__)
                log.warning('JITK shutdown: checkpointing committed WAL (if present)')
                try:
                    kit.verify_file_identity()
                    kit.checkpoint_if_needed(force=True)
                except Exception:
                    log.exception('JITK shutdown: checkpoint failed; preserving native WAL')
                    await send({'type':'lifespan.shutdown.failed','message':'Native checkpoint failed; WAL preserved'})
                    return
                log.warning('JITK shutdown: checkpoint complete')
                await send({'type':'lifespan.shutdown.complete'})
            return
        if scope['type']!='http': return
        if scope['path']!='/mcp':
            await JSONResponse({'error':'not_found'},status_code=404)(scope,receive,send); return
        if binding is not None:
            from shared_service import token_for
            try: current = token_for(kit.dbpath)
            except (OSError,ValueError): current = ''
            if not hmac.compare_digest(current,token):
                await JSONResponse({'error':'authentication_changed_restart_required'},status_code=401)(scope,receive,send); return
        headers=dict(scope['headers'])
        authorization=headers.get(b'authorization',b'')
        admission=False
        if not hmac.compare_digest(authorization,('Bearer '+token).encode()):
            # Read the optional grant on every request for immediate revocation.
            # The original consumer token never gains this authority.
            if binding is not None:
                try: scoped=token_for(kit.dbpath,admission=True)
                except (OSError,ValueError): scoped=None
                admission=bool(scoped and not hmac.compare_digest(scoped,token) and
                               hmac.compare_digest(authorization,('Bearer '+scoped).encode()))
            if not admission:
                await JSONResponse({'error':'unauthorized'},status_code=401)(scope,receive,send); return
        if binding is not None and not hmac.compare_digest(headers.get(b'x-jitk-database-binding',b''),binding.encode()):
            await JSONResponse({'error':'database_binding_mismatch'},status_code=403)(scope,receive,send); return
        try: kit.verify_file_identity()
        except ValueError:
            await JSONResponse({'error':'database_path_changed'},status_code=503)(scope,receive,send); return
        context=_remote_source_authorized.set(admission)
        workspace_context=_workspace_authorized.set(not admission and binding is not None and seam.workspace is not None)
        try:
            await manager.handle_request(scope,receive,send)
        finally:
            _workspace_authorized.reset(workspace_context)
            _remote_source_authorized.reset(context)
    uvicorn.run(app,host='127.0.0.1',port=port,log_level='warning',access_log=False)
