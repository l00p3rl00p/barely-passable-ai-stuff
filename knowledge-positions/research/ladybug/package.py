#!/usr/bin/env python3
"""Assemble and optionally install the Ladybug release independent of cwd."""
import argparse
import shutil
import tempfile
from pathlib import Path
from update import FILES
from install import parser, execute

HERE = Path(__file__).resolve().parent


def package(source, output, generic_skill):
    source, output = Path(source).resolve(), Path(output).resolve()
    if output.exists():
        raise ValueError('Package output already exists.')
    output.mkdir(parents=True)
    for name in FILES + ('ACCESS.md', 'MCP-UPGRADE.md', 'IMPLEMENTATION.md', 'RUNBOOK.md'):
        shutil.copy2(source / name, output / name)
    for skill in (source / 'skills' / 'knowledge-positions-ladybug', Path(generic_skill)):
        if not (skill / 'SKILL.md').is_file():
            raise ValueError(f'Missing authoritative skill: {skill}')
        shutil.copytree(skill, output / 'skills' / skill.name, ignore=shutil.ignore_patterns('__pycache__', '*.pyc', '.git'))
    # Existing verified shared adapter build recipe, never substitute extractor code.
    adapter = output / 'native-adapter'
    adapter.mkdir()
    for name in ('build.sh', 'main.rs', 'Cargo.lock'):
        shutil.copy2(source / 'native-adapter' / name, adapter / name)


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('--output', type=Path, help='Optional reusable package directory; otherwise stage temporarily')
    p.add_argument('--package-only', action='store_true')
    a, remaining = p.parse_known_args()
    if a.package_only and (not a.output or remaining):
        p.error('--package-only requires --output and no installation arguments')
    args = None if a.package_only else parser().parse_args(remaining)
    generic = HERE.parents[1] / 'skills' / 'knowledge-positions'
    if a.output:
        package(HERE, a.output, generic)
        if args:
            execute(a.output, args)
    else:
        with tempfile.TemporaryDirectory(prefix='ladybug-package-') as tmp:
            release = Path(tmp) / 'release'
            package(HERE, release, generic)
            execute(release, args)


if __name__ == '__main__':
    main()
