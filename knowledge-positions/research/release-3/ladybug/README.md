# Release 3 graph and structure on Ladybug through ladybug-mcp (work in progress, iss-r3-10)

Run the CI Mac binary `ladybug-mcp --db-path <COPY of db> --port N` under `env -i HOME=<scratch>` (else it looks for
extensions in the real ~/.lbdb); MCP tool `read {query}`. `lb.py` starts it; `lb1.py` counts; `lb2.py` has every Cypher tried.
Result: graph NO (paragraphs hang directly under the source), structure NO (target paragraphs have no startByte).
`LOAD EXTENSION algo` is not installed; installing it is a download and was not done.
