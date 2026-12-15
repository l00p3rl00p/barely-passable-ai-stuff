"""Verify the installed shared MCP's actual ranked retrieval, not corpus acceptance."""
import hashlib
import asyncio
from time import monotonic


def verified_hit(hit):
    if not isinstance(hit, dict) or hit.get('currency') != 'exact':
        return False
    evidence = hit.get('evidence')
    if not isinstance(evidence, dict) or not isinstance(evidence.get('text'), str):
        return False
    raw = evidence['text'].encode('utf-8')
    span = evidence.get('byte_span')
    native=evidence.get('native_span')
    if isinstance(native,dict):
        pos=evidence.get('text_range_utf8_byte'); span=native.get('span')
        digest=lambda x: isinstance(x,str) and len(x)==64 and all(c in '0123456789abcdef' for c in x)
        pair=lambda x: isinstance(x,list) and len(x)==2 and all(type(n) is int for n in x) and 0<=x[0]<=x[1]
        return (bool(raw) and pair(pos) and pos[1]-pos[0]==len(raw) and pair(span)
                and native.get('basis') in ('native_parser_input','native_parser_output')
                and evidence.get('basis')==native.get('basis')
                and evidence.get('excerpt_sha256')==hashlib.sha256(raw).hexdigest()
                and all(digest(evidence.get(k)) for k in ('span_sha256','source_sha256','text_sha256'))
                and hit.get('source',{}).get('version')=='sha256:'+evidence['source_sha256'])
    return (
        bool(raw) and isinstance(span, list) and len(span) == 2
        and all(type(n) is int for n in span) and span[0] >= 0
        and span[1] - span[0] == len(raw)
        and evidence.get('span_sha256') == hashlib.sha256(raw).hexdigest()
    )


def retrieval_message(response):
    envelope = response.structured_content
    if response.is_error or not isinstance(envelope, dict):
        raise RuntimeError('Shared MCP retrieval failed: tool error or missing structured response')
    outcome = envelope.get('outcome')
    data = envelope.get('data')
    errors = envelope.get('errors')
    if not isinstance(data, dict) or errors != []:
        # Report bounded protocol error codes, not source paths, excerpts, or credentials.
        import re
        codes = sorted({e['code'] for e in errors
                        if isinstance(e, dict) and isinstance(e.get('code'), str)
                        and re.fullmatch(r'[a-z][a-z0-9_]{0,79}', e['code'])}) if isinstance(errors, list) else []
        state = outcome if outcome in ('completed','no_op','accepted','running','partial','failed','blocked','unsupported','unknown') else 'unavailable'
        raise RuntimeError(f'Shared MCP retrieval failed (outcome={state}; error_codes={",".join(codes) or "unavailable"}; data_present={isinstance(data, dict)}); inspect live MCP')
    coverage = data.get('coverage')
    hits = data.get('results')
    if not isinstance(coverage, dict) or not isinstance(hits, list):
        raise RuntimeError('Shared MCP retrieval failed: missing ranked search coverage or results')
    if outcome == 'completed' and coverage.get('complete') is True:
        return 'Shared MCP retrieval verified (search execution, not populated-corpus acceptance)'
    searched = coverage.get('sources_searched')
    considered = coverage.get('sources_considered')
    limitations = coverage.get('limitations')
    # Never print excerpts, locators, or credentials in installer diagnostics.
    limitations_text = ', '.join(limitations) if isinstance(limitations, list) and all(isinstance(x, str) for x in limitations) else 'unknown'
    if type(searched) is int and type(considered) is int and 0 <= searched <= considered:
        counts = f'{searched}/{considered} sources searched'
    else:
        counts = 'source counts unavailable'
    exact = sum(verified_hit(hit) for hit in hits)
    if (
        outcome == 'partial' and coverage.get('complete') is False
        and type(searched) is int and type(considered) is int and 0 < searched <= considered
        and exact > 0
    ):
        return (
            f'Shared MCP retrieval executed; PARTIAL coverage ({counts}, {exact} exact excerpts; '
            f'{limitations_text}). Installation connectivity verified; corpus acceptance NOT verified.'
        )
    raise RuntimeError(
        f'Shared MCP retrieval not verified (outcome={outcome!r}; {counts}; '
        f'{exact} exact excerpts; {limitations_text}). Inspect live source status; do not reset the database.'
    )


async def wait_ranked(session, args, timeout=600):
    """Poll the exact live read job; never restart the expensive search."""
    deadline=monotonic()+timeout
    result=await session.call_tool('search_ladybug',args)
    while not result.is_error and isinstance(result.structured_content,dict) and result.structured_content.get('outcome') in ('running','accepted'):
        envelope=result.structured_content
        pagination=envelope.get('data',{}).get('pagination',{})
        cursor=pagination.get('next_cursor')
        if not isinstance(cursor,str) or not cursor or envelope.get('scope')!=args['scope']:
            raise RuntimeError('Shared MCP retrieval returned an invalid running receipt')
        if monotonic()>=deadline:
            raise RuntimeError('Shared MCP retrieval is still running; inspect the existing native read operation, do not reset')
        delay=pagination.get('retry_after_seconds',2)
        await asyncio.sleep(min(5,max(.1,delay if isinstance(delay,(int,float)) else 2)))
        result=await session.call_tool('search_ladybug',{**args,'options':{**args.get('options',{}),'cursor':cursor}})
    return result

async def probe(binary, port, expected_space=None):
    import os
    from mcp import ClientSession, StdioServerParameters
    from mcp.client.stdio import stdio_client
    async with stdio_client(StdioServerParameters(command=binary, args=['shared-proxy', port], env=dict(os.environ))) as (r, w):
        async with ClientSession(r, w) as session:
            await session.initialize()
            capability = await session.call_tool('capabilities_ladybug', {})
            if capability.is_error or not capability.structured_content or capability.structured_content.get('outcome')!='completed':
                raise RuntimeError('Shared MCP capability verification failed')
            data=capability.structured_content.get('data',{})
            if expected_space:
                profiles=data.get('profiles',[])
                if not any(p.get('method')=='semantic_vector' and p.get('space')==expected_space and p.get('dimensions')==256 and p.get('available') is True for p in profiles):
                    raise RuntimeError('Shared MCP does not advertise the verified semantic profile')
                print('Shared MCP static semantic profile verified')
            # Verify the installed bound owner, not the first alphabetically
            # sorted project from a workspace-wide catalog.
            project=data.get('owner_project')
            if not isinstance(project,str) or not project.strip():
                raise RuntimeError('Shared MCP bound project authority missing')
            print(f'Shared MCP bound project: {project}')
            result = await wait_ranked(session, {'scope': {'project': project}, 'query': 'installation verification', 'method': 'ranked', 'options': {'limit': 5}})
            print(retrieval_message(result))


if __name__ == '__main__':
    import asyncio
    import sys
    asyncio.run(probe(sys.argv[1], sys.argv[2], sys.argv[3] if len(sys.argv)>3 else None))
