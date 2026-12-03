# Release 1 storage closeout — candidate, not release acceptance

Baseline is published branch ladybug-touch1-discovery at
0d2e1cc3f62bf04e675e85279c4e177ec424aa1c. The workspace restart lost
uncommitted earlier experiments; do not claim those are integrated.

Direct complete Touch 0 bulk writes remove emitter skeleton writes while
preserving existing incomplete-row recovery and independent native readback.
The new run uses pinned Ladybug 0.23.1, Arrow 26.0.1 and the settled native
adapter. Source bytes, canonical stored rows, edge identities and stable
native observations match baseline on eight fixtures. Exact source roots
resolve and repeat scans succeed. One paired observation per file, not a
statistical plateau. Empty fixture is deliberately zero bytes. Word fixture
is an actual upstream python-docx test file:
https://raw.githubusercontent.com/python-openxml/python-docx/master/tests/test_files/test.docx
(sha256 in priority.jsonl). Text, Markdown, Rust, Python and JSON are
repository source files; TypeScript is an existing telemetry source.
Use exact original files and the recorded digests to reproduce.

Native literal interning (experimental, not runtime) saved zero allocated
bytes on Word, Markdown and Python. Variable-list versus unused fixed-array
vector columns also saved zero bytes in the previous isolated experiment.
No custom compression codec or opaque payload was added.

Word 31,773 B: 6,156,288 -> 6,148,096 B; 1,739 KPs. A separate probe
measured native-only 1,945,600 B and total 6,160,384 B. Python 9,914 B:
6,078,464 -> 5,988,352 B; native-only 573,440 B versus total 5,988,352 B.
Existing relationship packer already stores endpoints natively, omits
redundant native containment data and refers to retained finding evidence
rather than copying all references. No additional semantic-edge compression
has been proven. Do not collapse distinct evidence or predicates.

Prior investigation (reported before workspace loss): 61 upstream parser
fixtures, 60 passed; TIFF failed at wrapper; code grouping experiments
reduced active rows but could increase allocation. RTF and ODT prototypes
worked for limited fixtures; legacy DOC still not integrated. No claim of
production parser efficiency plateau, full grouping acceptance or new
semantic-coverage acceptance. HTML not remeasured in this closeout.

Tests: interrupted native transport prefix preservation passed; 150 typed
COPY transactions / 75,000 rows with bounded plan lifetime, rollback and
reopen passed. These are focused checks, not full operational audit.

Next release gate: independent chaos/reviews and release audit. Do not
merge, promote, deploy or require an install based on this experiment.
Retain remaining larger compression and grouping work on roadmap; prioritize
Mission UI rather than another indefinite optimization cycle.
