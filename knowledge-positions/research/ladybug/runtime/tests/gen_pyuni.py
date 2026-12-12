"""Regenerate src/pyuni.rs from the pinned Python runtime's own Unicode behaviour.

Build-time provenance only; the runtime never calls Python. Stored lexical and ngram
vectors were derived with Python's str.casefold() and re `\\w` (isalnum() or '_'), so the
Rust tokenizer must reproduce exactly those character classes from the same Unicode data.
Run with the interpreter that produced the stored vectors (Python 3.12.16, Unicode 15.0.0):
    python tests/gen_pyuni.py > src/pyuni.rs
On the reference machine that interpreter is the JITK runtime venv's uv-managed CPython 3.12.16
(~/jitk/jit-ladybug/tools/jitk-ladybug/bin/python). Another Unicode version (e.g. Python 3.13 ->
Unicode 15.1) produces different tables, so the output must be compared before replacing.
"""
import sys, unicodedata

def ranges(pred):
    out, start = [], None
    for cp in range(sys.maxunicode + 1):
        ok = pred(chr(cp))
        if ok and start is None: start = cp
        if not ok and start is not None: out.append((start, cp - 1)); start = None
    if start is not None: out.append((start, sys.maxunicode))
    return out

word = ranges(lambda c: c.isalnum() or c == '_')
fold = [(cp, chr(cp).casefold()) for cp in range(sys.maxunicode + 1) if chr(cp).casefold() != chr(cp)]
esc = lambda s: ''.join('\\u{%x}' % ord(ch) for ch in s)
v = sys.version.split()[0]
print(f"// Generated from Python {v}, Unicode {unicodedata.unidata_version}. Python re \\w = isalnum() or '_'.")
print("pub static WORD: &[(u32,u32)] = &[" + ",".join(f"({a},{b})" for a, b in word) + "];")
print("pub static FOLD: &[(u32,&str)] = &[" + ",".join(f'({cp},"{esc(s)}")' for cp, s in fold) + "];")
