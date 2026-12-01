"""Kernel-released installer mutex, independent of the disposable install tree."""
import fcntl
import hashlib
import os
import stat
import sys
import tempfile
from pathlib import Path

def main():
    state = Path(sys.argv[1]).expanduser().resolve()
    key = hashlib.sha256(os.fsencode(state)).hexdigest()
    path = Path(tempfile.gettempdir()) / f'jitk-install-{os.getuid()}-{key}.lock'
    fd = os.open(path, os.O_CREAT | os.O_RDWR | os.O_NOFOLLOW, 0o600)
    info = os.fstat(fd)
    if not stat.S_ISREG(info.st_mode) or info.st_uid != os.getuid() or info.st_mode & 0o077:
        raise SystemExit('Unsafe installer lock; inspect permissions')
    try: fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
    except BlockingIOError: raise SystemExit('Another Ladybug installation is already running')
    os.set_inheritable(fd, True)
    os.execvp(sys.argv[2],sys.argv[2:])

if __name__ == '__main__':
    main()
