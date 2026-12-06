#!/usr/bin/env python3
"""Small Codemagic API helper (standard library only).

Needs a Codemagic API token in the CODEMAGIC_TOKEN environment variable
(Codemagic -> Account settings -> API). Never commit the token.

  scripts/codemagic.py apps                         list apps (id, name, repo)
  scripts/codemagic.py add-app <public repo url>    add a PUBLIC GitHub repo as an app
  scripts/codemagic.py build <app id> <workflow> [branch]   start a build, print its id
  scripts/codemagic.py watch <build id> [max seconds]       follow a build until it ends
  scripts/codemagic.py run <app id> <workflow> [branch]     build + watch

Exit code of `watch`/`run` is 0 only if the build finished successfully.
"""
import json
import os
import sys
import time
import urllib.error
import urllib.request

API = "https://api.codemagic.io"
DONE = {"finished", "failed", "canceled", "timeout", "skipped", "warning"}


def call(method, path, body=None, retries=0):
    token = os.environ.get("CODEMAGIC_TOKEN")
    if not token:
        sys.exit("CODEMAGIC_TOKEN is not set (ask the user for a Codemagic API token)")
    data = json.dumps(body).encode() if body is not None else None
    req = urllib.request.Request(
        API + path,
        data=data,
        method=method,
        headers={"x-auth-token": token, "Content-Type": "application/json"},
    )
    try:
        with urllib.request.urlopen(req, timeout=30) as resp:
            return json.load(resp)
    except urllib.error.HTTPError as e:
        if e.code == 404 and retries > 0:
            # A build that was just started can 404 for a few seconds.
            time.sleep(5)
            return call(method, path, body, retries - 1)
        sys.exit(f"{method} {path} -> HTTP {e.code}: {e.read().decode(errors='replace')}")


def apps():
    for a in call("GET", "/apps").get("applications", []):
        repo = (a.get("repository") or {}).get("htmlUrl")
        print(a["_id"], a.get("appName"), repo)


def add_app(url):
    print(json.dumps(call("POST", "/apps", {"repositoryUrl": url})))


def build(app_id, workflow, branch="main"):
    res = call("POST", "/builds", {"appId": app_id, "workflowId": workflow, "branch": branch})
    print(res["buildId"])
    return res["buildId"]


def watch(build_id, max_seconds=3000):
    deadline = time.time() + float(max_seconds)
    last = None
    while True:
        b = call("GET", f"/builds/{build_id}", retries=6)["build"]
        steps = [(a.get("name"), a.get("status")) for a in b.get("buildActions", [])]
        line = f"{b['status']} | " + ", ".join(f"{n}: {s}" for n, s in steps if s)
        if line != last:
            print(time.strftime("%H:%M:%S"), line, flush=True)
            last = line
        if b["status"] in DONE:
            failed = [n for n, s in steps if s == "failed"]
            if failed:
                print("Failed step(s):", ", ".join(failed))
                print(f"Logs: https://codemagic.io/app/{b.get('appId')}/build/{build_id}")
            return b["status"] == "finished"
        if time.time() > deadline:
            print("Still running; watch again later.")
            return False
        time.sleep(20)


def main(argv):
    if not argv or argv[0] in ("-h", "--help"):
        print(__doc__)
        return 0
    cmd, args = argv[0], argv[1:]
    if cmd == "apps":
        apps()
    elif cmd == "add-app" and len(args) == 1:
        add_app(args[0])
    elif cmd == "build" and len(args) in (2, 3):
        build(*args)
    elif cmd == "watch" and len(args) in (1, 2):
        return 0 if watch(*args) else 1
    elif cmd == "run" and len(args) in (2, 3):
        return 0 if watch(build(*args)) else 1
    else:
        print(__doc__)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
