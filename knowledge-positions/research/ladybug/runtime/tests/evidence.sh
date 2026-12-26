#!/usr/bin/env bash
# Produce wire evidence tied to one exact build.
# Builds COMMIT in a clean detached worktree (no uncommitted files can leak in), runs every
# wire check against a fresh disposable copy of DB, and stamps each evidence file with the
# commit, the binary's sha256 and the database copy it ran against. Every fixture call carries an
# `expect` ("completed", "no_op", "partial", "failed:<code>", ...); any call whose outcome differs
# fails the run (exit 1) after all evidence is written.
#   usage: tests/evidence.sh COMMIT DB_SOURCE PYTHON_WITH_MCP SCRATCH_DIR
# PYTHON_WITH_MCP drives tests/wire_calls.py (an MCP client); the runtime itself is pure Rust.
set -euo pipefail
commit=$1 db_src=$2 py=$3 scratch=$4
here=$(cd "$(dirname "$0")/.." && pwd)
repo=$(git -C "$here" rev-parse --show-toplevel)
rel=${here#"$repo"/}
sha=$(git -C "$repo" rev-parse "$commit")
wt="$scratch/evidence-$sha"; tgt="$scratch/evidence-target"
rm -rf "$wt"; git -C "$repo" worktree add -q --detach "$wt" "$sha"
trap 'git -C "$repo" worktree remove --force "$wt"' EXIT
(cd "$wt/$rel" && CARGO_TARGET_DIR="$tgt" cargo build --release -q)
bin="$tgt/release/jitk-ladybug"; bin_sha=$(shasum -a 256 "$bin" | cut -d' ' -f1)
out="$here/tests/evidence"
fresh() { local d="$scratch/evidence-db-$1"; rm -rf "$d"; mkdir -p "$d"; cp "$db_src" "$d/"; echo "$d/$(basename "$db_src")"; }
stamp() { # file db
  jq --arg c "$sha" --arg b "$bin_sha" --arg d "$2" --arg s "$db_src" \
    'del(.. | .database_binding?) | (.. | objects | select(has("retrieval_id")) | .retrieval_id) |= (if . then "<signed receipt redacted>" else . end)
     | (.. | objects | select(has("assert") and (.assert | test("retrieval_id"))) | .got) |= (if . then "<signed receipt redacted>" else . end)
     | (.. | objects | select(has("edge_key")) | .edge_key) |= (if type == "string" and test("^[0-9a-f]{64}$") then "sha256:" + .[0:12] + "…" else . end)
     | .provenance = {commit: $c, binary_sha256: $b, database_copy: $d, database_source: $s,
                      redactions: "database_binding removed from every result; signed retrieval receipts (retrieval_id, and assert values read from it) redacted; edge_key digests shortened to 12 hex (content-derived, but secret-shaped to scanners)"}' "$1" > "$1.tmp" && mv "$1.tmp" "$1"
}
mismatches=0
# PDF text extraction needs the PDFium library (extractor JITK_PDFIUM_LIB); default to the installed one.
export JITK_PDFIUM_LIB="${JITK_PDFIUM_LIB:-$HOME/jitk/jit-ladybug/pdfium/8125/lib/libpdfium.dylib}"
check_steps() { # probe evidence (.steps[] or .checks[]): the harness re-reads every recorded step/check
  local bad
  bad=$(jq -r '((.steps // []) | to_entries[] | select(.value.ok != true) | "step \(.key) \(.value.step): expected ok, got failed"),
               ((.checks // []) | to_entries[] | select(.value.ok != true) | "check \(.key) \(.value.check): expected ok, got failed"),
               ((.checks // []) | to_entries[] | select((.value | has("served") and has("truth")) and .value.served != .value.truth)
                 | "check \(.key) \(.value.check): served \(.value.served | tojson) != truth \(.value.truth | tojson)")' "$1")
  if [ "$(jq '((.steps // []) + (.checks // [])) | length' "$1")" = 0 ]; then bad="no steps or checks recorded"; fi
  if [ -n "$bad" ]; then echo "EXPECTATION MISMATCH in $(basename "$1"):" >&2; echo "$bad" >&2; mismatches=$((mismatches + 1)); fi
}
check() { # evidence file: compare every call's outcome (plus error code when failed/unsupported/blocked) with its expect
  local bad
  bad=$(jq -r '.calls | to_entries[] | (.value.result) as $r
      | ($r.outcome + (if ($r.outcome == "failed" or $r.outcome == "unsupported" or $r.outcome == "blocked") and (($r.errors // []) | length > 0) then ":" + $r.errors[0].code else "" end)) as $got
      | select(.value.expect == null or $got != .value.expect)
      | "\(.key) \(.value.tool): expected \(.value.expect // "(missing expect)"), got \($got)"' "$1")
  # Data checks: every `assert` a fixture declared must hold (outcome alone is not conformance).
  bad="$bad$(jq -r '.calls | to_entries[] | .key as $i | .value as $c | ($c.asserts // [])[] | select(.ok != true)
      | "\n\($i) \($c.tool): assert failed: \(.assert) (got \(.got | tojson))"' "$1")"
  if [ -n "$bad" ]; then echo "EXPECTATION MISMATCH in $(basename "$1"):" >&2; echo "$bad" >&2; mismatches=$((mismatches + 1)); fi
}
db=$(fresh lifecycle); python3 "$wt/$rel/tests/lifecycle.py" "$bin" "$db" "$out/lifecycle-gateway-independence.json"; stamp "$out/lifecycle-gateway-independence.json" "$db"
# Lifecycle steps marked ok:false fail the run (ok:null steps are recorded observations).
if [ -n "$(jq -r '.steps[] | select(.ok == false) | .step' "$out/lifecycle-gateway-independence.json")" ]; then echo "EXPECTATION MISMATCH in lifecycle-gateway-independence.json" >&2; jq -r '.steps[] | select(.ok == false) | .step' "$out/lifecycle-gateway-independence.json" >&2; mismatches=$((mismatches + 1)); fi
# MCP 2026-07-28 (no initialize; delete approval by SEP-2322 multi round-trip; gateway headers).
db=$(fresh mrtr); if ! python3 "$wt/$rel/tests/mrtr_delete.py" "$bin" "$db" "$out/delete-mrtr-wire.json"; then echo "EXPECTATION MISMATCH in delete-mrtr-wire.json" >&2; mismatches=$((mismatches + 1)); fi
stamp "$out/delete-mrtr-wire.json" "$db"; check_steps "$out/delete-mrtr-wire.json"
# MCP-01 protocol sections (the conformance-runs probe, repeatable with asserts).
db=$(fresh cross); if ! "$py" "$wt/$rel/tests/cross_owner.py" "$bin" "$db" "$wt/$rel/tests/fixtures/write-originals" "$out/cross-owner-routing.json"; then echo "EXPECTATION MISMATCH in cross-owner-routing.json" >&2; mismatches=$((mismatches + 1)); fi; stamp "$out/cross-owner-routing.json" "$db"; check_steps "$out/cross-owner-routing.json"
# Review F5: SIGTERM while background touch 1 runs, then restart (small Rust corpus, several batches).
db=$(fresh f5); if ! "$py" "$wt/$rel/tests/shutdown_touch1.py" "$bin" "$db" "$wt/$rel/README.md:$wt/$rel/PHASE1-CONFORMANCE.md:$wt/$rel/src/touch1.rs:$wt/$rel/src/remote.rs:$wt/$rel/src/service.rs" "$wt/$rel" "$tgt" "$out/shutdown-touch1.json"; then echo "EXPECTATION MISMATCH in shutdown-touch1.json" >&2; mismatches=$((mismatches + 1)); fi; stamp "$out/shutdown-touch1.json" "$db"; check_steps "$out/shutdown-touch1.json"
# Review F3: a reference database written by the last binary before the layout change (55ea45a,
# built from its own clean worktree) reads exactly like the new layout with this binary.
legacy_sha=55ea45a; lwt="$scratch/evidence-legacy-$legacy_sha"; rm -rf "$lwt"; git -C "$repo" worktree add -q --detach "$lwt" "$legacy_sha"
(cd "$lwt/$rel" && CARGO_TARGET_DIR="$scratch/legacy-target" cargo build --release -q); git -C "$repo" worktree remove --force "$lwt"
db=$(fresh legacy); if ! "$py" "$wt/$rel/tests/legacy_layout.py" "$scratch/legacy-target/release/jitk-ladybug" "$bin" "$db" "$wt/$rel/tests/fixtures/write-originals" "$out/f3-legacy-layout.json"; then echo "EXPECTATION MISMATCH in f3-legacy-layout.json" >&2; mismatches=$((mismatches + 1)); fi
jq --arg l "$(git -C "$repo" rev-parse $legacy_sha)" '.legacy_commit = $l' "$out/f3-legacy-layout.json" > "$out/f3-legacy-layout.json.tmp" && mv "$out/f3-legacy-layout.json.tmp" "$out/f3-legacy-layout.json"; stamp "$out/f3-legacy-layout.json" "$db"; check_steps "$out/f3-legacy-layout.json"
db=$(fresh f3storage); if ! "$py" "$wt/$rel/tests/f3_storage.py" "$scratch/legacy-target/release/jitk-ladybug" "$bin" "$db" "$wt/$rel/tests/fixtures/write-originals" "$wt/$rel" "$tgt" "$out/f3-reference-storage.json"; then echo "EXPECTATION MISMATCH in f3-reference-storage.json" >&2; mismatches=$((mismatches + 1)); fi
jq --arg l "$(git -C "$repo" rev-parse $legacy_sha)" '.legacy_commit = $l' "$out/f3-reference-storage.json" > "$out/f3.tmp" && mv "$out/f3.tmp" "$out/f3-reference-storage.json"; stamp "$out/f3-reference-storage.json" "$db"; check_steps "$out/f3-reference-storage.json"
db=$(fresh mcp01); if ! "$py" "$wt/$rel/tests/mcp01_protocol.py" "$bin" "$db" "$out/mcp01-protocol-wire.json"; then echo "EXPECTATION MISMATCH in mcp01-protocol-wire.json" >&2; mismatches=$((mismatches + 1)); fi
stamp "$out/mcp01-protocol-wire.json" "$db"; check_steps "$out/mcp01-protocol-wire.json"
for name in read resolve ranked write tools tools-a2a unicode delete delete-nocap delete-http parsers dispatch ukc01 native unsupported phase1 profile count imported projects extractor faultenv resources paging ukc09-investigation ukc15-roundtrip ukc16-woburn honest retrieval encoder walk reference reference-observation remote-maint tree-query; do
  db=$(fresh "$name"); "$py" "$wt/$rel/tests/wire_calls.py" "$here/tests/fixtures/$name-calls.json" "$db" "$out/$name-wire.json" -- "$bin" mcp || true  # expected refusals (e.g. unknown id) count as failed calls; content is the evidence
  stamp "$out/$name-wire.json" "$db"
  check "$out/$name-wire.json"
done
# native-ingestion.md:32: the reference-mode observation served from storage (reference-observation-wire.json)
# compared by digest with an independent run of the same extractor over the re-read original
# (cargo test reference_observation_digest, same commit and target). Each check is served-vs-truth.
rm -f "$out/reference-observation-digest.json"
(cd "$wt/$rel" && JITK_ROBS_WIRE="$out/reference-observation-wire.json" JITK_ROBS_OUT="$out/reference-observation-digest.json" CARGO_TARGET_DIR="$tgt" \
  cargo test --release -q reference_observation_digest -- --ignored >/dev/null 2>&1) || echo "reference_observation_digest test failed" >&2
stamp "$out/reference-observation-digest.json" "$(fresh robsdigest)"; check_steps "$out/reference-observation-digest.json"
# SDF-ID-01: the identity the runtime serves, checked against the repository at the stamped commit
# (computed here from git and the files, independently of the runtime).
kp="$wt/${rel%/research/ladybug/runtime}"
want_rev=$(git -C "$kp" log -1 --format=%H -- SDF contracts methods core ':(glob)conformance/*.md')
want_sdf=$(sed -n 's/^## Framework release: \(.*\)$/\1/p' "$kp/SDF/README.md" | head -1)
want_impl=$(sed -n 's/^version = "\(.*\)"$/\1/p' "$wt/$rel/Cargo.toml" | head -1)
idf="$out/phase1-wire.json"
# Each served value is compared with its repository or binary truth as its own check
# (check_steps re-reads every one): spec_revision vs git, sdf_version vs SDF/README.md,
# implementation_version and serverInfo.version vs Cargo.toml.
ident=$(jq -c '[.calls[] | .result.data.identity? | select(. != null)][0]' "$idf")
srv=$(jq -r '.sessions["2025-11-25"][0].reply.result.serverInfo.version' "$out/mcp01-protocol-wire.json")
jq -n --argjson id "$ident" --arg wr "$want_rev" --arg ws "$want_sdf" --arg wi "$want_impl" --arg srv "$srv" --arg c "$sha" \
  'def cmp($name; $served; $truth; $basis): {check: $name, served: $served, truth: $truth, truth_basis: $basis, ok: ($served == $truth and $truth != "")};
   {check: "SDF-ID-01 identity vs repository", commit: $c, checks: [
     cmp("capabilities identity.spec_revision"; $id.spec_revision; $wr; "git log -1 --format=%H -- SDF contracts methods core conformance/*.md at the stamped commit"),
     cmp("capabilities identity.sdf_version"; $id.sdf_version; $ws; "SDF/README.md \"## Framework release\" line at the stamped commit"),
     cmp("capabilities identity.implementation_version"; $id.implementation_version; $wi; "runtime Cargo.toml version at the stamped commit"),
     cmp("initialize serverInfo.version"; $srv; $wi; "runtime Cargo.toml version at the stamped commit")]}' > "$out/sdf-id-check.json"
stamp "$out/sdf-id-check.json" "$(fresh sdfid)"; check_steps "$out/sdf-id-check.json"
# R-1.14: the stamped binary links no Python library. Truth = the dynamic library table of the
# exact stamped binary (otool -L on macOS, ldd elsewhere) and that binary's own sha256.
libs=$( (otool -L "$bin" 2>/dev/null || ldd "$bin") | tail -n +2 | awk '{print $1}')
jq -n --arg l "$libs" --arg b "$bin_sha" --arg rb "$(shasum -a 256 "$bin" | cut -d' ' -f1)" \
  '($l | split("\n") | map(select(length > 0))) as $libs | ($libs | map(select(test("python"; "i")))) as $py
   | {check: "R-1.14 linked libraries", binary_sha256: $b, libraries: $libs, checks: [
     {check: "libraries read from the stamped binary", served: $rb, truth: $b, truth_basis: "sha256 of the binary every fixture in this stamp ran", ok: ($rb == $b)},
     {check: "library table non-empty (the read worked)", served: (($libs | length) > 0), truth: true, ok: (($libs | length) > 0)},
     {check: "no linked library matches python", served: $py, truth: [], truth_basis: "dynamic library table of the stamped binary", ok: ($py == [])}]}' > "$out/linked-libraries.json"
stamp "$out/linked-libraries.json" "$(fresh linked)"; check_steps "$out/linked-libraries.json"
# Fault-injection build of the same commit (cargo feature fault-injection; the release binary
# above has no injection path). Its fixture forces later-step failures (scan observed links,
# reset_knowledge after the clear) and asserts partial-with-receipt and full rollback.
(cd "$wt/$rel" && CARGO_TARGET_DIR="$tgt-faults" cargo build --release -q --features fault-injection)
fbin="$tgt-faults/release/jitk-ladybug"
db=$(fresh faults); "$py" "$wt/$rel/tests/wire_calls.py" "$here/tests/fixtures/faults-calls.json" "$db" "$out/faults-wire.json" -- "$fbin" mcp || true
stamp "$out/faults-wire.json" "$db"
jq --arg f "$(shasum -a 256 "$fbin" | cut -d' ' -f1)" '.provenance.fault_injection_binary_sha256 = $f | .provenance.build = "cargo build --release --features fault-injection"' "$out/faults-wire.json" > "$out/faults-wire.json.tmp" && mv "$out/faults-wire.json.tmp" "$out/faults-wire.json"
check "$out/faults-wire.json"
# native-ingestion.md:48, uncertain outcomes, one case per write path class (fault-injection build):
#   local: an acknowledged COMMIT whose acknowledgement is lost (JITK_LADYBUG_FAULT=commit_ack);
#   owner-routed and remote (stdio proxy): the owner holding the database dies right after its
#   acknowledged COMMIT (abort_after_commit), a real dropped connection (cargo test fault_wire).
db=$(fresh uncertain); "$py" "$wt/$rel/tests/wire_calls.py" "$here/tests/fixtures/faults-uncertain-calls.json" "$db" "$out/faults-uncertain-wire.json" -- "$fbin" mcp || true
stamp "$out/faults-uncertain-wire.json" "$db"
jq --arg f "$(shasum -a 256 "$fbin" | cut -d' ' -f1)" '.provenance.fault_injection_binary_sha256 = $f | .provenance.build = "cargo build --release --features fault-injection"' "$out/faults-uncertain-wire.json" > "$out/faults-uncertain-wire.json.tmp" && mv "$out/faults-uncertain-wire.json.tmp" "$out/faults-uncertain-wire.json"
check "$out/faults-uncertain-wire.json"
rm -f "$out/faults-uncertain-routed-remote.json"
(cd "$wt/$rel" && JITK_FAULT_BIN="$fbin" JITK_RELEASE_BIN="$bin" JITK_FAULT_OUT="$out/faults-uncertain-routed-remote.json" CARGO_TARGET_DIR="$tgt" \
  cargo test --release -q fault_wire -- --ignored >/dev/null 2>&1) || echo "fault_wire test failed" >&2
stamp "$out/faults-uncertain-routed-remote.json" "$(fresh uncertainrr)"
jq --arg f "$(shasum -a 256 "$fbin" | cut -d' ' -f1)" '.provenance.fault_injection_binary_sha256 = $f' "$out/faults-uncertain-routed-remote.json" > "$out/faults-uncertain-routed-remote.json.tmp" && mv "$out/faults-uncertain-routed-remote.json.tmp" "$out/faults-uncertain-routed-remote.json"
check_steps "$out/faults-uncertain-routed-remote.json"
# Unit tests of the same commit, built into the same target, as a stamped receipt (names and results).
# The model env (JITK_LADYBUG_MODEL_PATH/_DIGEST) comes from the caller; admit_local_fixtures runs
# into a fresh disposable dir.
tdir="$scratch/evidence-cargo-test"; rm -rf "$tdir"; mkdir -p "$tdir"
tlog=$(cd "$wt/$rel" && JITK_ADMIT_TEST_DIR="$tdir" CARGO_TARGET_DIR="$tgt" cargo test --release -- --test-threads=1 2>&1) && trc=0 || trc=$?
printf '%s\n' "$tlog" | grep -E '^test .* \.\.\. ' | sed -E 's/^test (.*) \.\.\. (.*)$/\1\t\2/' \
  | jq -R -s --arg c "$sha" --arg b "$bin_sha" --argjson rc "$trc" --arg summary "$(printf '%s\n' "$tlog" | grep -E '^test result:' | tail -1)" \
    '{tests: [split("\n")[] | select(length > 0) | split("\t") | {name: .[0], result: .[1]}], summary: $summary, exit_code: $rc,
      provenance: {commit: $c, binary_sha256: $b, command: "cargo test --release -- --test-threads=1 (JITK_ADMIT_TEST_DIR set, model env from caller)"}}' > "$out/cargo-test.json"
if [ "$trc" -ne 0 ]; then echo "cargo test failed (exit $trc)" >&2; mismatches=$((mismatches + 1)); fi
if grep -l -E '[0-9a-f]{32}\.[0-9a-f]{64}' "$out"/*.json; then echo "receipt-shaped value left in evidence" >&2; exit 1; fi
echo "evidence for $sha (binary $bin_sha)"
if [ "$mismatches" -gt 0 ]; then echo "$mismatches evidence file(s) with expectation mismatches" >&2; exit 1; fi
