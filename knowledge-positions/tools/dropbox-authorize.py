#!/usr/bin/env python3
"""Independent local Dropbox authorization. Python standard library only.

No JITK imports, database access, service control, MCP, gateway or installer.
The output is the existing owner-only provider credential file consumed by
the installed read adapter. No tokens are printed or passed as arguments.
"""
import argparse
import json
import os
import stat
import subprocess
import tempfile
from pathlib import Path
from urllib.parse import urlencode
from urllib.request import Request, build_opener, HTTPRedirectHandler
from urllib.error import HTTPError

class NoRedirect(HTTPRedirectHandler):
    def redirect_request(self, *args, **kwargs):
        return None

def valid_secret(value):
    return isinstance(value, str) and bool(value) and all(33 <= ord(c) <= 126 for c in value)

def token_request(fields):
    request = Request("https://api.dropboxapi.com/oauth2/token",
                      data=urlencode(fields).encode(),
                      headers={"Content-Type": "application/x-www-form-urlencoded"},
                      method="POST")
    with build_opener(NoRedirect()).open(request, timeout=30) as response:
        result = json.loads(response.read(16385))
    if not valid_secret(result.get("access_token")):
        raise ValueError("Dropbox did not return a valid access token")
    return result

def refresh(config):
    return token_request({"grant_type": "refresh_token",
                          "refresh_token": config["refresh_token"],
                          "client_id": config["app_key"],
                          "client_secret": config["app_secret"],
                          "scope": "files.content.read"})

def validate(config):
    if (not isinstance(config, dict) or
        set(config) != {"access_scope", "app_key", "app_secret", "refresh_token"} or
        config["access_scope"] != "account" or
        not all(valid_secret(config[k]) for k in ("app_key", "app_secret", "refresh_token"))):
        raise ValueError("Invalid offline Dropbox authorization")
    return config

def read_config(target):
    with os.fdopen(os.open(target, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK)) as f:
        info = os.fstat(f.fileno())
        if (not stat.S_ISREG(info.st_mode) or info.st_uid != os.getuid() or
            info.st_mode & 0o077 or info.st_size > 16384):
            raise ValueError("Credential must be an owner-only regular file")
        return validate(json.load(f))

def publish(target, config, replace=False):
    validate(config)
    if len(json.dumps(config).encode()) >= 16384:
        raise ValueError("Credential too large")
    if os.path.lexists(target):
        if not replace:
            raise ValueError("Authorization exists; use --replace explicitly")
        read_config(target)
    fd, name = tempfile.mkstemp(prefix=".dropbox-read-", dir=target.parent)
    staged = Path(name)
    try:
        with os.fdopen(fd, "w") as f:
            os.fchmod(f.fileno(), 0o600)
            json.dump(config, f)
            f.write("\n")
            f.flush()
            os.fsync(f.fileno())
        if replace:
            os.replace(staged, target)
        else:
            os.link(staged, target)
    finally:
        staged.unlink(missing_ok=True)

def clipboard(prompt):
    with open("/dev/tty") as tty:
        print(prompt + " Copy it, then press Return here (do not paste).", flush=True)
        if not tty.readline():
            raise ValueError("No interactive input")
    try:
        value = subprocess.check_output(["pbpaste"], text=True).strip()
    finally:
        subprocess.run(["pbcopy"], input=b"", check=True)
    if not valid_secret(value):
        raise ValueError("Invalid or empty clipboard credential")
    return value

def authorize(target, replace=False):
    if os.path.lexists(target) and not replace:
        # A repeat login is unnecessary when the existing offline grant works.
        return refresh(read_config(target))
    key = clipboard("Dropbox App key.")
    secret = clipboard("Dropbox App secret.")
    url = "https://www.dropbox.com/oauth2/authorize?" + urlencode({
        "client_id": key, "response_type": "code",
        "token_access_type": "offline", "scope": "files.content.read"})
    subprocess.run(["open", url], check=True)
    code = clipboard("Authorize in Dropbox and copy the authorization code.")
    result = token_request({"code": code, "grant_type": "authorization_code",
                            "client_id": key, "client_secret": secret})
    config = validate({"access_scope": "account", "app_key": key,
                       "app_secret": secret, "refresh_token": result["refresh_token"]})
    verified = refresh(config)
    publish(target, config, replace)
    return verified

def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--credential-file", type=Path, default=Path(
        os.environ.get("JITK_HOME", str(Path.home() / "jitk/jit-ladybug"))) / "dropbox-read.json")
    mode = p.add_mutually_exclusive_group()
    mode.add_argument("--check", action="store_true")
    mode.add_argument("--replace", action="store_true")
    a = p.parse_args()
    try:
        target = a.credential_file.expanduser()
        parent = target.parent.resolve(strict=True)
        if not parent.is_dir() or parent.stat().st_uid != os.getuid():
            raise ValueError("Expected an existing owner directory")
        target = parent / target.name
        result = refresh(read_config(target)) if a.check else authorize(target, a.replace)
        print(json.dumps({"provider": "dropbox", "scope": "files.content.read",
                          "refresh_verified": True,
                          "access_token_lifetime_seconds": result.get("expires_in")}))
        return 0
    except HTTPError as exc:
        print("Dropbox authorization failed: HTTP " + str(exc.code))
    except KeyboardInterrupt:
        print("Authorization cancelled")
    except (OSError, ValueError, KeyError, TypeError, subprocess.SubprocessError) as exc:
        print("Dropbox authorization failed: " + type(exc).__name__ +
              ". Existing authorization was not replaced before successful refresh.")
    return 1

if __name__ == "__main__":
    raise SystemExit(main())
