# Windows engineering record — reported field evidence

Operator-supplied expanded installation log, including patch snippets and new compatibility shim. Preserved for independent review, not approved changes. No runtime code modified. Native build and standalone MCP handshake are reported successful; Claude client connection and source admission remain pending. Security and locking equivalence require verification before upstream adoption. Preserve the earlier observation separately.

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

---

## Engineering Record — Exact Changes

This section captures every source code change, newly created file, and build configuration applied during this Windows installation. All changes are verified working unless noted.

---

### NEW FILE: `site-packages\fcntl.py`

Created at: `%LOCALAPPDATA%\Programs\Python\Python313\Lib\site-packages\fcntl.py`

Python on Windows has no `fcntl` module. This shim implements the subset used by jitk-ladybug (`flock`, `LOCK_EX`, `LOCK_NB`, `LOCK_UN`). Primary path uses `pywin32`; fallback uses `msvcrt.locking`.

**Key design decision:** both branches normalize `fd` with `fd if isinstance(fd, int) else fd.fileno()` because `jitk_ladybug.py` passes a `TextIOWrapper` (result of `os.fdopen`) rather than a raw integer fd.

```python
"""Windows compatibility shim for fcntl.flock.

Implements the subset of fcntl used by jitk-ladybug: flock with LOCK_EX and LOCK_NB.
Uses win32file (pywin32) for proper Windows file locking semantics.
"""
import msvcrt
import os

LOCK_SH = 1   # Shared lock
LOCK_EX = 2   # Exclusive lock
LOCK_NB = 4   # Non-blocking flag (or with LOCK_SH/LOCK_EX)
LOCK_UN = 8   # Unlock

try:
    import pywintypes
    import win32file
    import win32con

    def flock(fd, operation):
        blocking = not (operation & LOCK_NB)
        unlock = operation & LOCK_UN

        actual_fd = fd if isinstance(fd, int) else fd.fileno()
        try:
            handle = msvcrt.get_osfhandle(actual_fd)
        except (OSError, ValueError):
            return

        overlapped = pywintypes.OVERLAPPED()

        if unlock:
            try:
                win32file.UnlockFileEx(handle, 0, -0x10000, overlapped)
            except pywintypes.error:
                pass
            return

        flags = 0
        if operation & LOCK_EX:
            flags |= win32con.LOCKFILE_EXCLUSIVE_LOCK
        if not blocking:
            flags |= win32con.LOCKFILE_FAIL_IMMEDIATELY

        try:
            win32file.LockFileEx(handle, flags, 0, -0x10000, overlapped)
        except pywintypes.error as e:
            raise BlockingIOError(
                f"[Errno 11] Resource temporarily unavailable: could not acquire file lock (Windows error {e.args[0]})"
            ) from e

except ImportError:
    def flock(fd, operation):
        actual_fd = fd if isinstance(fd, int) else fd.fileno()
        if operation & LOCK_UN:
            try:
                msvcrt.locking(actual_fd, msvcrt.LK_UNLCK, 1)
            except OSError:
                pass
            return

        blocking = not (operation & LOCK_NB)
        lock_mode = msvcrt.LK_LOCK if blocking else msvcrt.LK_NBLCK

        try:
            pos = os.lseek(actual_fd, 0, os.SEEK_CUR)
            os.lseek(actual_fd, 0, os.SEEK_SET)
            msvcrt.locking(actual_fd, lock_mode, 1)
            os.lseek(actual_fd, pos, os.SEEK_SET)
        except OSError as e:
            raise BlockingIOError(
                f"[Errno 11] Resource temporarily unavailable: {e}"
            ) from e
```

**Verified:** `jitk-ladybug create-database jitk-knowledge` completes without error. ✅

---

### PATCH: `site-packages\jitk_ladybug_runtime\jitk_ladybug.py`

Three independent changes to this file:

#### Change 1 — `os.O_NOFOLLOW` Windows compatibility (line 4)

`os.O_NOFOLLOW` does not exist on Windows. Added after the import block:

```diff
 import fcntl
 import argparse, ast, base64, csv, hashlib, io, json, math, os, re, sys, time
+_O_NOFOLLOW = getattr(os, 'O_NOFOLLOW', 0)  # Windows compatibility
 from pathlib import Path
```

All three occurrences of `os.O_NOFOLLOW` in `Kit.__init__` replaced with `_O_NOFOLLOW` (lines 129, 140, 145 in the patched file).

#### Change 2 — Windows database file lock guard (lines 139 and 148)

Ladybug's Rust core holds an exclusive `LockFileEx` handle on the database file. On Windows, `LockFileEx` locks are per-handle (not per-process as on Linux). A second `LockFileEx` on the same byte range from a different handle within the same process fails with error 33 (`ERROR_LOCK_VIOLATION`). The existing Darwin exemption applies identically to Windows.

```diff
-            if self.dbpath.is_file() and sys.platform != 'darwin':
+            if self.dbpath.is_file() and sys.platform not in ('darwin', 'win32'):
                 self.file_lock=os.open(self.dbpath,os.O_RDONLY|_O_NOFOLLOW)
                 try: fcntl.flock(self.file_lock,fcntl.LOCK_EX | (0 if wait_lock else fcntl.LOCK_NB))
                 except BlockingIOError: raise ValueError('database_busy: native file already owned')
```

```diff
-                if sys.platform != 'darwin':
+                if sys.platform not in ('darwin', 'win32'):
                     fcntl.flock(self.file_lock,fcntl.LOCK_EX|fcntl.LOCK_NB)
```

**Note:** The `.lock` file (not the database file) still provides multi-process mutual exclusion on Windows — that path is unaffected by these guards.

**Verified:** Database opens without `ERROR_LOCK_VIOLATION`. ✅

**Unsuccessful approach:** Initially tried catching `BlockingIOError` at the call site. Rejected because the error is raised after Ladybug has already opened and locked the file — no clean recovery path exists at that point.

---

### PATCH: `native-adapter-build\src\source_access.rs`

The `executable()` function used `std::os::unix::fs::PermissionsExt` unconditionally, which does not compile on Windows.

```diff
     let paths=std::env::var_os("PATH")...;
-    use std::os::unix::fs::PermissionsExt;
-    paths.filter(|p|p.is_absolute()).map(|p|p.join(program))
-        .find(|p|p.metadata().map(|m|m.is_file() && m.permissions().mode() & 0o111 != 0).unwrap_or(false))
-        .unwrap_or_else(||PathBuf::from(program))
+    #[cfg(unix)]
+    {
+        use std::os::unix::fs::PermissionsExt;
+        return paths.filter(|p|p.is_absolute()).map(|p|p.join(program))
+            .find(|p|p.metadata().map(|m|m.is_file() && m.permissions().mode() & 0o111 != 0).unwrap_or(false))
+            .unwrap_or_else(||PathBuf::from(program));
+    }
+    #[cfg(not(unix))]
+    paths.filter(|p|p.is_absolute()).map(|p|p.join(program))
+        .find(|p|p.metadata().map(|m|m.is_file()).unwrap_or(false))
+        .unwrap_or_else(||PathBuf::from(program))
```

**Verified:** Compiles without error on `x86_64-pc-windows-gnu`. ✅

---

### PATCH: `native-adapter-build\Cargo.toml`

The `image` crate's `ColorType` / `ExtendedColorType` types require the `serde` feature for `#[derive(Serialize)]` in `shared_payload.rs`.

```diff
-image = { version = "=0.25.10" }
+image = { version = "=0.25.10", features = ["serde"] }
```

Also note: `jitk-extractor` path dependency uses an absolute path:

```toml
jitk-extractor = { path = "%USERPROFILE%/jitk/jit-ladybug/knowledge-positions/languages/rust/extractor" }
```

**Verified:** Compiles without `serde::Serialize` trait bound error. ✅

---

### NEW FILE: `native-adapter-build\.cargo\config.toml`

Directs `cargo` to use WinLibs GCC instead of `link.exe` for the `x86_64-pc-windows-gnu` target.

```toml
[target.x86_64-pc-windows-gnu]
linker = "%LOCALAPPDATA%\Microsoft\WinGet\Packages\BrechtSanders.WinLibs.POSIX.UCRT.LLVM_Microsoft.Winget.Source_8wekyb3d8bbwe\mingw64\bin\x86_64-w64-mingw32-gcc.exe"
ar     = "%LOCALAPPDATA%\Microsoft\WinGet\Packages\BrechtSanders.WinLibs.POSIX.UCRT.LLVM_Microsoft.Winget.Source_8wekyb3d8bbwe\mingw64\bin\x86_64-w64-mingw32-gcc-ar.exe"
```

**Verified:** `cargo build` completes without `linker 'link.exe' not found`. ✅

---

### Build Command (verified)

```powershell
$winlibsBin = "$env:LOCALAPPDATA\Microsoft\WinGet\Packages\BrechtSanders.WinLibs.POSIX.UCRT.LLVM_Microsoft.Winget.Source_8wekyb3d8bbwe\mingw64\bin"
$env:PATH = "$env:USERPROFILE\.cargo\bin;$winlibsBin;$env:PATH"
$env:PDFIUM_DYNAMIC_LIB_PATH = "$env:USERPROFILE\jitk\pdfium\8125\lib\pdfium.dll"
cargo +stable-x86_64-pc-windows-gnu build --release `
  --manifest-path "$env:USERPROFILE\jitk\native-adapter-build\Cargo.toml"
```

Toolchain: `rustc 1.100.1 (stable-x86_64-pc-windows-gnu)`  
Output: `target\release\jitk-ladybug-native-adapter.exe` — 111 MB  
Build time: ~20 minutes (cold, all crates from source)

**Unsuccessful approach:** Building with the default MSVC host toolchain after `rustup target add x86_64-pc-windows-gnu` — build scripts (`proc-macro2`, `getrandom`) still invoke `link.exe` even when the cross-target is GNU. Fix: install and use the full `stable-x86_64-pc-windows-gnu` *host* toolchain (`rustup toolchain install stable-x86_64-pc-windows-gnu`), not just the target.

**Unsuccessful approach:** `dlltool.exe` not on PATH — cargo emits `error calling dlltool 'dlltool.exe': program not found` during link. Fix: prepend WinLibs bin directory to `$env:PATH` before `cargo build`.

---

### DLL Placement (Ladybug native library)

No code changes — file placement only.

| Source | Destination | Why |
|---|---|---|
| `liblbug-windows-x86_64.zip` → `lbug_shared.dll` | `site-packages\lib\lbug_shared.dll` | `_lbug_capi.py` searches `lib/` under site-packages parents |
| `Python313\DLLs\libssl-3.dll` (copy) | `Python313\DLLs\libssl-3-x64.dll` | `lbug_shared.dll` import table names `-x64` suffix |
| `Python313\DLLs\libcrypto-3.dll` (copy) | `Python313\DLLs\libcrypto-3-x64.dll` | Same |

**Diagnosis method:** PE32+ import directory parsed manually. Import directory RVA is at `optional_header_offset + 120` bytes into the file. Error 126 on `LoadLibrary` with a full path indicates a missing transitive dependency — the named DLL loaded but one of its imports was absent.

**Verified:** `python -c "import ladybug; print(ladybug.Database.get_version())"` → `0.23.1` ✅

---

### MCP Server Configuration (~/.claude/settings.json)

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

`PYTHONUNBUFFERED=1` is required. Without it, Python fully buffers stdout when writing to a pipe. The MCP `initialize` response sits in the buffer and never reaches Claude Code, which times out and reports "failed to connect".

**Verified:** MCP initialize handshake returns `just-in-time-knowledge-ladybug v0.6.34rc5` with full capabilities. ✅  
**Pending:** Server not yet auto-connecting in Claude Code VS Code extension — under investigation.