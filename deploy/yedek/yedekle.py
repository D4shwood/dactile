#!/usr/bin/env python3
"""Dactile's plays off this machine, closed with age before they leave it.

Run every hour by dactile-yedek.service as the `dactile-yedek` user, who can
read the sites' folders but write only here, and whose keys the user Dactile
runs as can't read. setup.sh puts it on the machine.

    /etc/dactile-yedek/anahtarlar   the public keys (age1...), any one of
                                    whose secret halves opens it all
    /etc/dactile-yedek/siteler      a site a line: its name, its data folder
    ~/depo                          the closed files; its `origin` is a
                                    private repository, pushed to every hour
    rclone's remote `drive`         all of it in one file a day, the last
                                    five kept
    ~/durum/<site>/backup           how it went, for the start screen

Each goes only once it is set up. Only what changed is closed again, and the
names in ~/depo say nothing: a play's title is in its file's name. What each
one is is in `<site>/icindekiler.age`. geri-yukle.py opens it all.

What was deleted from a site is gone from ~/depo's history, here and in the
private repository, within ninety days (`forget`).
"""

import datetime
import fnmatch
import hashlib
import hmac
import json
import os
import re
import secrets
import shutil
import subprocess
import sys
import tarfile
import tempfile
import time
from pathlib import Path

HOME = Path(os.environ.get("HOME", "/var/lib/dactile-yedek"))
CONF = Path(os.environ.get("DACTILE_YEDEK_CONF", "/etc/dactile-yedek"))
HERE = Path(__file__).resolve().parent
KEEP = 5
# GitHub takes no file past 100 MB.
BIGGEST = 95 << 20

# Made again from the plays at will, or a secret of the site's own (who is
# signed in, open links), which a restored site makes anew.
SKIP_DIRS = {".git", "cache", "home", "uploads", "gate/secret", "share/Trash", "share/dactile/history", "share/dactile/dict"}
SKIP_FILES = ("*.aux", "*.log", "*.out", "*.toc", "*.pdf", "*.synctex.gz", "*.xdv", "*.lock", "*-lock", "*.dactile-tmp")


def skipped_dir(rel):
    """A person's folder has the same insides as a site's."""
    parts = rel.split("/")
    if ".git" in parts:
        return True
    inside = "/".join(parts[2:]) if parts[0] == "people" and len(parts) > 2 else rel
    return inside in SKIP_DIRS


def files(data):
    def stop(e):
        raise e

    for here, dirs, names in os.walk(data, onerror=stop):
        rel = os.path.relpath(here, data)
        rel = "" if rel == "." else rel + "/"
        dirs[:] = sorted(d for d in dirs if not skipped_dir(rel + d))
        for n in sorted(names):
            p = Path(here, n)
            if p.is_symlink() or not p.is_file() or any(fnmatch.fnmatch(n, s) for s in SKIP_FILES):
                continue
            yield rel + n, p


def close(data, to, keys):
    """`data` closed into the file `to`, whole or not at all."""
    to.parent.mkdir(parents=True, exist_ok=True)
    new = to.with_name(to.name + ".yeni")
    subprocess.run(["age", "-R", str(keys), "-o", str(new)], input=data, check=True)
    new.replace(to)


def site(name, data, repo, state, salt, keys):
    """Brings `repo/<name>` up to `data`; the troubles met on the way."""
    was = state.get(name, {})
    now, index, troubles = {}, {}, []
    for rel, path in files(data):
        try:
            body = path.read_bytes()
        except FileNotFoundError:
            continue  # gone, or renamed over, since it was listed
        if len(body) > BIGGEST:
            troubles.append(f"{len(body) >> 20} MB'lik bir dosya sığmadı")
            continue
        sha = hashlib.sha256(body).hexdigest()
        mark = hmac.new(salt, f"{name}/{rel}".encode("utf-8", "surrogateescape"), hashlib.sha256).hexdigest()[:40]
        to = repo / name / mark[:2] / f"{mark}.age"
        if was.get(mark) != sha or not to.exists():
            close(body, to, keys)
        now[mark] = sha
        index[mark] = {"yol": rel, "sha256": sha}
    if not index:
        # A site always has its people: an empty one is a fault, not news.
        raise RuntimeError(f"{data}: boş")
    if now != was or not (repo / name / "icindekiler.age").exists():
        close(json.dumps(index, ensure_ascii=False, indent=0).encode("utf-8", "surrogateescape"), repo / name / "icindekiler.age", keys)
    for old in (repo / name).glob("??/*.age"):
        if old.stem not in now:
            old.unlink()
    state[name] = now
    return troubles


def git(repo, *args, **more):
    return subprocess.run(["git", "-C", str(repo), *args], **more)


def said(repo, *args):
    return git(repo, *args, capture_output=True, text=True, check=True).stdout.strip()


def ref(repo, name):
    """What `name` is at; nothing when there is no such thing."""
    return git(repo, "rev-parse", "-q", "--verify", name, capture_output=True, text=True).stdout.strip()


# Where the history was before `forget`, until the shorter one is pushed.
BEFORE = "refs/eski/main"


def forget(repo):
    """Ends the history at the newest state from before eighty days ago,
    which is what the sites were on that day. The commits after it are made
    again, as they were but for their parents, since GitHub takes no history
    that merely stops; so it is done a week at a time, and no state is kept
    more than 87 days past its end."""
    if ref(repo, BEFORE) or int(said(repo, "rev-list", "--count", "--before=87 days ago", "main")) < 2:
        return
    old = ref(repo, "main")
    cut = said(repo, "rev-list", "-1", "--before=80 days ago", "main")
    parent = None
    for c in [cut, *said(repo, "rev-list", "--reverse", f"{cut}..main").splitlines()]:
        raw = git(repo, "cat-file", "commit", c, capture_output=True, check=True).stdout
        head, words = raw.split(b"\n\n", 1)
        lines = [l for l in head.split(b"\n") if not l.startswith(b"parent ")]
        if parent:
            lines.insert(1, b"parent " + parent)
        made = b"\n".join(lines) + b"\n\n" + words
        parent = git(repo, "hash-object", "-t", "commit", "-w", "--stdin", input=made, capture_output=True, check=True).stdout.strip()
    git(repo, "update-ref", BEFORE, old, check=True)
    git(repo, "update-ref", "refs/heads/main", parent.decode(), old, check=True)


def drop(repo):
    """Lets go of what `forget` left behind."""
    if ref(repo, BEFORE):
        git(repo, "update-ref", "-d", BEFORE, check=True)
        git(repo, "reflog", "expire", "--expire=now", "--all", check=True)
        git(repo, "gc", "-q", "--prune=now", check=True)


def push(repo):
    """Whether it has gone to the private repository; None with none set.
    What is there is replaced only when it is what this machine last put
    there: a machine set up anew takes no history away."""
    if git(repo, "remote", "get-url", "origin", capture_output=True).returncode:
        return None
    last = ref(repo, "refs/remotes/origin/main")
    lease = [f"--force-with-lease=main:{last}"] if last else []
    return git(repo, "push", "-q", *lease, "origin", "main").returncode == 0


def drive(repo):
    """Today's copy on the Drive, made once a day; None with none set. It is
    one file: the Drive takes a second or more for each, however small."""
    try:
        said = subprocess.run(["rclone", "listremotes"], capture_output=True, text=True)
    except FileNotFoundError:
        return None
    if "drive:" not in said.stdout.split():
        return None
    root, today = "drive:Dactile-yedek", datetime.date.today().isoformat()
    marker = HOME / "drive-son"
    if marker.exists() and marker.read_text() == today:
        return True
    with tempfile.TemporaryDirectory(dir=HOME) as tmp:
        pack = Path(tmp, f"{today}.tar")
        with tarfile.open(pack, "w") as t:
            t.add(repo, arcname=f"dactile-yedek-{today}", filter=lambda f: None if "/.git" in f.name else f)
        if subprocess.run(["rclone", "copyto", str(pack), f"{root}/{pack.name}"]).returncode:
            return False
    marker.write_text(today)
    there = subprocess.run(["rclone", "lsf", root], capture_output=True, text=True).stdout.split()
    dated = sorted(n for n in there if re.fullmatch(r"\d{4}-\d\d-\d\d(\.tar|/)", n))
    for old in dated[:-KEEP]:
        # A folder is from when each file went by itself.
        subprocess.run(["rclone", "purge" if old.endswith("/") else "deletefile", f"{root}/{old.rstrip('/')}"])
    return True


def say(name, ok, away, error):
    """For the site's start screen (`backup_notice`, server/src/lib.rs)."""
    to = HOME / "durum" / name / "backup"
    to.parent.mkdir(parents=True, exist_ok=True)
    if not ok and to.exists():
        last = [l for l in to.read_text().splitlines() if l.startswith("ok=")]
    else:
        last = [f"ok={int(time.time())}"] if ok else []
    new = to.with_name("backup.yeni")
    new.write_text("\n".join([*last, f"away={int(away)}", f"error={error}"]) + "\n")
    new.chmod(0o644)
    new.replace(to)


def main():
    keys = CONF / "anahtarlar"
    sites = [l.split(None, 1) for l in (CONF / "siteler").read_text().splitlines() if l.strip()]
    repo = HOME / "depo"
    if not (repo / ".git").exists():
        subprocess.run(["git", "init", "-q", "-b", "main", str(repo)], check=True)
        git(repo, "config", "user.name", "Dactile")
        git(repo, "config", "user.email", "dactile@localhost")

    kept = HOME / "durum.json"
    state = json.loads(kept.read_text()) if kept.exists() else {}
    # Closed again from the start when the keys change.
    ring = hashlib.sha256(keys.read_bytes()).hexdigest()
    if state.get("anahtarlar") != ring:
        state = {"anahtarlar": ring, "tuz": state.get("tuz") or secrets.token_hex(32), "siteler": {}}
    salt = bytes.fromhex(state["tuz"])

    errors = {}
    for name, data in sites:
        try:
            errors[name] = site(name, data.strip(), repo, state["siteler"], salt, keys)
        except (OSError, RuntimeError, subprocess.CalledProcessError) as e:
            errors[name] = [str(e)]
        new = kept.with_suffix(".yeni")
        new.write_text(json.dumps(state))
        new.replace(kept)

    for f in ("OKU.txt", "geri-yukle.py"):
        shutil.copyfile(HERE / f, repo / f)
    git(repo, "add", "-A")
    if git(repo, "diff", "--cached", "--quiet").returncode:
        git(repo, "commit", "-q", "-m", time.strftime("Yedek %Y-%m-%d %H:%M"))
    try:
        forget(repo)
    except subprocess.CalledProcessError as e:
        for name, _ in sites:
            errors[name].append(f"eskiler silinmedi: {e}")
    gone = {}
    for where, send in (("GitHub", push), ("Drive", drive)):
        gone[where] = send(repo)
        if where == "GitHub" and gone[where] is not False:
            drop(repo)
        # Said after each: the second may take long.
        tell(sites, errors, gone)
    return any(any(e) for e in errors.values()) or False in gone.values()


def tell(sites, errors, gone):
    lost = [f"{where}'a gitmedi" for where, went in gone.items() if went is False]
    away = any(gone.values())
    for name, _ in sites:
        error = ", ".join(errors[name] + lost).replace("\n", " ")
        say(name, not error, away, error)
        print(f"{', '.join(gone)} sonrası, {name}: {error or 'tamam'}", flush=True)


if __name__ == "__main__":
    sys.exit(main())
