# Universal Access (Rust)
Provider-neutral source access over Apache OpenDAL. No MCP, parser, emitter or
database dependency. The crate names no provider, scheme, host or service option:
the locator selects a host-configured route, and OpenDAL resolves the service.

## Host configuration
Off by default. `JITK_ACCESS_CONFIG` names a JSON file owned by the host. Without it JITK reads local
files and public `https` addresses as it always did, and asks the human to sign in for anything else.

```json
{"sources":[{"prefix":"<locator prefix>","service":"<OpenDAL service name>",
  "options":{"<OpenDAL option>":"<value>"},
  "credentials":{"<OpenDAL option>":"<environment variable or OS keyring item>"},
  "max_bytes":1048576,"timeout_seconds":30}]}
```

JSON holds no comments, so each setting is explained here.

| Setting | What it does | Why |
|---|---|---|
| `prefix` | The route serves this locator and everything below it. The longest match wins. | It is the approved scope: a locator without a route is refused (`source_scope_not_authorized`). |
| `service` | The OpenDAL service that reads it. | The code names no provider. Which services a binary contains is one line in the runtime's `Cargo.toml` (`fs`, `http`, `github`, `dropbox`, `gdrive` today). |
| `options` | Passed to that service unchanged. `root` must equal the path part of `prefix`. | Listed paths then line up with the locators. |
| `credentials` | Option name to the name of an existing environment variable or keyring item (service = account = name). | The value goes to the service only: never into this file, locators, logs or results. A missing one reports `login_required`. |
| `max_bytes`, `timeout_seconds` | Optional limits of this route. Leave out for no route limit. | The host's policy. JITK's own byte limit (`JITK_LADYBUG_REMOTE_MAX_BYTES`, at most 64 MiB) always applies as well. |

**What a route skips.** JITK's own `https` read refuses private network addresses and redirects. A
configured route reads through OpenDAL and **does not make those checks**: configure only sources you
trust. One exception keeps them: an `https` address on an `http` route without `credentials` is still
read by JITK's own read.

## Failures
Typed from OpenDAL error kinds: `login_required`, `access_configuration_required`,
`source_not_found_or_unauthorized` (not found with no credentials bound),
`source_not_found`, `unsupported_source_locator`, `source_rate_limited`,
`source_too_large`, `source_request_timeout`, `source_path_invalid`.

## Source identity
Original locator, SHA-256 of the bytes read, and the native ETag/version where
the service reports one. No replica is kept.

## Tests
```sh
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
JITK_ACCESS_CONFIG=access.json target/debug/jitk-access list <locator>
JITK_ACCESS_CONFIG=access.json target/debug/jitk-access read <locator>   # byte count and SHA-256 only
```
A guard test fails if production code contains any scheme or locator literal.
Not proven: reading any real GitHub, Dropbox or Google Drive source. These tests use a local folder.
