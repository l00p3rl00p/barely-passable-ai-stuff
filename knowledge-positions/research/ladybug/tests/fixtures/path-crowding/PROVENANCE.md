# Path-crowding fixture provenance

Made-up originals written for `tests/test_profile_input_version.py`. They
reproduce the condition measured on the operator's real source (a short-unit
file whose path holds the query word "agents", next to a personas file whose
content is about chaos-monkey style disruption):

- `agent/agents/review-agent.md`: many short sections, unrelated content;
  only its path matches the query.
- `personas/test-personas.md`: passages about chaos monkey and random
  failure injection.

Measured with the pinned local model for "chaos monkey agents" (persona
passages in the top 10): base `88e9aad` gives semantic 0/10 and n-gram 1/10;
the profile-input v2 fix gives semantic 9/10 and n-gram 5/10.

The relative paths are part of the fixture. If you edit the text, measure
again on both commits and update the test minimums.
