#!/usr/bin/env bash
# Install the exact PDFium ABI required by the existing Rust extractor.
set -euo pipefail
state="${1:?installation directory required}"
python="${2:?installed Python executable required}"
case "$(uname -s)/$(uname -m)" in
  Darwin/arm64) asset=pdfium-mac-arm64.tgz; digest=4939bd935ac83ddc09a3a4f038bc43a19cea1660316a3667f26cb07a070e139d; lib=libpdfium.dylib ;;
  Darwin/x86_64) asset=pdfium-mac-x64.tgz; digest=8a5193535b80c7215d8932f6647ae5097465b6dba2811602c21e120c2af112b0; lib=libpdfium.dylib ;;
  Linux/aarch64|Linux/arm64) asset=pdfium-linux-arm64.tgz; digest=8b8818f2ec57d1b213d952ca6d7f0ffeca9d0110487d0e20ad83ba918bc92efa; lib=libpdfium.so ;;
  Linux/x86_64) asset=pdfium-linux-x64.tgz; digest=e1c3ce6e270cb5e0c20816b379ad9f2c1309972697c505f508de92bf5e7d6659; lib=libpdfium.so ;;
  *) echo "Unsupported PDFium platform: $(uname -s)/$(uname -m)" >&2; exit 1 ;;
esac
destination="$state/pdfium/8125"
if [ ! -f "$destination/lib/$lib" ]; then
  tmp="$(mktemp -d)"
  trap 'rm -rf "$tmp"' EXIT
  curl -fsSL --retry 2 "https://github.com/bblanchon/pdfium-binaries/releases/download/chromium/8125/$asset" -o "$tmp/$asset"
  "$python" - "$tmp/$asset" "$digest" <<'PY'
import hashlib, pathlib, sys
assert hashlib.sha256(pathlib.Path(sys.argv[1]).read_bytes()).hexdigest() == sys.argv[2], "PDFium archive checksum mismatch"
PY
  mkdir -p "$destination"
  tar -xzf "$tmp/$asset" -C "$destination" LICENSE VERSION "lib/$lib"
fi
"$python" - "$destination/lib/$lib" <<'PY'
import ctypes, sys
lib = ctypes.CDLL(sys.argv[1])
lib.FPDF_InitLibrary()
for name in ("FPDF_LoadMemDocument64", "FPDF_GetPageCount", "FPDF_LoadPage", "FPDFText_LoadPage", "FPDFText_GetText"):
    getattr(lib, name)
lib.FPDF_DestroyLibrary()
PY
printf '%s\n' "$destination/lib/$lib"
