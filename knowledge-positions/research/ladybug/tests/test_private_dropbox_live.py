"""Opt-in live acceptance: an actual Dropbox revision, real shared MCP and native DB.

No fixtures, mock provider or extractor. Run only after provisioning the intended DB's
owner-only Dropbox read credentials and admission token. This deliberately admits the
specified original, in reference mode, into the selected database. It never writes Dropbox.
"""
import argparse
import base64
import hashlib
import json
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import httpx2 as httpx
from remote_sources import dropbox_locator, locator, dropbox_credentials
from shared_service import database_binding, token_for


def run(db, port, source):
    file_id, rev, name = dropbox_locator(source)
    key = locator(source)
    # Verify the exact operator's provider authorization before touching native state.
    config = dropbox_credentials(db, file_id)
    denied_id = 'id:jitk-test-unapproved'
    while denied_id in config['allowed_file_ids']:
        denied_id += '-next'
    del config
    consumer = token_for(db)
    admission = token_for(db, admission=True)
    assert consumer != admission
    binding = database_binding(db)
    with httpx.Client(trust_env=False, timeout=600) as client:
        def rpc(method, params=None, *, token=consumer, bind=binding, status=200):
            headers = {'Authorization': 'Bearer ' + token,
                       'X-JITK-Database-Binding': bind,
                       'Accept': 'application/json, text/event-stream',
                       'MCP-Protocol-Version': '2025-03-26'}
            message = {'jsonrpc': '2.0', 'id': 1, 'method': method}
            if params is not None:
                message['params'] = params
            response = client.post(f'http://127.0.0.1:{port}/mcp', headers=headers, json=message)
            assert response.status_code == status, (method, response.status_code)
            if status != 200:
                return
            envelope = response.json()
            assert 'result' in envelope, (method, envelope.get('error', {}).get('code'))
            return envelope['result']

        def call(name, args, token=consumer):
            result = rpc('tools/call', {'name': name + '_ladybug', 'arguments': args}, token=token)
            assert 'structuredContent' in result, (name, 'missing canonical envelope')
            return result['structuredContent']

        init = {'protocolVersion': '2025-03-26', 'capabilities': {},
                'clientInfo': {'name': 'live-reference-acceptance', 'version': '1'}}
        rpc('initialize', init, token='invalid', status=401)
        rpc('initialize', init, token=admission, bind='wrong-database-binding', status=403)
        for token in (consumer, admission):
            identity = rpc('initialize', init, token=token)['serverInfo']
            assert identity['name'] == 'just-in-time-knowledge-ladybug'
        consumer_tools = {x['name'] for x in rpc('tools/list')['tools']}
        granted_tools = {x['name'] for x in rpc('tools/list', token=admission)['tools']}
        assert granted_tools - consumer_tools == {'scan_ladybug', 'rescan_ladybug'}
        assert consumer_tools <= granted_tools
        projects = call('list_projects', {})['data']
        assert projects['database'] == db.name
        assert len(projects['projects']) == 1
        scope = {'project': projects['projects'][0]['project']}
        args = {'scope': scope, 'sources': [source], 'source_mode': 'reference'}
        denied = call('scan', args)
        assert denied['outcome'] == 'blocked' and denied['errors'][0]['code'] == 'unauthorized'
        for invalid in ({'scope': scope}, {'scope': scope, 'sources': ['.']},
                        {**args, 'scope': {'project': 'wrong-project'}}):
            refused = call('scan', invalid, admission)
            assert refused['outcome'] in ('failed', 'blocked')
        other = call('scan', {**args, 'sources': [source.replace(file_id, denied_id, 1)]}, admission)
        assert other['outcome'] not in ('completed', 'no_op')
        assert other.get('data', {}).get('receipt', {}).get('failures', [{}])[0].get('error') == 'source_inaccessible'
        # This call is intentionally authorized and can add knowledge to the selected DB.
        admitted = call('scan', args, admission)
        receipt = admitted.get('data', {}).get('receipt', {})
        assert admitted['outcome'] in ('completed', 'no_op') and receipt.get('completion'), (
            'admission failed', [e.get('code') for e in admitted.get('errors', [])],
            [e.get('error') for e in receipt.get('failures', [])])
        assert receipt['sources_completed'] == 1
        rows = call('list_sources', {'scope': scope})['data']['sources']
        matches = [r for r in rows if r['key'] == key]
        assert len(matches) == 1
        row = matches[0]
        assert row['state'] == 'admitted' and row['mode'] == 'reference' and row['count'] > 0
        assert (row['provider_file_id'], row['provider_revision'], row['provider_filename']) == (file_id, rev, name)
        assert row['locator'] == source
        # Actual subsequent calls use the consumer credential and re-read original bytes.
        search = call('search', {'scope': scope, 'method': 'structural', 'query': key,
                                 'options': {'kind': 'source', 'limit': 1}})
        hits = search['data']['results']
        assert len(hits) == 1 and hits[0]['currency'] == 'exact'
        item_id = hits[0]['id']
        # Filename is provider metadata, not extracted/generated document content.
        exact = call('search', {'scope': scope, 'method': 'exact', 'query': name,
                               'options': {'kind': 'source', 'limit': 1}})
        assert exact['data']['results'][0]['id'] == item_id
        record = call('get', {'scope': scope, 'id': item_id})['data']['record']
        assert record['source']['version'] == row['version']
        assert record['values']['name'] == name
        resolved = call('resolve', {'scope': scope, 'id': item_id})['data']['source']
        raw = base64.b64decode(resolved['bytes_base64'], validate=True)
        assert 'sha256:' + hashlib.sha256(raw).hexdigest() == row['version']
        size = len(raw)
        del raw, resolved
        assert record['native']['parser'].startswith('jitk-extractor-0.1.0@')
        # Bounded native retrieval, not a transfer of the multi-hundred-MB full
        # parser observation. Office XML positions have native node identity
        # rather than invented original ZIP byte spans.
        if name.lower().endswith('.docx'):
            node_hits=call('search', {'scope':scope,'method':'structural','query':key,
                                     'options':{'kind':'office_xml_node','limit':1}})['data']['results']
            assert len(node_hits)==1
            native=call('get', {'scope':scope,'id':node_hits[0]['id']})['data']['record']
            assert native['kind']=='office_xml_node'
            assert native['source']['version']==row['version']
            assert native['native']['parser']==record['native']['parser']
            assert isinstance(native['native']['value'],dict) and 'id' in native['native']['value']
            assert native['location']['status']=='unknown' and native['location']['span'] is None
            del native
        repeat = call('rescan', args, admission)
        assert repeat['outcome'] == 'no_op' and repeat['data']['receipt']['completion']
        print(json.dumps({'outcome': 'PASS', 'database': db.name, 'provider': 'dropbox',
                          'mode': 'reference', 'source_version': row['version'], 'original_bytes': size,
                          'native_records': row['count'], 'consumer_denied': True,
                          'wrong_binding_denied': True, 'subsequent_original_resolution': True,
                          'idempotent_rescan': True}))


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--db', type=Path, required=True, help='Exact existing database path')
    parser.add_argument('--port', type=int, required=True, help='Existing shared native MCP port')
    parser.add_argument('--source', required=True, help='Exact private Dropbox ID/rev/name locator (no credentials)')
    args = parser.parse_args()
    run(args.db.expanduser().resolve(strict=True), args.port, args.source)
