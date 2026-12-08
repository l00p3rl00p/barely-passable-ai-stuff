"""Path crowding in n-gram/semantic profiles, and versioned self-healing.

Real native databases built from made-up originals that reproduce the
measured condition (tests/fixtures/path-crowding, see its PROVENANCE.md) and
the real pinned local Model2Vec artifact. No mocks.

regression(): "chaos monkey agents" must rank persona passages in the
semantic (and n-gram) top 10. Before the fix every hit came from
agent/agents/review-agent.md because its source key was part of the input.

previous_version(): profiles bound the way the unversioned (v1) code bound
them -- candidateInput=logicalHash, vectors from knowledge_input(r) -- are
reported stale, searched as qualified migration leads, are not an integrity fault, and are
re-derived by the existing Worker backfill; an unavailable model never
carries a v1 semantic vector into the new binding.
"""
import os,shutil,sys,tempfile
from pathlib import Path
HERE=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(HERE))
from jitk_ladybug import Kit
from deterministic_enrichment import Worker

FIXTURE=HERE/'tests'/'fixtures'/'path-crowding'
QUERY='chaos monkey agents'
PERSONAS='personas/test-personas.md'
# Measured on this fixture with the fix: semantic 9/10, n-gram 5/10
# (base 88e9aad: semantic 0/10, n-gram 1/10). Expansive retrieval: no score
# threshold, only the persona count in the top 10.
MIN_PERSONAS={'semantic_vector':9,'ngram_vector':5}

def settle(k):
    w=Worker()
    for _ in range(500):
        state=w.step(k)
        if state['state']=='idle': return
        assert state['state']=='working',state
    raise AssertionError('worker did not settle')

def fixture(home):
    root=home/'originals'
    shutil.copytree(FIXTURE,root,ignore=shutil.ignore_patterns('PROVENANCE.md'))
    k=Kit(home/'work.lbdb',root,'work',True)
    assert k.scan()['status']=='complete'
    return k

def persona_hits(k,method):
    hits=k.search(QUERY,method,limit=10)
    return sum(k.get(h['id'])['source']['key']==PERSONAS for h in hits),len(hits)

def regression(k):
    for method in ('semantic_vector','ngram_vector'):
        found,total=persona_hits(k,method)
        assert total==10 and found>=MIN_PERSONAS[method],(method,found,total)

def previous_version(k):
    from jitk_ladybug import knowledge_input
    from deterministic_enrichment import record_vector_candidate
    from proximity_candidates import (PROFILE_MARKER,configured_model,expected_profiles,
                                      lexical_ngram,profile_coverage,PREVIOUS_PROFILE_INPUT,PROFILE_INPUT,publish_profiles)
    model=configured_model(); assert model is not None
    rows=k.q('MATCH (n:JItem) WHERE n.active=true AND n.candidateInput IS NOT NULL RETURN n.id,n.logicalHash,n.candidateInput')
    assert rows and all(c==PROFILE_MARKER+h for _,h,c in rows),'fresh profiles must carry the current input version'
    # Recreate v1 state exactly as the unversioned code derived and bound it.
    v1=[]
    for id,digest,_ in rows:
        r=k.get(id); text=knowledge_input(r)
        use=record_vector_candidate(r) and len(text.encode('utf-8'))<=32768
        v1.append((id,digest,text if use else None))
    encoded=iter(model.encode([t for _,_,t in v1 if t is not None]))
    with k.tx():
        for id,digest,text in v1:
            k.q('MATCH (n:JItem {id:$id}) SET n.candidateInput=$d,n.ngramVec=NULL,n.semanticVec=NULL,n.semanticSpace=$s',id=id,d=digest,s=model.space)
            if text is None: continue
            k.q('MATCH (n:JItem {id:$id}) SET n.ngramVec=CAST($a AS FLOAT[512]),n.semanticVec=CAST($b AS FLOAT[256])',
                id=id,a=lexical_ngram(text),b=next(encoded)['vector'])
    n=len(rows)
    # Reported stale, by version, never silently mixed into results.
    for method in ('ngram_vector','semantic_vector'):
        c=profile_coverage(k,method)
        assert c['stale_profiles']==n and c['stale_input_version']==n and c['available']==0,(method,c)
        assert any('previous profile input' in x for x in c['limitations']),c
        hits=k.search(QUERY,method,limit=10,verify=False)
        assert c['legacy_available']>0 and len(hits)==10,(method,c,hits)
        assert all(h['profile_input']==PREVIOUS_PROFILE_INPUT for h in hits),hits
    # Pending migration is coverage, not corruption.
    persona=[i for i,_,_ in rows if k.get(i)['source']['key']==PERSONAS][0]
    assert not [x for x in k.verify_record(persona) if x.startswith('candidate_')],k.verify_record(persona)
    assert k.maintain()['health']=='ok',k.maintain()
    # A wrong binding at the current version is still an integrity fault.
    with k.tx(): k.q('MATCH (n:JItem {id:$id}) SET n.candidateInput=$c',id=persona,c=PROFILE_MARKER+'0'*64)
    assert 'candidate_profile_stale' in k.verify_record(persona)
    with k.tx(): k.q('MATCH (n:JItem {id:$id}) SET n.candidateInput=n.logicalHash',id=persona)
    # Some positions migrate while others remain available. Cohorts use
    # separate ranks and expose their input version; no duplicate identity.
    with k.tx(): publish_profiles(k,k.get(persona))
    for method in ('ngram_vector','semantic_vector'):
        diag={}
        hits=k.search(QUERY,method,limit=10,verify=False,diagnostics=diag)
        assert {h['profile_input'] for h in hits}=={PROFILE_INPUT,PREVIOUS_PROFILE_INPUT},hits
        assert diag['migration_rank_fusion'] and len({h['id'] for h in hits})==len(hits)
        assert all('rank_score' in h for h in hits)
    # Model unavailable during backfill: n-gram re-derives, the v1 semantic
    # vector is dropped rather than carried into the new binding.
    saved={x:os.environ.pop(x) for x in ('JITK_LADYBUG_MODEL_PATH','JITK_LADYBUG_MODEL_DIGEST')}
    try:
        assert configured_model() is None
        settle(k)
        assert k.q('MATCH (n:JItem) WHERE n.active=true AND n.candidateInput=n.logicalHash AND n.semanticVec IS NOT NULL RETURN count(n)')==[[0]]
        assert profile_coverage(k,'ngram_vector')['stale_profiles']==0
        found,_=persona_hits(k,'ngram_vector'); assert found>=MIN_PERSONAS['ngram_vector'],found
    finally: os.environ.update(saved)
    # Model back: the existing backfill completes semantic re-derivation.
    settle(k)
    for method in ('ngram_vector','semantic_vector'):
        c=profile_coverage(k,method)
        assert c['stale_profiles']==0 and c['stale_input_version']==0 and c['pending']==0 and c['available']>0,(method,c)
    regression(k)
    # Every published profile equals a fresh v2 derivation, bound at v2.
    for id,ngram,semantic,binding,digest in k.q('MATCH (n:JItem) WHERE n.active=true AND n.candidateInput IS NOT NULL RETURN n.id,n.ngramVec,n.semanticVec,n.candidateInput,n.logicalHash'):
        assert binding==PROFILE_MARKER+digest
        a,b,_=expected_profiles(k.get(id),model)
        for stored,expected in ((ngram,a),(semantic,b)):
            assert (stored is None)==(expected is None),id
            if stored is not None: assert max(abs(x-y) for x,y in zip(stored,expected))<=2e-6,id
    assert k.maintain()['health']=='ok'

def main():
    assert os.environ.get('JITK_LADYBUG_MODEL_PATH'),'real local model required'
    with tempfile.TemporaryDirectory() as t:
        k=fixture(Path(t))
        try:
            settle(k)
            regression(k)
            previous_version(k)
        finally: k.close()
    print('PASS persona passages rank without path crowding; previous-version profiles qualified during migration, re-derived')

if __name__=='__main__':main()
