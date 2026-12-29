> RC3 update: the universal application is now JITK Capture. The old runtime described here is retired; current invocation is `jitk-capture read-mcp`. See [the SDF](../../../SDF/README.md#jitk-capture--architectural-naming-decision-2026-12-29).

# Universal Read

Read has exactly the same storage selection principle as Write. Select a configured storage and send the selected storage MCP its own command. The read boundary knows nothing of the provider's query language, schema, database, graph, ranking, embeddings or learned-use data. It does not implement, translate, or replace retrieval algorithms.

## Public MCP tools

- Invoke `read_capabilities` with `{"storage":"<configured-name>"}` to discover the actual advertised native read tool names and input schemas.
- Invoke `read` with `{"storage":"<configured-name>","tool":"<exact-native-tool-name>","arguments":{...}}` to forward that tool name and argument object unchanged to the selected storage MCP.
- Omit `storage` to select `JITK_STORAGE`, the same setting used by Write. The existing default is ladybug.
- Discover native tools for the selected target, never infer a tool name from another provider. Send the actual required graph/branch/project/identity/options in the native arguments, as documented by that MCP.
- Treat the returned native result and its errors as authoritative. No automatic fallback, fusion, original read, or invented retrieval receipt is performed.

Both tools are exposed on the existing MCP. They are dispatched before any native database is opened by the idle handler. The independent `jitk-ladybug read-mcp` stdio entry point exposes only these two universal commands and requires no database path or parser initialization. Existing native provider tools are retained because they are the storage MCP endpoints that own their implementation, not the universal Read surface.

## Configuration

Set the existing `JITK_STORAGE` name and configure each provider's MCP endpoint using environment settings on the owner, not tool arguments. For a storage named `example`, use:

- `EXAMPLE_MCP_URL`: its actual stateless Streamable HTTP MCP URL.
- `EXAMPLE_MCP_TOKEN` (or the existing `EXAMPLE_TOKEN`): optional bearer token. Alternatively use `EXAMPLE_MCP_TOKEN_FILE` to read the existing owner-only credential file without copying the token into configuration.
- `EXAMPLE_MCP_HEADERS_JSON`: optional owner-configured string headers required by that MCP's own authorization/binding protocol.
- `EXAMPLE_MCP_READ_TOOLS`: optional comma-separated native read tool names explicitly approved by the host when the MCP does not declare a read-only annotation. Explicitly non-read-only or destructive tools are refused.

The existing OmniGraph writer connection already uses `OMNIGRAPH_MCP_URL` and `OMNIGRAPH_TOKEN`. The Ladybug MCP must likewise be addressed through its actual MCP endpoint and authorization/binding headers, never through a database handle. Keep credentials outside this document and out of caller payloads. Configure an existing authorized provider; do not create another storage instance. The existing Q upgrade hook configures the Ladybug endpoint from its installed LaunchAgent port and reuses its existing token file and binding header, adds no service, and verifies a native MCP receipt through universal Read before accepting the upgrade.

## Acceptance

The handoff at commit `0059b6fce53c040a53b4b1eb2f009a014375580e` is preserved as executable MCP requests in [tests/fixtures/universal-read-handoff-calls.json](tests/fixtures/universal-read-handoff-calls.json): twelve reconstructed search calls and one direct Resonance activation. The three vector requests use the actual advertised `vector_metric` input rather than the reconstructed `metric` spelling. The earlier elapsed times, KPs and outcomes are baseline evidence, not a new runtime acceptance. The native graph algorithm discovery is on the provider's neighbors schema; the old hybrid is not Combinatrix.

- Discover the actual native tool inventory for Ladybug and OmniGraph separately. `read_capabilities` returns authorized read tools and the complete native tool inventory; discovery alone does not make an unapproved command callable.
- Invoke each already-proven retrieval call using its exact native MCP tool name and arguments through universal Read.
- Switch the storage selector and use that provider's actual native tool schemas. Do not translate one provider's command or substitute another algorithm.
- Compare direct native MCP results with the universal Read results on the same scope and inputs, including native errors.
- Verify the standalone router starts without a database path or parser configuration.
- Report unavailable native tools or missing evidence as such, not as a failed or successful retrieval.

These are acceptance checks, not a claim that both deployed MCP endpoints have already been tested through this revision.

## Release 3, Any Storage (2026-12-28): supersedes "Configuration" above

The `<NAME>_MCP_*` environment settings are gone. A storage is an entry of the storage list, `$JITK_STORAGES` or else `$JITK_HOME/storages.json` ([example](../../../languages/rust/storages/storages.example.json)), shared with Write: `url` or `command`/`args`; `headers`; `headersHelper` or `tokenFile` for the login; `readTools` (was `<NAME>_MCP_READ_TOOLS`); `timeout` in milliseconds (default 60000). Calls are made by the official Rust MCP SDK's client over Streamable HTTP or a child process. Redirects are not followed, a lost session is not reopened to send again, and an answer is at most 32 MiB. The upgrade script creates the list when there is none and never overwrites it.

- 2026-12-28: no unit test reads `tests/fixtures/universal-read-handoff-calls.json` any more (the payload tests went with the hand-built client); it remains as recorded requests.

## Release 3 (2026-12-28): the universal program is separate (supersedes the `jitk-ladybug read-mcp` entry point above)

`jitk-ladybug read-mcp` is removed. The same three tools are served by `jitk-capture read-mcp`, a program that links no storage engine, so turning Ladybug off or reinstalling it does not stop Read or Write. Host entries that start `jitk-ladybug read-mcp` must be changed to it.
