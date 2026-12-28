# JITK 0.7.0-rc.1 — release packaging milestone

This development stage was selected for release-candidate packaging on the permanent `release` branch. The architectural milestone is construction of Knowledge Positions in memory before writing to the designated storage, rather than database-first processing.

The shared Model2Vec 0.6.0 encoder is a development architecture change, not a release-only patch. Xberg extracts native information; the shared encoder supplies admission and retrieval embeddings. See [extractor architecture and post-upgrade checks](languages/rust/universal-extractor/README.md#post-upgrade-checks-required).

Release packaging workflow commit: `4f20974a9f927ea7fc6140784813e8bd6df2ecc2` on `release`. The workflow builds the macOS arm64 executable, packages it, tests the extracted executable and publishes a prerelease only after success. Package creation and installation acceptance are not yet verified. This candidate is not a stable release. No development merge is implied.
