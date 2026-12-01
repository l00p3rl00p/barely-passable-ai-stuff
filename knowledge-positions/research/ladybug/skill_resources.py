"""Release-owned skill distribution; no database or network access."""
from pathlib import Path
from hashlib import sha256

ROOT = Path(__file__).resolve().parent / 'skills'
FILES = {
    'jitk': ('SKILL.md', 'README.md', 'jitk.md', 'append-to-skill.sh'),
    'jitk-ladybug': ('SKILL.md', 'references/capture.md', 'references/operations.md'),
}
REQUIRES = {'jitk': [], 'jitk-ladybug': ['jitk']}

def skill_manifest():
    result = []
    for name, paths in FILES.items():
        files = []
        for path in paths:
            raw = (ROOT / name / path).read_bytes()
            files.append({'path': path, 'uri': f'jitk://skills/{name}/{path}',
                          'sha256': sha256(raw).hexdigest()})
        dependency_digests = [entry['digest'] for entry in result if entry['name'] in REQUIRES[name]]
        digest = sha256(''.join([*dependency_digests, *(f['sha256'] for f in files)]).encode()).hexdigest()
        result.append({'name': name, 'requires': REQUIRES[name], 'files': files,
                       'digest': digest, 'resonance_cue': f'skill:{name}:{digest}'})
    return result

def read_skill(uri):
    for entry in skill_manifest():
        for file in entry['files']:
            if file['uri'] == uri:
                return (ROOT / entry['name'] / file['path']).read_text(encoding='utf-8')
    raise ValueError('unknown skill resource')

def skill_bundle(name):
    if name == 'ladybug-skill':
        return [ENGINE_SKILL]
    manifest = skill_manifest()
    if name not in FILES:
        raise ValueError('unknown skill')
    names = [*REQUIRES[name], name]
    return [{**entry, 'files': [{**f, 'content': read_skill(f['uri'])} for f in entry['files']]}
            for entry in manifest if entry['name'] in names]

# The upstream database skill is a reference, not a JITK dependency or permission.
ENGINE_SKILL = {
    'name': 'ladybug-skill',
    'distribution': 'upstream-reference',
    'source': 'https://github.com/LadybugDB/ladybug-skill',
    'skill_url': 'https://github.com/LadybugDB/ladybug-skill/blob/main/SKILL.md',
    'requires': [],
    'when': 'Explicitly authorized native LadybugDB development, driver integration or isolated engine diagnostics.',
    'boundary': 'Not for ordinary JITK retrieval, maintenance, or direct access to the live JITK database. Does not grant authorization.',
}

def skill_discovery():
    return [
        {'name': 'jitk', 'when': 'Knowledge discovery, context gathering or evidence verification beyond current context.', 'requires': [], 'distribution': 'native'},
        {'name': 'jitk-ladybug', 'when': 'Using or managing the actual Ladybug JITK implementation; load jitk first if needed.', 'requires': ['jitk'], 'distribution': 'native'},
        ENGINE_SKILL,
    ]

def guidance(op, outcome, data, errors):
    """Only offer a short, actionable pointer at an actual decision boundary."""
    if op in ('search', 'answer', 'neighbors') and (
        outcome == 'partial' or (outcome == 'completed' and ((op == 'search' and not data.get('results')) or (op == 'answer' and data.get('answer', {}).get('value') == [])))
    ):
        return {'name': 'jitk', 'reason': 'Check coverage and alternate evidence routes; do not treat a bounded or empty result as proof of absence.', 'via': 'native_skill_ladybug'}
    if op in ('scan','rescan','maintain','reset_knowledge','reset_enrichment','reset_all','rebuild',
              'list_databases','create_database','register_database','enrich','resonance_reinforce') and (
        outcome in ('failed','blocked','partial','unknown') or op == 'maintain' and data.get('findings')
    ):
        return {'name': 'jitk-ladybug', 'reason': 'Check the actual scope, permissions, lifecycle and supported recovery workflow; do not bypass the MCP.', 'via': 'native_skill_ladybug'}
    return None
