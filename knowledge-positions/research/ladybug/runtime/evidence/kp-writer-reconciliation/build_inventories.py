"""Build the Python/Rust KP-writer inventories and their reconciliation.

    python3 -I build_inventories.py <historical-python-ladybug-dir> <runtime-dir> <output-dir>

Python is read with the standard `ast`; Rust with ast-grep (Tree-sitter). No text-regex
substitute. The behaviour table below is the reviewed part: every writer function on both sides
and every Python guard must land in a behaviour, and every Rust reference and test name must
exist, or this script exits non-zero.
"""
import ast
import collections
import json
import pathlib
import re
import subprocess
import sys

PY_DIR, RT, OUT = (pathlib.Path(a).resolve() for a in sys.argv[1:4])

# --------------------------------------------------------------------------- behaviour table
# id: (name, classification, rust refs "file:fn", tests, disposition)
T = "writer_acceptance.rs"
B: dict[str, tuple[str, str, str, str, str]] = {}


def b(i: str, name: str, cls: str, rust: str, tests: str, note: str) -> None:
    B[i] = (name, cls, rust, tests, note)


b("B01", "Canonical UKC identity and compact JSON", "equivalent", "admit:dump text:identity",
  "corpus_read_back_and_repeat_admission", "oracle.py runs the historical functions on the same observations: 0 mismatches.")
b("B02", "Source version = SHA-256 of original bytes", "equivalent", "admit:admit_with",
  "corpus_read_back_and_repeat_admission", "Asserted per source on read-back.")
b("B03", "One source root plus parser unit crosswalk, native hierarchy and names", "equivalent", "admit:records",
  "corpus_read_back_and_repeat_admission", "Counts by kind, relations and names match the historical functions (oracle.py).")
b("B04", "Text/binary boundary for lexical values", "equivalent", "admit:records",
  "corpus_read_back_and_repeat_admission", "Only documented difference: Rust stores null where Python stored an empty string for binary/office text.")
b("B05", "Byte/character spans and source/span evidence hashes", "stronger", "admit:records admit:verify_unchanged",
  "dirty_state_is_refused_or_restored", "Python never re-proved spans on an unchanged receipt; Rust does.")
b("B06", "Author/machine/logical evolution hashes and ownership", "stronger", "admit:records admit:verify_unchanged admit:projection_mismatches enrich:recorded_machine_hash",
  "replay_accepts_and_preserves_enrichment replay_accepts_every_record_writer forged_name_or_author_hash_is_refused",
  "Replay proves identity, spans, lexical, names and the hash chain. Author hashes are protected by a per-source digest from admission; "
  "A store without a digest has every row checked, accepting only the two earlier forms (prior parser pin on the source position, empty lexical).")
b("B07", "Compact record packing and typed native value crosswalk", "equivalent", "admit:encode values:decode values:build admit:value_list",
  "corpus_read_back_and_repeat_admission export_import_byte_round_trip", 'Typed rows; export/import round trip is byte identical. The Python compact form does not exist in Rust, so its refusals have nothing to guard.')
b("B08", "Complete native observation storage and source_changed refusal", "equivalent", "admit:store_observation admit:parse",
  "corpus_read_back_and_repeat_admission source_keys_are_not_taken_over", "Bytes and observation are stored from one in-memory read.")
b("B09", "Native observation read-back / digest verification", "weaker", "obs_stream:stable_digest obs_stream:reparsed admit:verify_unchanged",
  "dirty_state_is_refused_or_restored",
  'Difference accepted by the owner, 2026-12-23. No write-time read-back: native-ingestion.md:54 forbids it (cookbook section 10 asks for first-write read-back: reviewer decision). Replay proves chunk count/contiguity and source text; the payload digest is verified only on demand (verify).')
b("B10", "Completion gate: incomplete extraction publishes nothing", "stronger", "admit:admit_with",
  "dirty_state_is_refused_or_restored", "Also refuses to overwrite an observation that active positions still reference.")
b("B11", "Unchanged-receipt shortcut", "stronger", "admit:replay admit:verify_unchanged admit:load_proofs admit:proof_digest",
  "dirty_state_is_refused_or_restored parser_pin_change_does_not_bless_dirty_state replay_accepts_every_record_writer forged_name_or_author_hash_is_refused",
  "Python returned unchanged on counts alone. Rust proves the rows and is faster than the previous Rust writer (1.26 s against 1.76 s, 123k positions); "
  "a store without digests pays about 11.5 s once.")
b("B12", "One native transaction publishes one source", "stronger", "db:begin db:commit admit:admit_with admit:admit_items",
  "killed_admission_leaves_previous_epoch_and_retry_succeeds", "Observation and positions commit together; a damaged same-version re-admission is re-proved before COMMIT.")
b("B13", "Batch writes; partial batch is never accepted", "equivalent", "admit:admit_items admit:write_edges",
  "corpus_read_back_and_repeat_admission", "UNWIND statements inside one transaction: a statement fails whole and rolls back. Python's COPY-warning check has no COPY to guard.")
b("B14", "Duplicate node prevention", "equivalent", "schema:create text:identity",
  "corpus_read_back_and_repeat_admission changed_and_returning_versions_stay_clean", "Primary key on canonical identity.")
b("B15", "Interrupted skeleton recovery without duplicate relations", "stronger", "admit:admit_items",
  "interrupted_skeletons_complete_without_duplicate_relations", "Skeleton containment edges are removed before rewrite.")
b("B16", "Preserve accepted enrichment on replay", "equivalent", "admit:admit_items admit:replay",
  "replay_accepts_and_preserves_enrichment", "Snapshot equality, including records and hashes.")
b("B17", "Version reconciliation: retire old, activate current, advance receipt", "equivalent", "admit:admit_items",
  "changed_and_returning_versions_stay_clean", "A/B alternation plus lexical search stays clean.")
b("B18", "Observed containment relations", "stronger", "admit:records admit:write_edges admit:edge_json admit:verify_unchanged",
  "dirty_state_is_refused_or_restored", 'Endpoints, child key, version, order, edge key and duplicate target re-proved. The one Python refusal without a counterpart guards edge data Rust derives from the stored edge.')
b("B19", "Relationship gap diagnosis and repair", "stronger", "admit:replay maintain:checks",
  "dirty_state_is_refused_or_restored", "Python reconcile/repair_observed_edges had no caller at d053c91; Rust runs it on every unchanged receipt and audits containment_missing.")
b("B20", "Cross-source Markdown links", "stronger", "admit:link_plan admit:link_write",
  "relinking_does_not_accumulate_relation_keys", "Stale relation_keys are dropped.")
b("B21", "Write serialization and single owner per database", "equivalent", "db:open touch1:writer mcp:dispatch",
  "killed_admission_leaves_previous_epoch_and_retry_succeeds", "Same <db>.lock flock as Python plus one in-process writer guard.")
b("B22", "Database file replaced while open", "equivalent", "db:connection db:file_identity",
  "own_files_and_replaced_database", "Every write connection checks device/inode.")
b("B23", "Database/source-root separation and scope binding", "equivalent", "admit:scan workspace:create workspace:route",
  "own_files_and_replaced_database", "Rust does not refuse a root containing the database; it never admits the database's own files and refuses such a root at creation. Python's configuration-mismatch refusals need a second copy of authority and root, which Rust does not keep.")
b("B24", "Source selection, scoping and symlink containment", 'weaker', "admit:scan admit:files tools:rescan",
  'a_selection_retargeted_while_queued_is_refused own_files_and_replaced_database corpus_read_back_and_repeat_admission', 'Difference accepted by the owner, 2026-12-23. Escapes, duplicates, overlaps and a selection retargeted while queued are refused. Not matched: Python refused directory selections and more than 50 remote sources; Rust accepts both.')
b("B25", "Source-key ownership: local vs remote, mode, pinned locator", 'weaker', "remote:guard remote:immutable_locator remote:scan admit:scan",
  "source_keys_are_not_taken_over", 'Difference accepted by the owner, 2026-12-23. Key ownership, mode and queued-selection refusals have counterparts. Not matched: per-request fetch budget and source admission authorization.')
b("B26", "Guarded remote acquisition", "weaker", "resolve:https_url resolve:fetch remote:scan",
  'an_extensionless_html_route_is_admitted_as_html an_extensionless_https_page_is_admitted_as_html',
  'Difference accepted by the owner, 2026-12-23. Locator, byte cap, framing and status refusals have counterparts, and an extensionless HTML route is now parsed as HTML (before, it was one raw text blob). Not matched: the authenticated GitHub fallback (owner: login is handed to the person).')
b("B27", "Authenticated remote adapters: Dropbox, configured owner reader, GitHub token", "missing", "resolve:login resolve:needs_login", "",
  'Difference accepted by the owner, 2026-12-23. Deliberately not rebuilt (owner decision: no Dropbox adapter; login is handed to the human). Nothing is written for such a source.')
b("B28", "Per-source failure containment and native timeout", "equivalent", "admit:scan admit:error_row db:query_timeout_ms",
  "dirty_state_is_refused_or_restored", "Timeout is bounded to 1..300000 ms; an invalid setting uses the 60 s default where Python refused to start.")
b("B29", "Transaction context, rollback and uncertain commit", "stronger", "db:begin db:commit db:uncertain ops:write_fault",
  "killed_admission_leaves_previous_epoch_and_retry_succeeds fault_wire", "Unacknowledged commit is reported as unknown_outcome.")
b("B30", "Checkpoint after repair", 'equivalent', "maintain:maintain", "",
  "Python recovered a 'committed, but the checkpoint failed' error with an explicit CHECKPOINT. On the current engine a real checkpoint failure is a warning: the commit succeeds, the data survives reopening and the next checkpoint works (a_failed_checkpoint_keeps_the_committed_write).")
b("B31", "Uncertain outcome after a lost acknowledgement", 'equivalent', "ops:write_fault db:commit",
  "lost_acknowledgement_resubmits_converge",
  'Python refused an unconfirmed request with unknown_outcome and reported it as unknown through status. Rust reports unknown_outcome, status by operation_id reads unknown until a resubmit, and the resubmit applies nothing twice (enrich stages, reinforce, three resets, import, scan through the server and by fault_wire). A repeated maintain apply changed nothing, though the injected fault does not reach its commit.')
b("B32", 'Missing source on rescan', 'stronger', 'tools:rescan reset:originals',
  'a_deleted_source_is_kept_and_reported',
  "Python pruned a deleted file's records. Rust keeps them unchanged (R-4.2, runtime/PHASE1-CONFORMANCE.md:36), rescan reports the file as missing, resolve returns source_inaccessible and verify fails it. Limits: ordinary search hits look the same as hits from present files (every candidate is labelled unverified), and plain scan does not mention the missing file.")
b("B33", "Accepted-finding reconciliation across source versions", 'equivalent', "admit:rebind_findings admit:rebind_one",
  "findings_rebind_only_to_an_exact_unique_unit findings_never_follow_changed_bytes_or_a_changed_block findings_held_elsewhere_follow_an_exact_move",
  "Both rebind only exact unique bytes whose enclosing blocks are also byte-identical (Python lifecycle_anchors includes each parent's span hash; Rust identities does the same), tested with a moved block and a changed sibling. Rust also follows findings held by other sources (core/lifecycle.md:130).")
b("B34", "Pruning obsolete inactive projections", 'stronger', "admit:admit_items", 'changed_and_returning_versions_stay_clean',
  'Python deleted obsolete version history. Rust keeps it inactive, as core/lifecycle.md requires supersession history to be preserved; search returns only the current version and returning to a version adds nothing. Cost: each new distinct version adds stored rows.')
b("B35", "Accepted-knowledge validation: category, evidence quote, version, subject/target, duplicate, freeze", "equivalent",
  "tools:enrich", "accepted_knowledge_refusals_write_nothing replay_accepts_every_record_writer", 'Each refusal leaves the store byte for byte unchanged. The three unmatched refusals guard duplicate storage or a second evidence list that Rust does not have.')
b("B36", 'Deterministic enrichment integrity and bounded batches', 'stronger', 'enrich:enrich_deterministic enrich:recorded_machine_hash',
  'replay_accepts_and_preserves_enrichment',
  'oracle.py runs the historical rules on the same observations: all 4,163 part_of edges and 1,591 lexical vectors match; Rust adds 6 Office block edges '
  '(lifecycle.md block grouping allows it). Corpus of 12 sources.')
b("B37", "Vector/profile derived access publication", 'equivalent', "enrich:enrich_deterministic maintain:checks", "",
  'Lexical 512-d and n-gram vectors match the Python writer (1,591 each, oracle.py) and semantic query parity passes. Both publish a profile only to an active position whose logicalHash is still the one it was derived from (profiles_are_published_only_for_the_record_they_were_derived_from).')
b("B38", "Resets: explicit confirmation, staged rebuild, atomic, retain discoveries", 'stronger',
  "reset:confirmed reset:reset_knowledge reset:reset_enrichment reset:reset_all admit:rebuild admit:preflight", "replay_accepts_every_record_writer",
  'One transaction; nothing is cleared unless every original re-admits. reset_enrichment selects current ids, and resonance_reset (not implemented before this review) now clears learned use and replaces the receipt key.')
b("B39", "Interrupted multi-step rebuild and database replacement", "stronger", "reset:reset_knowledge admit:rebuild", "replay_accepts_every_record_writer",
  "No intent/resume state exists because the rebuild is atomic and in place; the database file is never replaced.")
b("B40", "OKF asset import", "weaker", "import:import_okf import:check_places import:check_findings",
  "import_refusals_write_nothing import_refuses_spans_and_evidence_the_bundle_contradicts export_import_byte_round_trip",
  'Difference accepted by the owner, 2026-12-23. Rust checks the bundle against itself (identity, containment, hashes, touch, evidence, relations, fields) and, where a local original is still the described version, against the parser (positions, spans, names, author hashes). Python refused an absent or changed original; Rust counts it and imports, so a restore without originals works.')
b("B41", "Native edge payload writes and relation receipts", 'equivalent', "admit:edge_json admit:write_edges maintain:checks",
  "",
  'Record and edge integrity are checked by verify, which rebuilds each accepted relation and compares it with its key. status by operation_id reports acknowledged and unacknowledged requests.')
b("B42", "Resolve, verify and identity refusals", "equivalent", "resolve:resolve ops:item_row maintain:verify",
  "dirty_state_is_refused_or_restored",
  "Each writer-relevant refusal has a counterpart (rust_refusal on each row), compared by reading. Search paging and native tree query are retrieval, out of scope.")
b("B43", "Project routing, authorization and service guards", "weaker", "mcp:validate db:open service:token",
  "",
  'Difference accepted by the owner, 2026-12-23. Missing: per-request source admission authorization (mcp_seam.py:594). Kept: contracts/mcp-operations.md:25 makes rescan a required consumer call, so gating it would remove an existing Rust capability. Others have counterparts, including the empty-authority refusal.')
b("B44", "Database creation, registration and naming governance", 'weaker', "workspace:create tools:register_database", 'roots_and_copies_are_refused',
  'Difference accepted by the owner, 2026-12-23. Name, symlink, native-file, root, scope, copied-authority and registration-collision refusals now have counterparts. Not matched: the register-shared command, the registration and source-inventory export files, scheduled maintenance of idle databases and automatic renaming of copied files (administration outside the writer; copies are still reported ambiguous and refused).')
b("B45", "Interrupted intake ownership / resume of the same scope", "equivalent", "admit:scan db:open",
  "killed_admission_leaves_previous_epoch_and_retry_succeeds", 'Per-source atomicity: rerunning any scope completes it and relinks; no resume token needed. Rust has no intake sessions: each source commits atomically, so there is no session ownership to protect.')
b("B46", "Resonance state governance (retrieval ranking)", 'stronger', "tools:feedback", "", 'Receipt-gated, once-per-retrieval recording is tested. The Python ranking function and Rust agree on 140 ranked results from 240 stored observations (resonance_oracle.py). This comparison found that both summed in row order, so identical histories could swap places; Rust now sums in a fixed order.')
b("B47", "Store's own files are never sources", "stronger", "admit:scan", "own_files_and_replaced_database", "New in Rust. Out of scope: the goal limits work to the writer and its governing checks.")

# --------------------------------------------------------------------------- Python mapping
# "Class.method" or function -> behaviour; (lo, hi, behaviour) overrides apply to that line range.
PY_FILE_DEFAULT = {"compact_record.py": "B07", "native_values.py": "B07", "native_bulk.py": "B13", "database_management.py": "B44",
                   "database_selection.py": "B44", "shared_service.py": "B43", "remote_sources.py": "B26", "workspace.py": "B44",
                   "deterministic_enrichment.py": "B36", "proximity_candidates.py": "B37", "native_query.py": "B28",
                   "native_observations.py": "B08", "rebuild_recovery.py": "B39", "source_inventory.py": "B39", "native_tree_query.py": "B42"}
# Placed function by function (from each function's calls and docstring), 2026-12-23.
PY_JUDGED = {
    'compact_record.py:pack': 'B07',
    'compact_record.py:pack_edge': 'B41',
    'compact_record.py:pack_finding': 'B07',
    'compact_record.py:unpack': 'B07',
    'compact_record.py:unpack_edge': 'B41',
    'compact_record.py:unpack_finding': 'B07',
    'database_management.py:create_database': 'B44',
    'database_management.py:home': 'B44',
    'database_management.py:list_databases': 'B44',
    'database_management.py:live_registrations': 'B44',
    'database_management.py:named_database': 'B44',
    'database_management.py:register_connection': 'B44',
    'database_management.py:register_database': 'B44',
    'database_management.py:registration_entry': 'B44',
    'database_management.py:remember_database': 'B44',
    'database_management.py:validate_native_file': 'B44',
    'database_management.py:verify_registration_replacement': 'B44',
    'database_selection.py:selected_database': 'B44',
    'deterministic_enrichment.py:Worker.blocked_summary': 'B36',
    'deterministic_enrichment.py:cooperative_pending': 'B45',
    'deterministic_enrichment.py:group_edge': 'B36',
    'deterministic_enrichment.py:record_vector_candidate': 'B37',
    'deterministic_enrichment.py:stats': 'B36',
    'deterministic_enrichment.py:targets': 'B36',
    'deterministic_enrichment.py:vector_candidate': 'B37',
    'native_bulk.py:_execute': 'B13',
    'native_bulk.py:copy_table': 'B13',
    'native_bulk.py:execute': 'B13',
    'native_observations.py:decode_payload': 'B03',
    'native_observations.py:decode_payload.hook': 'B03',
    'native_observations.py:extract': 'B10',
    'native_observations.py:markdown_group': 'B03',
    'native_observations.py:markdown_group.tag': 'B03',
    'native_observations.py:read_rows': 'B10',
    'native_observations.py:stable_observation': 'B09',
    'native_observations.py:stable_observation_digest': 'B09',
    'native_observations.py:stable_unit': 'B03',
    'native_observations.py:writer_units': 'B03',
    'native_query.py:QueryCancellation.cancel': 'B28',
    'native_query.py:QuerySession._watch': 'B28',
    'native_query.py:QuerySession.begin': 'B28',
    'native_query.py:QuerySession.finish': 'B28',
    'native_query.py:active_session': 'B28',
    'native_query.py:configured_timeout_ms': 'B28',
    'native_query.py:policy': 'B28',
    'native_query.py:profile_enabled': 'B28',
    'native_tree_query.py:execute': 'B42',
    'native_values.py:decode': 'B07',
    'native_values.py:encode': 'B07',
    'native_values.py:encode.visit': 'B07',
    'native_values.py:nullable': 'B07',
    'proximity_candidates.py:StaticSemantic.__init__': 'B37',
    'proximity_candidates.py:_model': 'B37',
    'proximity_candidates.py:_normalize': 'B37',
    'proximity_candidates.py:_vector_matches': 'B37',
    'proximity_candidates.py:audit_profiles': 'B37',
    'proximity_candidates.py:configured_model': 'B37',
    'proximity_candidates.py:expected_profiles': 'B37',
    'proximity_candidates.py:lexical_ngram': 'B37',
    'proximity_candidates.py:profile_binding': 'B37',
    'proximity_candidates.py:profile_coverage': 'B37',
    'proximity_candidates.py:profile_descriptors': 'B37',
    'proximity_candidates.py:profile_input': 'B37',
    'proximity_candidates.py:publish_profiles': 'B37',
    'proximity_candidates.py:publish_rows': 'B37',
    'rebuild_recovery.py:active': 'B39',
    'rebuild_recovery.py:begin': 'B39',
    'rebuild_recovery.py:intent': 'B39',
    'rebuild_recovery.py:remove_scope': 'B39',
    'rebuild_recovery.py:save': 'B39',
    'rebuild_recovery.py:step': 'B39',
    'remote_sources.py:AccessFailure.__init__': 'B26',
    'remote_sources.py:DestinationBoundHTTPS.__init__': 'B26',
    'remote_sources.py:DestinationBoundHTTPS.remaining': 'B26',
    'remote_sources.py:DestinationBoundHTTPS.timed_out': 'B26',
    'remote_sources.py:DirectRead.__init__': 'B26',
    'remote_sources.py:acquire': 'B26',
    'remote_sources.py:byte_limit': 'B26',
    'remote_sources.py:complete_response_body': 'B26',
    'remote_sources.py:default_mode': 'B26',
    'remote_sources.py:direct_https': 'B26',
    'remote_sources.py:extractor_key': 'B26',
    'remote_sources.py:failure_details': 'B26',
    'remote_sources.py:fetch': 'B26',
    'remote_sources.py:format_hint': 'B26',
    'remote_sources.py:https_url': 'B26',
    'remote_sources.py:is_remote': 'B26',
    'remote_sources.py:kind': 'B26',
    'remote_sources.py:locator': 'B26',
    'remote_sources.py:owner_approved': 'B26',
    'remote_sources.py:provenance': 'B26',
    'shared_service.py:check_shared': 'B43',
    'shared_service.py:database_binding': 'B43',
    'shared_service.py:token_file': 'B43',
    'shared_service.py:token_for': 'B43',
    'source_inventory.py:atomic': 'B39',
    'source_inventory.py:export_configuration': 'B39',
    'source_inventory.py:preserve_rebuild_state': 'B39',
    'source_inventory.py:preserve_rebuild_state.restore': 'B39',
    'source_inventory.py:registry_path': 'B39',
    'source_inventory.py:reset_database': 'B39',
    'source_inventory.py:snapshot_registry': 'B39',
    'source_inventory.py:validate_configuration_destination': 'B39',
    'source_inventory.py:write_inventory': 'B39',
    'workspace.py:Workspace._call': 'B44',
    'workspace.py:Workspace._copy_guard': 'B44',
    'workspace.py:Workspace._path_lock': 'B44',
    'workspace.py:Workspace._rename_copy': 'B44',
    'workspace.py:Workspace.active_service': 'B44',
    'workspace.py:Workspace.candidates': 'B44',
    'workspace.py:Workspace.create': 'B44',
    'workspace.py:Workspace.describe': 'B44',
    'workspace.py:Workspace.idle_kit': 'B44',
    'workspace.py:Workspace.inventory': 'B44',
    'workspace.py:Workspace.names': 'B44',
    'workspace.py:Workspace.owner_connection': 'B44',
    'workspace.py:Workspace.owner_connection.call': 'B44',
    'workspace.py:Workspace.path_for_project': 'B44',
    'workspace.py:Workspace.reconcile_names': 'B44',
    'workspace.py:Workspace.refresh_idle': 'B44',
    'workspace.py:Workspace.resolve': 'B44',
    'workspace.py:Workspace.stem': 'B44',
    'workspace.py:WorkspaceError.__init__': 'B44',
    'workspace.py:_route_log': 'B44',
    'workspace.py:route_phase': 'B44',
}

PY_FN = {
    "dump": "B01", "sha": "B01", "identity": "B01", "words": "B37", "failure_phase": "B28", "failure_category": "B28",
    "vector": "B37", "knowledge_input": "B37", "deterministic_proximity": "B36",
    "PublicationGate": "B21", "Kit.__init__": "B23", "Kit.verify_file_identity": "B22", "Kit.close": "B21", "Kit.q": "B28",
    "Kit.read_snapshot": "B21", "Kit.intake_connection": "B21", "Kit.tx": "B29", "Kit.path": "B24", "Kit.remote_meta": "B25",
    "Kit.extractor_key": "B25", "Kit.list_sources": "B24", "Kit.source_bytes": "B25", "Kit.scan_remote": "B25", "Kit.files": "B24",
    "Kit.key": "B24", "Kit.unpack_row": "B07", "Kit.reconstruct_relations": "B18", "Kit.get": "B42", "Kit.recorded_get": "B42",
    "Kit.records": "B42", "Kit.save": "B12", "Kit.search_text": "B04", "Kit.edge_references": "B18", "Kit.edge": "B18",
    "Kit.admission_units": "B03", "Kit.make_records": "B03", "Kit.store_observations": "B08", "Kit.store_observation": "B08",
    "Kit.read_observation": "B09", "Kit.scan_one": "B11", "Kit.scan_batch": "B11", "Kit.admit_pending": "B12",
    "Kit.observed_edge_gaps": "B19", "Kit.repair_observed_edges": "B19", "Kit.reconcile_observed_edges": "B19",
    "Kit.finalize_scan": "B30", "Kit.checkpoint_if_needed": "B30", "Kit.observed_link": "B20", "Kit.link_sources": "B20",
    "Kit.scan": "B28", "Kit.rescan": "B32", "Kit.lifecycle_anchors": "B33", "Kit.anchor_key": "B33", "Kit.lifecycle_resolver": "B33",
    "Kit.scope_match": "B24", "Kit.rescan_remote_many": "B25", "Kit.rescan_many": "B32", "Kit.finish_rescan": "B32",
    "Kit.prune_obsolete": "B34", "Kit.retain_use_anchors": "B46", "Kit.retained_use_anchors": "B46", "Kit.retained_use_items": "B46",
    "Kit.reconcile_lifecycle": "B33", "Kit.remove_finding_edges": "B33", "Kit.remove_attached_finding": "B33",
    "Kit.detach_for_reconciliation": "B33", "Kit.source_position": "B42", "Kit.reset_resonance": "B46",
    "Kit.admission_coverage": "B41", "Kit.refresh": "B37", "Kit.enrich_deterministic": "B36", "Kit.deterministic_group_edge": "B36",
    "Kit._enrich_deterministic": "B36", "Kit.attached_findings": "B35", "Kit.retained_entries": "B33", "Kit.refresh_retained": "B33",
    "Kit.defer_reset_retained": "B38", "Kit.unresolved_retained": "B33", "Kit.events": "B35", "Kit.retain_finding": "B35",
    "Kit.finding_refs": "B35", "Kit.current": "B35", "Kit.validate_finding": "B35", "Kit.finding_edges": "B35", "Kit.enrich": "B35",
    "Kit.enrich_delta": "B35", "Kit.accept_finding": "B35", "Kit.vector_ok": "B37", "Kit.audit_batches": "B41",
    "Kit.audit_snapshot": "B41", "Kit.snapshot_state": "B41", "Kit.maintain": "B41", "Kit.storage_status": "B41",
    "Kit.status_summary": "B41", "Kit.status": "B41", "Kit.require_reset": "B38", "Kit.reset_enrichment": "B38",
    "Kit.prepare_reset_dependencies": "B38", "Kit.reset_all": "B38", "Kit._reset_all": "B38", "Kit.reset_knowledge": "B38",
    "Kit.reset_knowledge_many": "B38", "Kit.native_observation": "B42", "Kit.capabilities": "B43", "Kit.verify_record": "B42",
    "Kit.verify": "B42", "Kit.export_okf": "B40", "Kit.export_asset": "B40", "Kit.validate_okf_asset": "B40", "Kit.reset_schema": "B38",
    "cooperative_scan": "B45", "deterministic_enrichment.py:begin_cooperative": "B45", "deterministic_enrichment.py:finish_cooperative": "B45",
    "remote_sources.py:immutable_locator": "B25", "remote_sources.py:owner_reader": "B27", "remote_sources.py:validate_dropbox_config": "B27",
    "remote_sources.py:read_dropbox_config": "B27", "remote_sources.py:_read_dropbox_config_file": "B27",
    "remote_sources.py:dropbox_credentials": "B27", "remote_sources.py:access_token": "B27", "remote_sources.py:fetch_dropbox": "B27",
    "remote_sources.py:dropbox_locator": "B27", "remote_sources.py:dropbox_content_hash": "B27",
    "native_observations.py:acquire_source": "B27", "native_observations.py:AcquiredSource": "B27",
    "arr": "B43", "obj": "B43", "schema": "B43", "output_schema": "B43", "Fault": "B43", "native_worker": "B21", "IntakeGate": "B21",
    "Seam": "B43", "Seam.check_intake_keys": "B24", "Seam.sources": "B24", "Seam.put_request": "B31", "Seam.request": "B31",
    "Seam.confirmed_request": "B31", "Seam.replay_request": "B31", "Seam.request_digest": "B31", "Seam.request_visible": "B31",
    "Seam.probe_committed_request": "B31", "Seam.live_duplicate": "B31", "Seam.live_request_running": "B31",
    "Seam.validate_external": "B35", "Seam.import_assets": "B40", "serve_session": "B43", "owner_touch1": "B36",
    "owner_maintenance": "B41", "rebuild_recovery.py:status": "B39",
}
PY_RANGE = {
    "Kit.__init__": [(123, 124, "B43"), (130, 141, "B21"), (138, 141, "B21"), (151, 162, "B23")],
    "Kit.scan_remote": [(344, 358, "B25"), (361, 361, "B10")],
    "Kit.scan_batch": [(624, 627, "B25"), (631, 631, "B11"), (635, 637, "B28")],
    "Kit.admit_pending": [(655, 659, "B10"), (666, 676, "B05"), (681, 681, "B12"), (687, 687, "B15")],
    "Kit.store_observations": [(564, 564, "B08"), (586, 586, "B12")],
    "Kit._enrich_deterministic": [(1491, 1492, "B05")],
    "Seam._invoke": [(997, 1000, "B24"), (1003, 1016, "B31"), (1040, 1072, "B28")],
    "Seam.execute": [(1292, 1324, "B44"), (1330, 1352, "B41"), (1353, 1393, "B24"), (1394, 1481, "B42"), (1482, 1498, "B35"),
                     (1499, 1531, "B41"), (1532, 1555, "B42"), (1556, 1600, "B38"), (1601, 1607, "B40"), (1608, 1621, "B46"),
                     (1622, 1640, "B42")],
}

# --------------------------------------------------------------------------- Python analysis
STOP_MOD = {"retrieval.py": "retrieval", "ranked_pages.py": "ranked retrieval", "semble_retrieval.py": "optional retrieval",
            "retrieval_metrics.py": "retrieval telemetry", "working_set.py": "retrieval analysis", "diagnostics.py": "operator diagnostics",
            "managed_service.py": "service installation", "clean_install.py": "installation", "install_probe.py": "installation probe",
            "install_lock.py": "installation", "operation_guidance.py": "guidance text", "skill_resources.py": "skill text",
            "model_artifact.py": "model provisioning"}
STOP_FN = dict.fromkeys(["Kit.search", "Kit.retrieve", "Kit.search_context", "Kit.resolve", "Kit.neighbors", "Kit.bounded_neighbors",
                         "Kit.vector_matches", "Kit.count_matches", "Kit.exact_matches", "Kit.reinforce", "Kit.activation"], "retrieval")
ROOTS = ([("jitk_ladybug.py", "Kit." + n) for n in (
    "__init__", "scan", "rescan", "rescan_many", "rescan_remote_many", "scan_remote", "scan_one", "scan_batch", "enrich",
    "accept_finding", "enrich_deterministic", "maintain", "reset_enrichment", "reset_all", "reset_knowledge",
    "reset_knowledge_many", "export_okf", "validate_okf_asset", "verify_record", "admission_coverage")]
    + [("mcp_seam.py", n) for n in ("Seam.invoke", "Seam.import_assets", "IntakeGate.__aenter__", "IntakeGate.__aexit__",
                                    "IntakeGate.shared", "serve_session", "owner_touch1", "owner_maintenance")]
    + [("jitk_ladybug.py", n) for n in ("PublicationGate.__enter__", "PublicationGate.__exit__", "PublicationGate.receipt_write",
                                        "cooperative_scan")]
    + [("rebuild_recovery.py", n) for n in ("begin", "active", "status", "step", "remove_scope")]
    + [("source_inventory.py", n) for n in ("preserve_rebuild_state", "reset_database", "write_inventory")])
GENERIC = {"get", "close", "run", "q", "items", "parse", "encode", "decode", "start", "stop", "step", "records", "status", "save",
           "page", "search", "read", "call", "resources", "tools", "prompts", "key", "path", "files", "verify"}
TX = {"tx", "intake_connection", "read_snapshot", "checkpoint_if_needed", "PublicationGate", "receipt_write", "verify_file_identity"}
GUARDS = {"raise", "assert", "except", "guard", "txcall"}

mods = {p.name: ast.parse(p.read_text()) for p in sorted(PY_DIR.glob("*.py")) if not p.name.startswith("test")}
funcs: dict[tuple[str, str], ast.FunctionDef | ast.AsyncFunctionDef] = {}
imports: dict[str, dict] = {}
for mod, tree in mods.items():
    def walk(node: ast.AST, prefix: str, mod: str = mod) -> None:
        for c in ast.iter_child_nodes(node):
            if isinstance(c, (ast.FunctionDef, ast.AsyncFunctionDef)):
                funcs[(mod, prefix + c.name)] = c
                walk(c, prefix + c.name + ".")
            elif isinstance(c, ast.ClassDef):
                walk(c, prefix + c.name + ".")
            else:
                walk(c, prefix)
    walk(tree, "")
    imports[mod] = {}
    for n in ast.walk(tree):
        if isinstance(n, ast.ImportFrom) and n.module:
            for a in n.names:
                imports[mod][a.asname or a.name] = (n.module.split(".")[-1] + ".py", a.name)
        elif isinstance(n, ast.Import):
            for a in n.names:
                imports[mod][a.asname or a.name] = (a.name.split(".")[-1] + ".py", None)
by_name = collections.defaultdict(list)
for key in funcs:
    by_name[key[1].split(".")[-1]].append(key)


def resolve(mod: str, qual: str, call: ast.Call) -> list:
    """Callees of one call: self, local, imported, or an unambiguous method name."""
    f = call.func
    parts = qual.split(".")
    if isinstance(f, ast.Name):
        for i in range(len(parts), 0, -1):
            k = (mod, ".".join(parts[:i] + [f.id]))
            if k in funcs:
                return [k]
        for k in ((mod, f.id), imports[mod].get(f.id), (mod, f.id + ".__init__")):
            if k in funcs:
                return [k]
        return []
    if not isinstance(f, ast.Attribute):
        return []
    if isinstance(f.value, ast.Name):
        if f.value.id == "self" and (mod, f"{parts[0]}.{f.attr}") in funcs:
            return [(mod, f"{parts[0]}.{f.attr}")]
        imp = imports[mod].get(f.value.id)
        if imp and imp[1] is None:
            return [(imp[0], f.attr)] if (imp[0], f.attr) in funcs else []
    found = [k for k in by_name.get(f.attr, []) if "." in k[1]]
    if f.attr in ("q", "tx", "path", "key", "files", "records", "status", "verify", "save"):
        return [k for k in found if k[1] == "Kit." + f.attr]
    return found if len(found) == 1 and f.attr not in GENERIC else []


def own(node: ast.AST):
    """Nodes of one function, excluding functions and classes nested in it."""
    stack = list(ast.iter_child_nodes(node))
    while stack:
        n = stack.pop()
        if isinstance(n, (ast.FunctionDef, ast.AsyncFunctionDef, ast.ClassDef)):
            continue
        yield n
        stack.extend(ast.iter_child_nodes(n))


missing_roots = [r for r in ROOTS if r not in funcs]
assert not missing_roots, missing_roots
closure: dict[tuple[str, str], str] = {}
todo = [(r, "root") for r in ROOTS]
while todo:
    key, via = todo.pop()
    mod, qual = key
    if key in closure or mod in STOP_MOD or qual in STOP_FN:
        continue
    closure[key] = via
    for n in ast.walk(funcs[key]):
        at = f"{mod}:{getattr(n, 'lineno', 0)}"
        if isinstance(n, ast.Call):
            todo += [(t, at) for t in resolve(mod, qual, n)]
        if isinstance(n, ast.Attribute) and isinstance(n.value, ast.Name) and n.value.id == "self":
            callback = (mod, f"{qual.split('.')[0]}.{n.attr}")
            if callback in funcs:
                todo.append((callback, at))
    todo += [(k, "nested") for k in funcs if k[0] == mod and k[1].startswith(qual + ".")]


def entry_kind(n: ast.AST) -> str | None:
    if isinstance(n, ast.Raise):
        return "raise"
    if isinstance(n, ast.Assert):
        return "assert"
    if isinstance(n, ast.ExceptHandler):
        return "except"
    if isinstance(n, ast.If):
        exits = (ast.Raise, ast.Return, ast.Continue, ast.Break)
        return "guard" if any(isinstance(x, exits) for s in n.body + n.orelse for x in ast.walk(s)) else "if"
    if isinstance(n, (ast.For, ast.AsyncFor, ast.While)):
        return "loop"
    if isinstance(n, (ast.With, ast.AsyncWith)):
        return "with"
    if isinstance(n, ast.Try):
        return "try"
    if isinstance(n, ast.Return):
        return "return"
    if isinstance(n, ast.Call):
        name = n.func.attr if isinstance(n.func, ast.Attribute) else getattr(n.func, "id", "")
        return "txcall" if name in TX else "call"
    return None


def source_of(n: ast.AST) -> str:
    if isinstance(n, (ast.If, ast.While, ast.Assert)):
        return ast.unparse(n.test)
    if isinstance(n, ast.ExceptHandler) and n.type:
        return ast.unparse(n.type)
    return ast.unparse(n).split("\n")[0]


# Each Python refusal in B26/B41/B42/B43, against the Rust refusal that answers it (static reading,
# not an execution). "none" means no counterpart was found; "out_of_scope" is retrieval, which the
# goal excludes. The generator fails if a `raise` in these behaviours is missing here.
def _lines(mod: str, rust: str, *lines: int) -> dict[str, str]:
    return {f"{mod}.py:{n}": rust for n in lines}


def rust_line(src: pathlib.Path, ref: str) -> str | None:
    """'file.rs::text' -> 'src/file.rs:N'; None when the text is not there. Other values pass through."""
    name, sep, needle = ref.partition("::")
    if not sep or not name.endswith(".rs"):
        return ref
    for n, line in enumerate((src / name).read_text().splitlines(), 1):
        if needle in line:
            return f"src/{name}:{n}"
    return None


REFUSALS: dict[str, str] = {
    **_lines("remote_sources", 'mcp.rs::fn validate', 66),
    **_lines("remote_sources", "obs_stream.rs::fn rows", 121, 125),
    **_lines("remote_sources", 'resolve.rs::fn https_url', 129, 134, 135),
    **_lines("remote_sources", 'resolve.rs::invalid remote byte limit', 160),
    **_lines("remote_sources", 'resolve.rs::"source_request_timeout"', 203, 323, 324),
    **_lines("remote_sources", 'resolve.rs::"source_response_invalid"', 284, 287, 289, 290, 313),
    **_lines("remote_sources", 'resolve.rs::"source_too_large"', 291, 294),
    **_lines("remote_sources", 'resolve.rs::"source_response_incomplete"', 293, 297),
    **_lines("remote_sources", 'resolve.rs::"source_network_error"', 307, 327),
    **_lines("remote_sources", 'resolve.rs::"http_access_denied"', 317),
    **_lines("remote_sources", "none (no authenticated GitHub fallback)", 378, 384),
    **_lines("jitk_ladybug", 'maintain.rs::"record_decode_fail', 1699),
    **_lines("jitk_ladybug", 'maintain.rs::name: "edge_version_stale"', 1726),
    **_lines("mcp_seam", "mcp.rs::fn operation_status", 1335, 1337),
    **_lines("jitk_ladybug", 'ops.rs::"unknown_id"', 454, 459, 2135),
    **_lines("mcp_seam", 'ops.rs::"unknown_id"', 1403, 1535),
    **_lines("jitk_ladybug", 'resolve.rs::identity does not match recorded position', 462, 1255),
    **_lines("jitk_ladybug", 'resolve.rs::else { "corrupt_record" }', 468, 470),
    **_lines("mcp_seam", 'resolve.rs::let failed = |', 1399, 1447),
    **_lines("mcp_seam", "out_of_scope (search paging and options)", 1430, 1432, 1465, 1466, 1467, 1469),
    **_lines("mcp_seam", 'mcp.rs::is not yet implemented in the Rust runtime', 1630),
    **_lines("native_tree_query", "out_of_scope (native tree query is retrieval)",
             14, 16, 18, 22, 25, 27, 29, 35, 37, 39, 42, 45, 47, 49, 53, 62),
    **_lines("jitk_ladybug", 'schema.rs::pub fn create', 123),
    **_lines("jitk_ladybug", 'db.rs::Database does not exist', 124),
    **_lines("mcp_seam", 'schema.rs::authority must be nonempty', 319),
    **_lines("mcp_seam", 'mcp.rs::"invalid_scope"', 509),
    **_lines("mcp_seam", 'tools.rs::target is not current at expected_source_version', 516),
    **_lines("mcp_seam", 'workspace.rs::Project is absent, unavailable or ambiguous', 583),
    **_lines("mcp_seam", 'mcp.rs::unknown tool {name}', 584, 589, 590, 595),
    **_lines("mcp_seam", 'mcp.rs::maintain apply:true requires operator authorization', 592),
    **_lines("mcp_seam", "none (no per-request source admission authorization)", 594),
    **_lines("mcp_seam", 'reset.rs::fn confirmed', 596),
    **_lines("shared_service", 'service.rs::Shared MCP token must be an owner-only regular file', 48, 51),
    **_lines("shared_service", 'db.rs::database_replaced:', 107),
    **_lines("shared_service", 'service.rs::did not verify the requested database binding', 123, 128),
}

# Per-refusal counterparts for the writer behaviours: (module, counterpart, lines).
MORE: list[tuple[str, str, tuple[int, ...]]] = [
    # logical record codec
    ("compact_record.py", "none (Rust stores one typed record; there is no compact form to validate)", (38, 46, 52, 57, 98, 111, 120, 123, 132)),
    ("native_values.py", "out_of_scope (JSON values cannot hold other types)", (35, 40)),
    ("native_values.py", "values.rs::missing native value", (45,)),
    ("native_values.py", "values.rs::invalid source reference", (59,)),
    ("native_values.py", "values.rs::invalid native value tag", (61,)),
    ("native_values.py", "values.rs::invalid native root", (64,)),
    ("native_values.py", "values.rs::invalid native parent", (65,)),
    ("native_values.py", "values.rs::duplicate native field", (69,)),
    ("native_values.py", "values.rs::invalid native container", (72,)),
    ("jitk_ladybug.py", "values.rs::invalid source reference", (408,)),
    ("jitk_ladybug.py", "admit.rs::native-parser relationship is duplicate", (418,)),
    # source selection and identity
    ("jitk_ladybug.py", "resolve.rs::original resolves outside the admitted root", (291,)),
    ("jitk_ladybug.py", "resolve.rs::originals root unavailable", (376,)),
    ("mcp_seam.py", "mcp.rs::Explicit source identity changed while queued", (414, 1000)),
    ("mcp_seam.py", "admit.rs::Selected source is absent", (524, 1381, 1382)),
    ("mcp_seam.py", "admit.rs::Duplicate source locator", (528, 543)),
    ("mcp_seam.py", "remote.rs::only HTTPS remote locators are admitted", (530,)),
    ("mcp_seam.py", "admit.rs::Source escapes bound project", (532,)),
    ("mcp_seam.py", "none (scoped selections accept a directory inside the root)", (534, 538)),
    ("mcp_seam.py", "admit.rs::Overlapping source selections", (548,)),
    ("mcp_seam.py", "none (no 50-source cap on a remote scan)", (1356,)),
    ("mcp_seam.py", "remote.rs::mixed local and remote selections", (1357,)),
    ("mcp_seam.py", "admit.rs::Reference mode requires explicit remote sources", (1374,)),
    # remote admission
    ("jitk_ladybug.py", "resolve.rs::does not derive this source key", (323,)),
    ("jitk_ladybug.py", "none (no per-request fetch budget)", (325,)),
    ("jitk_ladybug.py", "none (no per-request source admission authorization; owner decision)", (331,)),
    ("jitk_ladybug.py", "mcp.rs::Explicit source identity changed while queued", (334, 626)),
    ("jitk_ladybug.py", "none (no Dropbox adapter; owner decision)", (336,)),
    ("jitk_ladybug.py", "remote.rs::source already registered in", (337, 338)),
    ("jitk_ladybug.py", "remote.rs::a local original holds this source key", (339,)),
    ("jitk_ladybug.py", "remote.rs::bytes behind a commit-pinned locator differ", (358,)),
    ("jitk_ladybug.py", "admit.rs::this key is a registered remote source", (627,)),
    # database binding
    ("jitk_ladybug.py", "admit.rs::The store's own files are never sources", (125, 167)),
    ("jitk_ladybug.py", "out_of_scope (re-raise of an underlying error)", (154, 173)),
    ("jitk_ladybug.py", "db.rs::unrecognized database layout", (159,)),
    ("jitk_ladybug.py", "db.rs::native_layout_upgrade_required", (162,)),
    ("jitk_ladybug.py", "db.rs::database lacks a native scope record", (171,)),
    ("jitk_ladybug.py", "none (authority and root are read from the database, so there is no second copy to disagree)", (169, 190, 193)),
    # accepted discoveries
    ("jitk_ladybug.py", "none (retained findings are keyed by operation id, a primary key)", (1566, 1573)),
    ("jitk_ladybug.py", "tools.rs::delta.category must be discovery", (1593,)),
    ("jitk_ladybug.py", "tools.rs::target is not current at expected_source_version", (1595,)),
    ("jitk_ladybug.py", "tools.rs::at least one evidence reference is required", (1597,)),
    ("jitk_ladybug.py", "tools.rs::needs a quote and a qualification", (1599,)),
    ("jitk_ladybug.py", "tools.rs::is not current\")", (1600,)),
    ("jitk_ladybug.py", "tools.rs::the quote does not occur", (1601,)),
    ("jitk_ladybug.py", "tools.rs::relationship subject must be the target id", (1604,)),
    ("jitk_ladybug.py", "tools.rs::relationship target must be one of the evidence", (1605,)),
    ("jitk_ladybug.py", "tools.rs::\"unknown_id\"", (1611,)),
    ("jitk_ladybug.py", "tools.rs::a different finding already exists", (1636, 1640, 1645)),
    ("jitk_ladybug.py", "tools.rs::touch 3 reached", (1642,)),
    ("jitk_ladybug.py", "tools.rs::the target changed while the delta was being validated", (1648,)),
    ("mcp_seam.py", "tools.rs::delta.category must be discovery", (1108,)),
    ("mcp_seam.py", "none (Rust takes one evidence list; there is no second list to disagree)", (1111,)),
    ("mcp_seam.py", "tools.rs::relationship target must be one of the evidence", (1113,)),
    ("mcp_seam.py", "tools.rs::a different finding already exists", (1114,)),
    ("mcp_seam.py", "tools.rs::relationship subject must be the target id", (1495,)),
    # OKF import
    ("jitk_ladybug.py", "none (export_okf does not rerun a source audit before writing an asset)", (2167,)),
    ("jitk_ladybug.py", "import.rs::frontmatter is not a mapping", (2185, 2187)),
    ("jitk_ladybug.py", "import.rs::OKF `type` is missing", (2190,)),
    ("jitk_ladybug.py", "import.rs::source links do not match", (2192,)),
    ("jitk_ladybug.py", "import.rs::id does not recompute from", (2193,)),
    ("jitk_ladybug.py", "import.rs::lexical value does not match", (2196,)),
    ("mcp_seam.py", "import.rs::unmapped field", (1128,)),
    ("mcp_seam.py", "import.rs::the same id appears twice", (1132,)),
    ("mcp_seam.py", "import.rs::x-ukc schema is not ukc/1", (1134,)),
    ("mcp_seam.py", "import.rs::differs from this database's authority", (1136,)),
    ("mcp_seam.py", "import.rs::asset source key is not a relative path", (1138, 1139)),
    ("mcp_seam.py", "none (an absent or changed original is counted, not refused)", (1141, 1142)),
    ("mcp_seam.py", "import.rs::recorded span differs from the carried observation", (1151,)),
    ("mcp_seam.py", "import.rs::native observation id missing", (1146,)),
    ("mcp_seam.py", "import.rs::assets disagree about their shared native observation", (1156,)),
    ("mcp_seam.py", "import.rs::the carried observation holds no such unit", (1159,)),
    ("mcp_seam.py", "import.rs::touch state does not permit", (1163, 1165)),
    ("mcp_seam.py", "import.rs::an unresolved finding cannot be imported", (1167,)),
    ("mcp_seam.py", "import.rs::logical hash does not recompute", (1171,)),
    ("mcp_seam.py", "import.rs::vector profile {i} is not", (1176,)),
    ("mcp_seam.py", "import.rs::relation without subject, target or predicate", (1178,)),
    ("mcp_seam.py", "import.rs::machine hash does not recompute", (1180,)),
    ("mcp_seam.py", "import.rs::accepted evidence needs a quote and a qualification", (1190,)),
    ("mcp_seam.py", "import.rs::is neither in this bundle nor in this database", (1201,)),
    ("mcp_seam.py", "import.rs::native containment differs from the carried observation", (1228,)),
    ("mcp_seam.py", "import.rs::relation endpoint(s) are neither", (1234,)),
    ("mcp_seam.py", "import.rs::is not current", (1236,)),
    ("mcp_seam.py", "import.rs::already has a different current version", (1245, 1251)),
    ("mcp_seam.py", "import.rs::already exist here with different content", (1248,)),
]
MORE += [
    ("deterministic_enrichment.py", "none (no cooperative intake sessions; one writer lock)", (110, 111, 113, 123)),
    ("jitk_ladybug.py", "out_of_scope (re-raise of an underlying error)", (40, 267, 273, 277, 287, 636)),
    ("mcp_seam.py", "out_of_scope (re-raise of an underlying error)", (262,)),
    ("native_bulk.py", "out_of_scope (bulk COPY transport; Rust writes with set-based UNWIND)", (20, 55, 65, 70)),
    ("native_observations.py", "out_of_scope (subprocess transport; the extractor is linked into Rust)", (13, 15, 21, 29, 47)),
    ("native_query.py", "out_of_scope (read cancellation and sessions are retrieval)", (108, 115, 149, 150)),
    ("native_query.py", "db.rs::fn query_timeout_ms", (40,)),
    ("jitk_ladybug.py", "db.rs::database_locked: another native owner", (132, 141)),
    ("jitk_ladybug.py", "db.rs::the database lock was replaced while acquiring it", (136,)),
    ("jitk_ladybug.py", "db.rs::Database does not exist", (137,)),
    ("jitk_ladybug.py", "db.rs::database_replaced:", (201, 202)),
    ("jitk_ladybug.py", "out_of_scope (a Rust transaction owns its connection and cannot nest)", (256,)),
    ("jitk_ladybug.py", "admit.rs::universal extraction incomplete", (361,)),
    ("jitk_ladybug.py", "none (export derives edge data from the stored edge)", (513,)),
    ("jitk_ladybug.py", "tools.rs::original no longer matches the admitted version", (564, 597)),
    ("jitk_ladybug.py", "tools.rs::no stored observation for this position", (593,)),
    ("jitk_ladybug.py", "tools.rs::re-parsed observation does not match", (600,)),
    ("jitk_ladybug.py", "tools.rs::unknown observation storage", (604,)),
    ("jitk_ladybug.py", "tools.rs::observation chunk", (606,)),
    ("jitk_ladybug.py", "tools.rs::stored observation does not match its recorded digest", (611,)),
    ("jitk_ladybug.py", "admit.rs::corrupt_record: unchanged", (1492,)),
    ("jitk_ladybug.py", "reset.rs::fn confirmed", (1941,)),
    ("jitk_ladybug.py", "out_of_scope (the extractor is linked into Rust)", (2049,)),
    ("jitk_ladybug.py", "reset.rs::selected original(s) are missing", (2056,)),
    ("mcp_seam.py", "tools.rs::a different finding already exists", (717,)),
    ("mcp_seam.py", "mcp.rs::fn operation_status", (1013,)),
    ("mcp_seam.py", "mcp.rs::was already used for a different request", (1014,)),
    ("mcp_seam.py", "mcp.rs::fn registry_check", (1016,)),
    ("mcp_seam.py", "resonance.rs::pub fn reset(", (1558,)),
    ("mcp_seam.py", "reset.rs::selected original(s) are missing", (1576,)),
    ("proximity_candidates.py", "out_of_scope (Rust slices the knowledge input it just built)", (39,)),
    ("proximity_candidates.py", "similarity.rs::semantic model not configured", (74,)),
    ("proximity_candidates.py", "similarity.rs::model artifact digest mismatch", (83,)),
    ("proximity_candidates.py", "similarity.rs::unsupported Model2Vec dimensions", (120, 200)),
]
# Whole behaviours with one disposition for every refusal.
BLANKET = {
    "B27": "none (no authenticated remote adapters; owner decision, login is handed to the person)",
    "B39": "out_of_scope (database rebuild and inventory tooling; Rust rebuilds with reset_all and reset_knowledge)",
    "B44": "out_of_scope (database administration, not the KP writer)",
    "B46": "out_of_scope (resonance ranking is retrieval)",
}
# Behaviours where every refusal needs its own counterpart.
PER_REFUSAL = {f"B{n:02d}" for n in range(1, 48)} - set(BLANKET)
for _mod, _where, _nums in MORE:
    for _n in _nums:
        REFUSALS[f"{_mod}:{_n}"] = _where


def py_behaviour(mod: str, qual: str, line: int) -> tuple[str | None, str]:
    """(behaviour id, how it was assigned): explicit line range, this function, an enclosing class or function, or the file."""
    parts = qual.split(".")
    names = [".".join(parts[:i]) for i in range(len(parts), 0, -1)]
    for name in names:
        for lo, hi, bid in PY_RANGE.get(name, []):
            if lo <= line <= hi:
                return bid, "line_range"
        for k in (f"{mod}:{name}", name):
            if k in PY_FN:
                return PY_FN[k], "function" if name == qual else "enclosing_default"
    if f"{mod}:{qual}" in PY_JUDGED:
        return PY_JUDGED[f"{mod}:{qual}"], "function"
    return PY_FILE_DEFAULT.get(mod), "file_default"


problems: list[str] = []
py_rows: list[dict] = []
for key in sorted(funcs, key=lambda k: (k[0], funcs[k].lineno)):
    mod, qual = key
    node = funcs[key]
    base = {"language": "python", "file": mod, "function": qual}
    if key not in closure:
        why = STOP_MOD.get(mod) or STOP_FN.get(qual) or "not reachable from a writer or governance root"
        py_rows.append(base | {"kind": "function", "line": node.lineno, "disposition": "out_of_scope", "reason": why})
        continue
    bid, how = py_behaviour(mod, qual, node.lineno)
    if not bid:
        problems.append(f"python function unmapped: {mod}:{qual}:{node.lineno}")
        continue
    py_rows.append(base | {"kind": "function", "line": node.lineno, "behaviour": bid, "mapping": how, "reached_via": closure[key]})
    found = []
    for n in own(node):
        kind = entry_kind(n)
        if kind:
            found.append((n.lineno, n.col_offset, kind, source_of(n)))
    for line, col, kind, text in sorted(found):
        bid, how = py_behaviour(mod, qual, line)
        if not bid and kind in GUARDS:
            problems.append(f"python guard unmapped: {mod}:{line} {text}")
        py_rows.append(base | {"kind": kind, "line": line, "column": col, "source": text[:200], "behaviour": bid, "mapping": how})
        if py_rows[-1]["kind"] == "raise":
            key = f"{mod}:{line}"
            ref = REFUSALS.get(key) or BLANKET.get(bid)
            if ref:
                where = rust_line(RT / "src", ref)
                if where is None:
                    problems.append(f"Rust counterpart not found for {key}: {ref}")
                py_rows[-1]["rust_refusal"] = where
            elif bid in PER_REFUSAL:
                problems.append(f"no Rust disposition for Python refusal {key} ({bid})")

# --------------------------------------------------------------------------- Rust analysis
# Writer files: every non-test function must map. Other files are inventoried as out of scope.
RS_FILE_DEFAULT = {"admit.rs": "B12", "db.rs": "B29", "remote.rs": "B25", "maintain.rs": "B41", "reset.rs": "B38", "import.rs": "B40",
                   "export.rs": "B40", "enrich.rs": "B36", "tools.rs": "B43", "mcp.rs": "B43", "obs_stream.rs": "B09",
                   "values.rs": "B07", "schema.rs": "B14", "workspace.rs": "B44", "resolve.rs": "B26", "touch1.rs": "B36",
                   "text.rs": "B01", "service.rs": "B43", "ops.rs": "B43"}
RS_FN = {
    "admit:identity": "B01", "admit:dump": "B01", "admit:sha": "B01", "admit:records": "B03", "admit:units_of": "B03",
    "admit:parse": "B08", "admit:preflight": "B38", "admit:store_observation": "B08", "admit:encode": "B07", "admit:value_list": "B07",
    "admit:verify_unchanged": "B11", "admit:load_proofs": "B11", "admit:for_scan": "B11", "admit:take": "B11", "admit:rq": "B11",
    "admit:replay": "B19", "admit:edge_json": "B18", "admit:write_edges": "B18", "admit:link_plan": "B20", "admit:link_write": "B20",
    "admit:scan": "B24", "admit:files": "B24", "admit:error_row": "B28", "admit:rebuild": "B38", "admit:recorded_extractor": "B11",
    "admit:retired_accepted": "B33", "admit:active_relations": "B33", "admit:retired_notes": "B33", "admit:unchanged_row": "B11",
    "db:open": "B21", "db:connection": "B22", "db:file_identity": "B22", "db:query_timeout_ms": "B28", "db:q": "B28",
    "db:database_binding": "B23", "tools:enrich": "B35", "tools:rescan": "B32", "tools:feedback": "B46", "tools:observe": "B46",
    "tools:register_database": "B44", "tools:client_file": "B44", "tools:native_observation": "B42",
    "reset:originals": "B38", "reset:relink": "B33", "reset:retain": "B33", "maintain:verify": "B42",
    "mcp:registry_check": "B31", "mcp:registry_record": "B31", "mcp:registry_digest": "B31", "mcp:call_once": "B31",
    "resolve:login": "B27", "resolve:needs_login": "B27", "resolve:resolve": "B42", "resolve:resolve_one": "B42",
}
PATTERN_KINDS = ["function_item", "call_expression", "macro_invocation", "if_expression", "match_expression", "match_arm",
                 "for_expression", "while_expression", "loop_expression", "try_expression", "return_expression", "let_declaration"]


def ast_grep(path: pathlib.Path, kind: str) -> list[dict]:
    rule = json.dumps({"id": kind, "language": "rust", "rule": {"kind": kind}})
    run = subprocess.run(["ast-grep", "scan", "--inline-rules", rule, "--json=compact", str(path)], capture_output=True, text=True, check=False)
    if run.returncode not in (0, 1):
        sys.exit(f"ast-grep failed on {path.name}: {run.stderr}")
    return json.loads(run.stdout or "[]")


rs_rows: list[dict] = []
rs_functions: dict[str, int] = {}
for path in sorted((RT / "src").glob("*.rs")):
    name, lines = path.name, path.read_text().splitlines()
    # Test code: the trailing #[cfg(test)] module(s) and dedicated test files.
    test_from = next((i for i, text in enumerate(lines) if text.startswith("#[cfg(test)]") and i + 1 < len(lines)
                      and lines[i + 1].startswith("mod ")), len(lines))
    if name in ("writer_acceptance.rs", "fault_wire.rs", "testdb.rs"):
        continue
    fns = []
    for m in ast_grep(path, "function_item"):
        start, end = m["range"]["start"]["line"], m["range"]["end"]["line"]
        got = re.search(r"\bfn\s+([A-Za-z_0-9]+)", m["text"])
        if start < test_from and got:
            fns.append((start, end, got.group(1)))
            rs_functions.setdefault(f"{name[:-3]}:{got.group(1)}", start + 1)

    def owner(line: int, fns: list = fns) -> str | None:
        inside = [f for f in fns if f[0] <= line <= f[1]]
        return min(inside, key=lambda f: f[1] - f[0])[2] if inside else None

    for kind in PATTERN_KINDS:
        for m in ast_grep(path, kind):
            line = m["range"]["start"]["line"]
            if line >= test_from:
                continue
            fn = owner(line)
            row = {"language": "rust", "file": name, "function": fn or "<item>", "kind": kind, "line": line + 1,
                   "column": m["range"]["start"]["column"], "source": m["text"].split("\n")[0][:200]}
            if name not in RS_FILE_DEFAULT:
                row |= {"disposition": "out_of_scope", "reason": "retrieval, serving or guidance module"}
            else:
                row["behaviour"] = RS_FN.get(f"{name[:-3]}:{fn}", RS_FILE_DEFAULT[name])
            rs_rows.append(row)
rs_rows.sort(key=lambda r: (r["file"], r["line"], r["column"], r["kind"]))

# --------------------------------------------------------------------------- checks and output
tests = set()
for path in (RT / "src").glob("*.rs"):
    tests |= set(re.findall(r"#\[test\]\s*(?:#\[ignore\]\s*)?fn\s+([a-z_0-9]+)", path.read_text()))
rec_rows = []
for bid, (name, cls, rust, named, note) in B.items():
    refs = []
    for ref in rust.split():
        if ref not in rs_functions:
            problems.append(f"{bid}: no such Rust function {ref}")
        else:
            refs.append(f"src/{ref.split(':')[0]}.rs:{rs_functions[ref]} {ref.split(':')[1]}")
    problems += [f"{bid}: no such test {t}" for t in named.split() if t not in tests]
    mine = [r for r in py_rows if r.get("behaviour") == bid]
    python = sorted({f"{r['file']}:{r['line']} {r['function']}" for r in mine if r["kind"] == "function"}) or sorted(
        {f"{r['file']}:{r['line']} {r['function']}" for r in mine})[:5]
    rec_rows.append({"id": bid, "behaviour": name, "classification": cls, "python": python, "rust": refs, "tests": named.split(),
                     "disposition": note, "python_entries": len(mine), "python_guards": sum(r["kind"] in GUARDS for r in mine),
                     "rust_entries": sum(r.get("behaviour") == bid for r in rs_rows)})
problems += [f"behaviour id used but undefined: {r['behaviour']}" for r in py_rows + rs_rows if r.get("behaviour") and r["behaviour"] not in B]
if problems:
    print("\n".join(sorted(set(problems))), file=sys.stderr)
    sys.exit(f"{len(set(problems))} unreconciled item(s); nothing written")

OUT.mkdir(parents=True, exist_ok=True)
for filename, rows in (("python-writer-inventory.jsonl", py_rows), ("rust-writer-inventory.jsonl", rs_rows), ("reconciliation.jsonl", rec_rows)):
    (OUT / filename).write_text("".join(json.dumps(r, sort_keys=True) + "\n" for r in rows))
print(json.dumps({"python_modules": len(mods), "python_functions": len(funcs), "python_writer_functions": len(closure),
                  "python_entries": len(py_rows), "python_guards": sum(r["kind"] in GUARDS for r in py_rows),
                  "guard_mapping": dict(collections.Counter(r["mapping"] for r in py_rows if r["kind"] in GUARDS and r.get("behaviour"))),
                  "rust_entries": len(rs_rows), "behaviours": len(B),
                  "classification": dict(collections.Counter(v[1] for v in B.values()))}, indent=1))
