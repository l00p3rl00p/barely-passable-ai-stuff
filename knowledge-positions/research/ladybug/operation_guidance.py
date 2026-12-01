"""Target-independent operation intent; Ladybug supplies live scope and availability."""
from difflib import get_close_matches


def guide(seam, intent, target=None):
    k = seam.k
    scope = seam.project()
    choices = []
    def choice(label, op, effect, preserved, args=None):
        available = seam.availability(op)
        base = {**({'scope': scope} if op != 'capabilities' else {}), **(args or {})}
        if op in {'reset_enrichment', 'resonance_reset', 'reset_knowledge', 'reset_all', 'rebuild'}:
            base['confirm'] = False
        choices.append({'number': len(choices)+1, 'label': label, 'operation': op+'_ladybug',
                        'effect': effect, 'preserves': preserved, 'arguments': base,
                        'availability': available, 'requires_explicit_confirmation': 'confirm' in base})
    if intent in ('reset', 'replace'):
        choice('Rewind enrichment', 'reset_enrichment', 'Clear derived enrichment and vectors, reset touches.',
               'Native source knowledge, durable accepted discoveries and resonance.')
        choice('Forget learned use', 'resonance_reset', 'Clear resonance for selected records or entire bound project.',
               'Source knowledge and accepted discoveries.')
        choice('Reconstruct knowledge', 'reset_knowledge', 'Re-read and rebuild selected sources or the bound project; report unresolved findings.',
               'Authoritative sources, durable accepted discoveries; reconcile learned use.')
        choice('Clear derived database knowledge', 'reset_all', 'Clear native projections, receipts, and learned use; do not rescan automatically.',
               'Authoritative source files, durable accepted discoveries and a source inventory.')
        if intent == 'replace':
            choice('Rebuild with supplied accepted discoveries', 'rebuild', 'Reconstruct explicitly selected sources and reconcile accepted discoveries.',
                   'Authoritative sources and durable discoveries.')
            choices[-1]['required_arguments'] = ['sources', 'accepted_findings']
        question = 'Which numbered action do you want? Confirm the exact database and selection before execution.'
        if not k.admin:
            question += ' This consumer connection can explain these actions; execution requires the authorized local administrative context.'
        return {'intent': intent, 'question': question, 'choices': choices, 'source_count': len(k.list_sources())}
    if intent in ('find', 'connect'):
        # Database names from other domains are only available to authorized local
        # management. A scoped HTTP bearer must not enumerate other domains.
        if seam.local_management:
            from database_management import list_databases
            rows = list_databases(k.dbpath)
            names = [row['name'] for row in rows]
            matches = [n for n in names if target and target.casefold() in n.casefold()]
            if target and not matches:
                matches = get_close_matches(target, names, n=len(names)) if names else []
            return {'intent': intent, 'question': 'Which existing database did you mean? Choose an exact name; no database will be created.',
                    'databases': rows, 'matches': matches, 'choices': []}
        from source_inventory import registered_sources
        sources = k.list_sources()
        keys = sorted({row['key'] for row in sources+registered_sources(k.dbpath,k.root,k.authority)})
        matches = [key for key in keys if target and target.casefold() in key.casefold()]
        if target and not matches:
            matches = get_close_matches(target, keys, n=len(keys)) if keys else []
        choice('List sources in this database', 'list_sources', 'Discover registered sources.', 'All knowledge.')
        return {'intent': intent, 'question': 'Is this a source in the bound database or another database? Choose a matching source or use local database discovery.',
                'matches': matches, 'available_sources': keys, 'source_count': len(keys), 'choices': choices,
                'local_database_discovery': 'jitk-ladybug databases',
                'limitation': 'This scoped HTTP connection cannot enumerate other databases.'}
    choice('Inspect actual capabilities', 'capabilities', 'Discover supported operations and requirements.', 'All knowledge.')
    choice('Inspect project status', 'status', 'Read current health and coverage.', 'All knowledge.')
    return {'intent': intent, 'question': 'What do you want to do: find, connect, reset, or replace?', 'choices': choices}
