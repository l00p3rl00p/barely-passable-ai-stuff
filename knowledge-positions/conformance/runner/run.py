"""Shared, target-independent UKC conformance runner (requirements.md:11 and :40).

usage:
  run.py --target targets/<name>.json --fixture fixtures/<name> [--fixture ...]
         --set binary=PATH --set anchor=PATH [--set commit=SHA] --work DIR --out REPORT.json [--capture]

Each fixture is run in a fresh disposable home through the target's MCP entry point only. The
runner computes canonical identities itself (UKC-ID-1, core/identity.md:12-14) and compares them
with what the target returns. --capture writes a fixture's frozen expectations once; it refuses to
overwrite them. Exit status is non-zero when any check fails.
"""
import argparse, asyncio, copy, hashlib, json, os, shutil, sys, tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from mcp_stdio import open_session, raw_session  # noqa: E402

SECRET_FIELDS = {'database_binding'}  # owner binding proofs are never written to a report


def sha(b): return hashlib.sha256(b).hexdigest()


def canon(o):
    """Compact UTF-8 JSON with literal non-ASCII (UKC-ID-1 step 2)."""
    return json.dumps(o, ensure_ascii=False, separators=(',', ':'))


def ukc_id(arr):
    """UKC-ID-1: sha256 of the encoded six-string array, prefixed ukc:v1:."""
    enc = canon(arr).encode('utf-8')
    return 'ukc:v1:' + sha(enc), enc


def fill(o, vals):
    """Substitute {name} placeholders in every string of an adapter template."""
    if isinstance(o, str):
        for k, v in vals.items(): o = o.replace('{' + k + '}', str(v))
        return o
    if isinstance(o, list): return [fill(x, vals) for x in o]
    if isinstance(o, dict): return {k: fill(v, vals) for k, v in o.items()}
    return o


def scrub(o, home):
    """Remove owner binding proofs and signed receipt ids; replace the disposable home path."""
    if isinstance(o, dict):
        if isinstance(o.get('assets'), list):  # OKF asset bodies: kept as count and hash, the run compares them
            o = dict(o, assets={'count': len(o['assets']), 'sha256': sha(canon(o['assets']).encode())})
        return {k: ('<signed receipt redacted>' if k == 'retrieval_id' and v else scrub(v, home))
                for k, v in o.items() if k not in SECRET_FIELDS}
    if isinstance(o, list): return [scrub(x, home) for x in o]
    if isinstance(o, str): return o.replace(home, '<HOME>')
    return o


# What a passing check proves (watchdog #29): only 'independent' checks recompute a value from the
# fixture without trusting the target. The others are named for what they are.
CLASSES = [
    ('independent', ('UKC-ID-1 recomputed', 'authority and version', 'resolved bytes equal', 'input blobs match',
                     'source record found by computed ID')),
    ('consistency', ('encoder input hash recomputed', 'records identical after export/import',
                     'vector dimensions match values', 'stored vector values identical after export/import')),
    ('drift', ('matches frozen expectation',)),
    ('target_self_report', ('target verifies stored observation', 'relations complete')),
]


def check_class(name):
    for cls, prefixes in CLASSES:
        if name.startswith(prefixes): return cls
    return 'outcome'  # the target reported the expected outcome for an operation


class Checks:
    def __init__(self): self.items = []

    def add(self, name, ok, detail=None):
        self.items.append({'check': name, 'class': check_class(name), 'result': 'pass' if ok else 'fail', 'detail': detail})
        return ok

    def info(self, name, detail): self.items.append({'check': name, 'result': 'recorded', 'detail': detail})

    @property
    def failed(self): return [c for c in self.items if c['result'] == 'fail']


async def run_fixture(target, settings, fdir, work, capture):
    spec = json.loads((fdir / 'fixture.json').read_text())
    exp = spec.get('expected')
    authority = spec['authority']
    ck = Checks()

    # Inputs: original blobs are verified before anything runs (fail closed if checkout changed bytes).
    src = fdir / 'source'
    blobs = {p.relative_to(src).as_posix(): p.read_bytes() for p in sorted(src.rglob('*')) if p.is_file()}
    files = [{'source_key': k, 'sha256': sha(b), 'bytes': len(b)} for k, b in blobs.items()]
    if 'files' in spec:
        if not ck.add('input blobs match the fixture hashes', files == spec['files'], {'found': files}):
            return spec, ck, {}, []

    home = tempfile.mkdtemp(prefix=f'ukc-{fdir.name}-', dir=work)
    root = os.path.join(home, 'originals')
    shutil.copytree(src, root)  # the target may write beside originals; never into conformance/
    vals = dict(settings, home=home, root=root, authority=authority)
    for step in target.get('prepare', []):
        s = fill(step, vals); os.makedirs(os.path.dirname(s['to']), exist_ok=True); shutil.copy2(s['copy'], s['to'])
    T = target['tools']; scope = fill(target['scope'], vals)
    env = dict(os.environ, **fill(target['env'], vals))
    out = {'source_files': files}

    async with open_session(fill(target['command'], vals), fill(target['args'], vals), env) as s:
        out['protocol'] = s.protocol

        async def op(name, args=None, why=None):
            a = dict(args or {})
            if name not in ('create', 'capabilities'): a.setdefault('scope', scope)
            return await s.call(T[name], a, why)

        r = await op('create', fill(target['create_args'], vals), 'isolated database for this fixture')
        ck.add('create completed', r.get('outcome') == 'completed', r.get('errors'))
        r = await op('scan', None, 'admit the original blobs')
        ck.add('scan completed', r.get('outcome') == 'completed', r.get('errors'))
        r = await op('enrich_deterministic', None, 'touch-1 profiles before records are read')
        ck.add('deterministic enrichment completed', r.get('outcome') == 'completed', r.get('errors') or (r.get('data') or {}).get('receipt'))

        # Logical records: start from independently computed source IDs, then enumerate positions.
        records, id_inputs = {}, {}
        for k, b in blobs.items():
            sid, _ = ukc_id(['ukc/1', authority, k, 'sha256:' + sha(b), 'source', 'source'])
            r = await op('get', {'id': sid}, f'source record by its independently computed ID ({k})')
            ck.add(f'source record found by computed ID: {k}', r.get('outcome') == 'completed', r.get('errors'))
            e = fill(target['enumerate_by_source'], {'source_key': k})
            r = await op(e['tool'], e['args'], f'enumerate positions of {k}')
            for hit in (r.get('data') or {}).get('results', []):
                records.setdefault(hit['id'], None)
            records.setdefault(sid, None)
        for rid in sorted(records):
            r = await op('get', {'id': rid})
            rec = (r.get('data') or {}).get('record')
            if not rec or rec['source']['key'] not in blobs: records.pop(rid); continue
            records[rid] = rec
        for rid, rec in records.items():
            arr = [rec['schema'], rec['source']['authority'], rec['source']['key'], rec['source']['version'], rec['kind'], rec['unit_key']]
            cid, enc = ukc_id(arr)
            id_inputs[rid] = {'id_input': arr, 'id_input_utf8_hex': enc.hex(), 'id_input_sha256': sha(enc), 'computed_id': cid}
            ck.add(f'UKC-ID-1 recomputed: {rid}', cid == rid, None if cid == rid else {'computed': cid})
            ck.add(f'authority and version: {rid}', arr[1] == authority and arr[3] == 'sha256:' + sha(blobs[arr[2]]), arr[1:4])
            ck.add(f'relations complete: {rid}', rec.get('relations_truncated') is False)
        out['canonical_ids'] = id_inputs
        out['logical_records'] = records
        rels = sorted({canon({k: x.get(k) for k in ('subject', 'predicate', 'target', 'origin', 'qualification', 'order')})
                       for rec in records.values() for x in rec.get('relations', [])})
        out['relations'] = [json.loads(x) for x in rels]

        # Parser observations and native attributes, verified by the target and hashed by the runner.
        obs = {}
        for rid, rec in records.items():
            oid = ((rec.get('native') or {}).get('observation_id'))
            if not oid or oid in obs: continue
            r = await op('observation', {'id': rid}, 'exact native observation')
            d = r.get('data') or {}
            obs[oid] = {'payload_sha256': sha(canon(d.get('observation')).encode()), 'observation': d.get('observation'),
                        'target_verification': d.get('verification')}
            ck.add(f'target verifies stored observation: {oid}', (d.get('verification') or {}).get('matches_recorded') is True)
        out['observations'] = obs

        # Exact resolved source bytes, compared with the original blob (whole source and each known span).
        resolved = {}
        for rid, rec in records.items():
            span = (rec.get('location') or {}).get('span')
            if rec['kind'] != 'source' and not span: continue
            r = await op('resolve', {'id': rid})
            t = ((r.get('data') or {}).get('source') or {}).get('text')
            blob = blobs[rec['source']['key']]
            want = blob if rec['kind'] == 'source' else blob[span[0]:span[1]]
            got = t.encode('utf-8') if isinstance(t, str) else None
            resolved[rid] = {'span': span, 'sha256': sha(got) if got is not None else None, 'text': t}
            ck.add(f'resolved bytes equal the original: {rid}', got == want, None if got == want else r.get('errors'))
        out['resolved'] = resolved

        # Stored vector values, when the adapter declares how to read them (Req-11/40 vector clause).
        # Read-only; the runner compares values, not encoders: dimensions agree with the values,
        # and the values survive export/import unchanged (checked after import below).
        vv = target.get('vector_values')

        async def read_vectors():
            got = {}
            for rid in sorted(records):
                a = dict(fill(vv['args'], {}), id=rid)
                r = await op(vv['tool'], a, 'stored vector values')
                cur = r.get('data') or {}
                for k in vv['path'].split('.'): cur = (cur or {}).get(k) if isinstance(cur, dict) else None
                got[rid] = cur or []
            return got
        vectors_before = await read_vectors() if vv else None
        if vv:
            for rid, profs in vectors_before.items():
                for pr in profs:
                    if pr.get('status') == 'recorded':
                        ck.add(f"vector dimensions match values: {rid} {pr.get('method')}", pr.get('dimensions') == len(pr.get('values') or []))

        # Export/import verification: export, clear projections, import, compare, repeat.
        ids = sorted(records)
        assets = []
        for i in range(0, len(ids), target.get('export_max_ids', len(ids)) or 1):
            r = await op('export_okf', {'ids': ids[i:i + target.get('export_max_ids', len(ids))]})
            ck.add(f'export batch {i}', r.get('outcome') == 'completed', r.get('errors'))
            assets += (r.get('data') or {}).get('assets', [])
        r = await op('reset_all', {'confirm': True}, 'clear projections; originals untouched')
        ck.add('reset_all completed', r.get('outcome') == 'completed', r.get('errors'))
        r1 = await op('import_okf', {'assets': assets})
        ck.add('import completed', r1.get('outcome') == 'completed', r1.get('errors'))
        same = []
        for rid in ids:
            r = await op('get', {'id': rid})
            same.append(((r.get('data') or {}).get('record')) == records[rid])
        ck.add('records identical after export/import', all(same), {'identical': sum(same), 'of': len(same)})
        if vv:
            vectors_after = await read_vectors()
            ck.add('stored vector values identical after export/import', vectors_after == vectors_before,
                   {'records': len(vectors_before), 'recorded_profiles': sum(1 for p in vectors_before.values() for x in p if x.get('status') == 'recorded')})
        r2 = await op('import_okf', {'assets': assets})
        ck.add('repeat import is a no_op', r2.get('outcome') == 'no_op', r2.get('errors'))
        r3 = await op('enrich_deterministic', None, 'imported records accept deterministic maintenance')
        ck.add('deterministic enrichment after import is completed or no_op', r3.get('outcome') in ('completed', 'no_op'),
               r3.get('errors') or ((r3.get('data') or {}).get('receipt') or {}).get('failures'))
        out['export_import'] = {'assets': len(assets), 'assets_sha256': sha(canon(assets).encode()),
                                'first_import': (r1.get('data') or {}).get('receipt'), 'repeat_import': (r2.get('data') or {}).get('receipt')}

        # Vector space: what the target declares, and the encoder input it reports per record.
        cap = await op('capabilities', None, 'declared vector spaces')
        cd = cap.get('data') or {}
        vec = {}
        for rid in ids:
            rec = records[rid]
            p = rec.get('proximity') or {}
            if p.get('status') != 'known': continue
            vin = fill(target['vector_input'], {'key': rec['source']['key'], 'name': (rec.get('values') or {}).get('name') or '',
                                                'lexical': (rec.get('values') or {}).get('lexical') or ''})
            vec[rid] = dict(p, runner_input_sha256=sha(vin.encode()))
            ck.add(f'encoder input hash recomputed: {rid}', p.get('input_sha256') == sha(vin.encode()))
        ck.add('at least one record has a known vector space', bool(vec))
        out['vector_space'] = {'declared_profiles': cd.get('profiles'), 'metrics': cd.get('vector_metrics'), 'records': vec,
                               'limit': ('vector values read through ' + vv['tool'] + '; the runner compares values across export/import and with declared dimensions; it does not re-run encoders')
                               if vv else 'vector values are not exposed through MCP; the runner checks space, dimensions, encoder and input hash only'}
        if vv:
            out['vector_values'] = {rid: [{'method': x.get('method'), 'status': x.get('status'), 'dimensions': x.get('dimensions'),
                                           'values_sha256_runtime': x.get('values_sha256'), 'values_sha256_runner': sha(canon(x.get('values')).encode()) if x.get('values') is not None else None}
                                          for x in profs] for rid, profs in vectors_before.items()}

        # Compare with the fixture's frozen expectations (or capture them once).
        got = {'files': files, 'authority': authority,
               'records': {rid: {'kind': rec['kind'], 'unit_key': rec['unit_key'], 'span': (rec.get('location') or {}).get('span'),
                                 **{k: id_inputs[rid][k] for k in ('id_input', 'id_input_utf8_hex', 'id_input_sha256')}}
                           for rid, rec in sorted(records.items())},
               'relations': out['relations'],
               'observations': {k: v['payload_sha256'] for k, v in sorted(obs.items())},
               'resolved_sha256': {k: v['sha256'] for k, v in sorted(resolved.items())}}
        if exp is None:
            ok = capture and not ck.failed
            ck.info('expectations', 'captured from this run' if ok else 'none frozen; nothing compared' + (' (capture refused: checks failed)' if capture else ''))
            if ok:
                spec['files'] = files
                spec['expected'] = got
                spec['expected_provenance'] = {'captured_from': target['target'], 'binary_sha256': settings.get('binary_sha256'),
                                               'commit': settings.get('commit'),
                                               'note': 'IDs are checked by the runner from their six input strings; kind and unit_key are the shared extractor contract as observed'}
                (fdir / 'fixture.json').write_text(json.dumps(spec, indent=1, ensure_ascii=False) + '\n')
        else:
            for k in ('authority', 'records', 'relations', 'observations', 'resolved_sha256'):
                ck.add(f'matches frozen expectation: {k}', got[k] == exp[k])
        calls = s.log
    return spec, ck, scrub(out, home), scrub(calls, home)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--target', required=True); ap.add_argument('--fixture', action='append', required=True)
    ap.add_argument('--set', action='append', default=[]); ap.add_argument('--work', required=True)
    ap.add_argument('--out', required=True); ap.add_argument('--capture', action='store_true')
    a = ap.parse_args()
    target = json.loads(Path(a.target).read_text())
    settings = dict(x.split('=', 1) for x in a.set)
    missing = [k for k in target.get('required_settings', {}) if k not in settings]
    if missing: sys.exit(f'missing --set {missing}')
    live = os.path.realpath(os.path.expanduser('~/jitk'))
    for k in ('anchor', 'binary'):
        if k in settings and os.path.realpath(settings[k]).startswith(live): sys.exit(f'refused: {k} is under ~/jitk')
    if os.path.realpath(a.work).startswith(live): sys.exit('refused: work dir under ~/jitk')
    if 'binary' in settings: settings['binary_sha256'] = sha(Path(settings['binary']).read_bytes())
    os.makedirs(a.work, exist_ok=True)

    # One raw protocol handshake, recorded for the report (probe.py logic).
    vals = dict(settings, home=tempfile.mkdtemp(prefix='ukc-probe-', dir=a.work))
    for step in target.get('prepare', []):
        s = fill(step, vals); os.makedirs(os.path.dirname(s['to']), exist_ok=True); shutil.copy2(s['copy'], s['to'])
    hs = raw_session(fill(target['command'], vals), fill(target['args'], vals), dict(os.environ, **fill(target['env'], vals)),
                     '2025-11-25', [('ping', None, True)])
    init = (hs[0]['reply'] or {}).get('result') or {}

    report = {'runner': 'knowledge-positions/conformance/runner/run.py', 'target': target,
              'settings': {k: (os.path.basename(v) if k in ('binary', 'anchor') else v) for k, v in settings.items()},
              'handshake': {'protocolVersion': init.get('protocolVersion'), 'serverInfo': init.get('serverInfo')},
              'fixtures': {}}
    failed = 0
    for f in a.fixture:
        spec, ck, out, calls = asyncio.run(run_fixture(target, settings, Path(f), a.work, a.capture))
        failed += len(ck.failed)
        report['fixtures'][Path(f).name] = {'authority': spec['authority'], 'checks': ck.items, 'outputs': out, 'calls': calls,
                                            'summary': {'checks': len(ck.items), 'failed': len(ck.failed)}}
        print(f'{Path(f).name}: {len(ck.items)} checks, {len(ck.failed)} failed')
        for c in ck.failed: print('  FAIL', c['check'], json.dumps(c['detail'], ensure_ascii=False)[:300])
    by = {}
    for fx in report['fixtures'].values():
        for c in fx['checks']:
            if c['result'] == 'recorded': continue
            b = by.setdefault(c['class'], {'pass': 0, 'fail': 0}); b[c['result']] += 1
    report['summary'] = {'fixtures': len(a.fixture), 'failed_checks': failed, 'outcome': 'pass' if failed == 0 else 'fail',
                         'checks_by_class': by,
                         'class_meaning': {'independent': 'recomputed from fixture bytes without trusting the target',
                                           'consistency': 'target outputs agree with each other or with a target-documented encoder input',
                                           'drift': 'matches expectations captured earlier from this same kit',
                                           'target_self_report': 'the target asserts it (verification flag, truncation flag)',
                                           'outcome': 'the operation returned the expected outcome'}}
    Path(a.out).parent.mkdir(parents=True, exist_ok=True)
    Path(a.out).write_text(json.dumps(report, indent=1, ensure_ascii=False) + '\n')
    sys.exit(1 if failed else 0)


if __name__ == '__main__':
    main()
