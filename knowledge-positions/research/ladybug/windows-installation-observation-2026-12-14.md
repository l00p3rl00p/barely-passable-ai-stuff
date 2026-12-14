# Field evidence — Windows installation, 2026-12-14

> Operator-supplied Claude installation log. Observations are reported, not independently reproduced. Local patches are not approved fixes or conformance evidence. Preserve the common parse/emit/write and knowledge operation architecture; platform-specific packaging and runtime compatibility belong at the distribution/platform boundary. No work documents or credentials are included in the supplied log. MCP handshake is not end-to-end admission/retrieval acceptance.

---

# JITK-Ladybug Installation Log — Windows (Corporate Environment)

**Date:** 2026-12-14  
**Environment:** Windows 11 Enterprise, Python 3.13, Claude Code (VSCode extension)  
**Goal:** Establish JITK design intelligence system using Ladybug as the persistent knowledge engine.

Paths use `%USERPROFILE%` for the user home directory.

---

## What JITK-Ladybug Is

JITK (Just-In-Time Knowledge) is a methodology for acquiring, connecting, retaining and applying knowledge across conversations. Ladybug is an embeddable graph database with vector search, used as the persistent knowledge store. The `jit-ladybug` service layer wraps Ladybug with MCP tools that Claude uses for knowledge admission, retrieval, enrichment and reasoning.

The system has three layers:
- **Ladybug** (`ladybug` Python package) — the graph database engine (Rust native core, Python wrapper)
- **jitk-ladybug** — the JITK service layer (Python, source at `l00p3rl00p/barely-passable-ai-stuff`)
- **Claude MCP** — connects Claude to jitk-ladybug via stdio MCP protocol

---

## Installation Steps on Windows

### Step 1 — Python `ladybug` package

The package was already installed (`pip show ladybug` confirmed v0.23.1). However, it failed to load because the native C API shared library (DLL) was missing.

**Root cause:** The Windows wheels on PyPI do not bundle `lbug_shared.dll`. The bundled `.pyd` extension also depends on OpenSSL 3.x (`libssl-3-x64.dll`, `libcrypto-3-x64.dll`) which are not part of Windows.

**Discovery process:**
1. Confirmed the Python package was installed but `import ladybug` failed with "DLL load failed"
2. The `_lbug_capi.py` code revealed it searches for `lbug_shared.dll` (Windows) in `lib/` subdirs of site-packages parents — NOT in the package directory itself
3. Downloaded `liblbug-windows-x86_64.zip` from the LadybugDB/ladybug GitHub releases (v0.23.1)
4. `LoadLibrary` on `lbug_shared.dll` returned error 126 (ERROR_MOD_NOT_FOUND) — still a dependency issue
5. Parsed the PE32+ import table manually to find the DLL's dependencies
6. **Key finding:** `lbug_shared.dll` and the bundled `.pyd` both require `libssl-3-x64.dll` and `libcrypto-3-x64.dll` (OpenSSL 3.x Windows naming convention)
7. **Resolution:** Python 3.13 ships `libssl-3.dll` and `libcrypto-3.dll` in its `DLLs/` directory. These are the same OpenSSL 3.x libraries but named without the `-x64` suffix.
8. Copied them with the correct names into `Python313\DLLs\`:
   - `libssl-3.dll` → `libssl-3-x64.dll`
   - `libcrypto-3.dll` → `libcrypto-3-x64.dll`

**Result:** `python -c "import ladybug; print(ladybug.Database.get_version())"` → `0.23.1` ✅

**Files placed:**
- `%LOCALAPPDATA%\Programs\Python\Python313\DLLs\libssl-3-x64.dll` (copy of libssl-3.dll)
- `%LOCALAPPDATA%\Programs\Python\Python313\DLLs\libcrypto-3-x64.dll` (copy of libcrypto-3.dll)
- `%LOCALAPPDATA%\Programs\Python\Python313\Lib\site-packages\lib\lbug_shared.dll` (from GitHub release)

---

### Step 2 — jitk-ladybug service layer

**Source:** `https://github.com/l00p3rl00p/barely-passable-ai-stuff` → `knowledge-positions/research/ladybug/`

**Package:** `jitk-ladybug` (entry point: `jitk-ladybug` → `jitk_ladybug_runtime.entrypoint:main`)

**Python dependencies:** `ladybug==0.23.1`, `pyarrow==26.0.1`, `mcp==2.3.0`, `PyYAML==6.0.3`, `jsonschema==4.26.0`, `networkx==3.7`, `model2vec==0.11.0`

**Native adapter:** Rust binary for PDF/document text extraction — requires `cargo`.

---

## Lessons Learned

### 1. The install.sh is macOS/Linux-only
The reference installer uses `bash`, `uv`, and Rust toolchain. None of the three install targets (macOS launchd, Linux systemd, managed service) work on Windows. The Windows path requires manual installation.

### 2. The Python `ladybug` package is broken on Windows out of the box
The PyPI package for Windows is missing its native DLL. Installing from PyPI alone is insufficient — `import ladybug` will fail until the DLL and its OpenSSL dependencies are resolved.

### 3. OpenSSL 3.x naming convention mismatch
The `lbug_shared.dll` and bundled `.pyd` expect `libssl-3-x64.dll` / `libcrypto-3-x64.dll` (the MinGW/MSYS2/Windows naming), but Python ships them without the `-x64` suffix. Creating copies with the correct names resolves this.

### 4. PE import table parsing
To diagnose DLL dependency failures on Windows (error 126) without Visual Studio tools, the PE32+ import directory is at `optional_header_offset + 120` (not +104 for PE32). Error 126 (`ERROR_MOD_NOT_FOUND`) when loading a DLL by full path always means a *transitive* dependency is missing, not the DLL itself.

### 5. The jitk-ladybug service IS the MCP server
The `jitk-ladybug` CLI binary runs as an MCP stdio server. It is configured as an MCP server in `~/.claude/settings.json` or equivalent. All JITK tools (search, enrich, retrieve, etc.) are served through this single stdio process.

### 6. Rust IS required — the native extractor is mandatory
The JITK architecture requires the native Rust extractor for ALL source admission (both local and HTTPS). Web sources are not fetched by Python — the Rust binary handles all extraction. Rust installed via `winget install Rustlang.Rustup` (cargo 1.100.1 / rustc 1.100.1).

### 7. MSVC linker is not present on this machine — GNU toolchain required
Default Rust on Windows targets `x86_64-pc-windows-msvc`, requiring Visual Studio Build Tools (`link.exe`). This machine has no MSVC installation and no admin rights to install VS Build Tools. Solution: install the MinGW/GCC toolchain and switch Rust to the GNU target.

**Steps taken:**
1. `winget install BrechtSanders.WinLibs.POSIX.UCRT.LLVM --scope user` — installs GCC 16.2.0 + LLVM to `%LOCALAPPDATA%\Microsoft\WinGet\Packages\BrechtSanders...`
2. `rustup target add x86_64-pc-windows-gnu` — adds the target's standard library
3. `rustup toolchain install stable-x86_64-pc-windows-gnu` — installs full GNU host toolchain (required so build scripts also use GCC, not MSVC)
4. `.cargo/config.toml` in build dir points `[target.x86_64-pc-windows-gnu]` at WinLibs GCC
5. Build with `cargo +stable-x86_64-pc-windows-gnu build --release`

**Gotcha:** Adding just `rustup target add x86_64-pc-windows-gnu` is NOT enough. Build scripts (proc-macro2, getrandom, etc.) are compiled for the host platform. If the host toolchain is MSVC, they still invoke `link.exe` even when the cross-compile target is GNU. Installing the full `stable-x86_64-pc-windows-gnu` toolchain and switching host resolves this.

**Second gotcha:** `dlltool.exe` (from MinGW binutils, used to generate Windows import libraries) must be on PATH. It is included in WinLibs but not automatically added to PATH — the WinLibs bin directory must be explicitly prepended to `$env:PATH` before `cargo build`.

### 8. MCP server invocation
`jitk-ladybug mcp` (with `JITK_HOME` set) starts the stdio MCP server using auto-discovered default database.  
`jitk-ladybug --db <path.lbdb> mcp` starts with an explicit database path (avoid this — use JITK_HOME).

The jitk-ladybug.exe script is at `%LOCALAPPDATA%\Programs\Python\Python313\Scripts\jitk-ladybug.exe`.

**PowerShell invocation requires `&` (call operator)** when the command starts with a quoted path:
```powershell
& "$env:LOCALAPPDATA\Programs\Python\Python313\Scripts\jitk-ladybug.exe" mcp
```
Without `&`, PowerShell treats the quoted string as a value expression and rejects `mcp` as an unexpected token.

### 9. `os.O_NOFOLLOW` is Unix-only
`jitk_ladybug.py` uses `os.O_NOFOLLOW` as a file open flag. This constant does not exist on Windows.

**Fix:** Added `_O_NOFOLLOW = getattr(os, 'O_NOFOLLOW', 0)` at top of `jitk_ladybug.py` and replaced all 3 references to `os.O_NOFOLLOW` with `_O_NOFOLLOW`.  
**File:** `%LOCALAPPDATA%\Programs\Python\Python313\Lib\site-packages\jitk_ladybug_runtime\jitk_ladybug.py`

### 10. `fcntl` module does not exist on Windows
`jitk_ladybug.py` and `database_management.py` import `fcntl` for file locking. Python on Windows has no `fcntl` module.

**Fix:** Created `%LOCALAPPDATA%\Programs\Python\Python313\Lib\site-packages\fcntl.py` — a Windows shim implementing `flock()` using `pywin32` (`win32file.LockFileEx`) with an `msvcrt.locking` fallback.

**Key detail:** `flock(fd, op)` on Unix accepts both integers and file objects. The shim must do the same — pass `fd if isinstance(fd, int) else fd.fileno()` before calling `msvcrt.get_osfhandle()`.

### 11. Windows file locking: Ladybug owns the database file lock
On Linux/macOS, `flock()` is per-process — a process can re-acquire a lock it holds through a different fd. On Windows, `LockFileEx` is per-handle. After Ladybug's Rust core opens and locks the database file, any attempt to `LockFileEx` the same byte range through a second handle (from Python) fails with error 33 (`ERROR_LOCK_VIOLATION`).

The `jitk_ladybug.py` code already handles this for Darwin with `sys.platform != 'darwin'` guards. The same exemption must be applied to Windows.

**Fix:** Changed both `sys.platform != 'darwin'` guards on the database file `flock` calls to `sys.platform not in ('darwin', 'win32')`.  
**Lines:** 139 and 148 of `jitk_ladybug.py`.

The `.lock` file (not the database file) still provides multi-process mutual exclusion on Windows — this is unaffected.

### 12. MCP server not loading in Claude Code VS Code extension
Claude Code reads `~/.claude/settings.json` for MCP servers, but `jitk-ladybug` returned "failed to connect" on startup. Root cause: Python stdout is fully buffered when stdout is a pipe (not a TTY). The MCP initialize response sits in Python's output buffer and never reaches Claude Code, which times out waiting.

**Fix:** Add `PYTHONUNBUFFERED=1` to the env block in settings.json:
```json
"env": {
  "PYTHONUNBUFFERED": "1",
  ...
}
```
This forces Python to flush stdout after every write, so the JSON-RPC response is delivered immediately.

---

## Status

| Component | Status | Notes |
|---|---|---|
| `ladybug` Python package | ✅ Working | DLL + OpenSSL naming fix applied |
| `jitk-ladybug` service | ✅ Working | fcntl shim + O_NOFOLLOW + Windows flock guards |
| Rust toolchain | ✅ Installed | rustc 1.100.1, stable-x86_64-pc-windows-gnu |
| WinLibs GCC | ✅ Installed | GCC 16.2.0 at `%LOCALAPPDATA%\Microsoft\WinGet\Packages\BrechtSanders...` |
| Native adapter binary | ✅ Built | 111MB at `%USERPROFILE%\jitk\native-adapter-build\target\release\jitk-ladybug-native-adapter.exe` |
| PDFium DLL | ✅ Ready | `%USERPROFILE%\jitk\pdfium\8125\lib\pdfium.dll` (build 8125) |
| JITK database | ✅ Created | `%USERPROFILE%\jitk\jit-ladybug\databases\jitk-knowledge\jitk-knowledge.lbdb` |
| MCP server config | ✅ Configured | `~/.claude/settings.json` mcpServers.jitk-ladybug |
| MCP server handshake | ✅ Verified | Returns capabilities + server info `just-in-time-knowledge-ladybug v0.6.34rc5` |
| Design knowledge admission | ⏳ Pending | Requires MCP to connect successfully in Claude Code |

---

## MCP Server Configuration (~/.claude/settings.json)

```json
"jitk-ladybug": {
  "command": "%LOCALAPPDATA%\\Programs\\Python\\Python313\\Scripts\\jitk-ladybug.exe",
  "args": ["--db", "%USERPROFILE%\\jitk\\jit-ladybug\\databases\\jitk-knowledge\\jitk-knowledge.lbdb", "mcp"],
  "env": {
    "PYTHONUNBUFFERED": "1",
    "JITK_LADYBUG_EXTRACTOR": "%USERPROFILE%\\jitk\\native-adapter-build\\target\\release\\jitk-ladybug-native-adapter.exe",
    "PDFIUM_DYNAMIC_LIB_PATH": "%USERPROFILE%\\jitk\\pdfium\\8125\\lib\\pdfium.dll"
  }
}
```

Note: `%USERPROFILE%` and `%LOCALAPPDATA%` must be expanded to full paths in the actual settings.json — environment variable syntax is used here for readability only.

---

## Windows Patches Applied to Installed Packages

| File | Change |
|---|---|
| `site-packages\fcntl.py` | Created: Windows shim for fcntl.flock() using pywin32 / msvcrt |
| `site-packages\jitk_ladybug_runtime\jitk_ladybug.py` | Added `_O_NOFOLLOW = getattr(os, 'O_NOFOLLOW', 0)` (line 4), replaced all 3 `os.O_NOFOLLOW` references, changed 2 `sys.platform != 'darwin'` guards to `not in ('darwin', 'win32')` |
| `site-packages\lib\lbug_shared.dll` | Placed from GitHub release v0.23.1 |
| `Python313\DLLs\libssl-3-x64.dll` | Copied from Python's own `libssl-3.dll` |
| `Python313\DLLs\libcrypto-3-x64.dll` | Copied from Python's own `libcrypto-3.dll` |

---

## Build Directory Layout (Native Adapter)

```
%USERPROFILE%\jitk\native-adapter-build\
  Cargo.toml
  Cargo.lock
  src\main.rs
  src\source_access.rs       (patched: #[cfg(unix)] guard on PermissionsExt)
  src\shared_payload.rs
  .cargo\config.toml         (linker = WinLibs x86_64-w64-mingw32-gcc.exe)
```

Build command:
```powershell
$winlibsBin = "$env:LOCALAPPDATA\Microsoft\WinGet\Packages\BrechtSanders.WinLibs.POSIX.UCRT.LLVM_Microsoft.Winget.Source_8wekyb3d8bbwe\mingw64\bin"
$env:PATH = "$env:USERPROFILE\.cargo\bin;$winlibsBin;$env:PATH"
$env:PDFIUM_DYNAMIC_LIB_PATH = "$env:USERPROFILE\jitk\pdfium\8125\lib\pdfium.dll"
cargo +stable-x86_64-pc-windows-gnu build --release --manifest-path "$env:USERPROFILE\jitk\native-adapter-build\Cargo.toml"
```

Output binary: `%USERPROFILE%\jitk\native-adapter-build\target\release\jitk-ladybug-native-adapter.exe`