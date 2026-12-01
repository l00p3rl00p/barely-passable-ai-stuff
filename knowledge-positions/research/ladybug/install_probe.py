"""Verify the installed shared MCP's actual ranked retrieval, not corpus acceptance."""
import hashlib


def verified_hit(hit):
    if not isinstance(hit, dict) or hit.get('currency') != 'exact':
        return False
    evidence = hit.get('evidence')
    if not isinstance(evidence, dict) or not isinstance(evidence.get('text'), str):
        return False
    raw = evidence['text'].encode('utf-8')
    span = evidence.get('byte_span')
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
        raise RuntimeError('Shared MCP retrieval failed: operation errors or missing result data; inspect live MCP')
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


async def probe(binary, port):
    import os
    from mcp import ClientSession, StdioServerParameters
    from mcp.client.stdio import stdio_client
    async with stdio_client(StdioServerParameters(command=binary, args=['shared-proxy', port], env=dict(os.environ))) as (r, w):
        async with ClientSession(r, w) as session:
            await session.initialize()
            projects = await session.call_tool('list_projects_ladybug', {})
            if projects.is_error or not projects.structured_content or projects.structured_content.get('outcome') != 'completed':
                raise RuntimeError('Shared MCP project discovery failed')
            project = projects.structured_content['data']['projects'][0]['project']
            result = await session.call_tool('search_ladybug', {'scope': {'project': project}, 'query': 'installation verification', 'method': 'ranked'})
            print(retrieval_message(result))


if __name__ == '__main__':
    import asyncio
    import sys
    asyncio.run(probe(sys.argv[1], sys.argv[2]))
