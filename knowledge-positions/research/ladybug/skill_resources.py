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
        digest = sha256(''.join(f['sha256'] for f in files).encode()).hexdigest()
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
    manifest = skill_manifest()
    if name not in FILES:
        raise ValueError('unknown skill')
    names = [*REQUIRES[name], name]
    return [{**entry, 'files': [{**f, 'content': read_skill(f['uri'])} for f in entry['files']]}
            for entry in manifest if entry['name'] in names]
