#!/usr/bin/env python3
"""Write catalog/fortibyte-catalog.json, the list of the latest version of Fortibyte Studio and of each app,
from the releases published on GitHub.

Usage: python3 tools/catalog.py [--out catalog/fortibyte-catalog.json] [--check]

For every app in tools/build_app.py (and the launcher) the newest release that holds its archives wins. An
archive is named <name>-<version>-<platform>.<ext>, where <name> is the app's Fortibyte name in lower case
with spaces as hyphens (pdfbyte, fortibyte-studio), <platform> is windows-x64, linux-x64 or macos-arm64 and
<ext> is zip or tar.gz. Size and URL come from the release; the SHA-256 comes from the release's
SHA256SUMS.txt and must be there.

Format (schema fortibyte-catalog-1): {"schema", "generated_at", "launcher": entry, "apps": [entry, ...]}, where an
entry is {"id", "name", "version", "release_url", "archives": {platform: {"url", "size", "sha256"}}}. The
id is the app's folder in the suite. Fortibyte Studio and the apps read the file from
https://raw.githubusercontent.com/HariSeldon343/fortibyte-suite/main/catalog/fortibyte-catalog.json, check every
archive against its SHA-256 and never install a lower version than the one in place. The file is not signed.

--check rebuilds the catalog and exits with status 1 if it differs from the file, apart from the date.
Set GITHUB_TOKEN to raise GitHub's rate limit; it is sent only to api.github.com.
"""
import argparse
import datetime
import json
import os
import pathlib
import re
import sys
import urllib.request

sys.dont_write_bytecode = True
ROOT = pathlib.Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "tools"))
from build_app import APPS  # noqa: E402

REPO = "HariSeldon343/fortibyte-suite"
PLATFORMS = {"windows-x64": "zip", "linux-x64": "tar.gz", "macos-arm64": "zip"}
SCHEMA = "fortibyte-catalog-1"
SHA = re.compile(r"^[0-9a-f]{64}$")


def get(url, api=False):
    headers = {"User-Agent": "fortibyte-catalog/1"}
    if api:
        headers["Accept"] = "application/vnd.github+json"
        if os.environ.get("GITHUB_TOKEN"):
            headers["Authorization"] = "Bearer " + os.environ["GITHUB_TOKEN"]
    with urllib.request.urlopen(urllib.request.Request(url, headers=headers), timeout=60) as r:
        return r.read()


def releases():
    out, page = [], 1
    while True:
        batch = json.loads(get(f"https://api.github.com/repos/{REPO}/releases?per_page=100&page={page}", api=True))
        out += [r for r in batch if not r["draft"] and not r["prerelease"]]
        if len(batch) < 100:
            return out
        page += 1


def version_key(v):
    return tuple(int(x) for x in v.split("."))


def slug(name):
    return name.lower().replace(" ", "-")


def sums(release):
    asset = next((a for a in release["assets"] if a["name"] == "SHA256SUMS.txt"), None)
    if asset is None:
        return {}
    out = {}
    for line in get(asset["browser_download_url"]).decode("utf-8").splitlines():
        parts = line.split()
        if len(parts) == 2 and SHA.match(parts[0]):
            out[parts[1].lstrip("*")] = parts[0]
    return out


def entry(app_id, name, rels, sums_cache):
    """The newest version of one app across the releases, with its archives."""
    pattern = re.compile(rf"^{re.escape(slug(name))}-(\d+\.\d+\.\d+)-({'|'.join(PLATFORMS)})\.(zip|tar\.gz)$")
    best = None
    for r in rels:
        found = {}
        for a in r["assets"]:
            m = pattern.match(a["name"])
            if m and PLATFORMS[m.group(2)] == m.group(3):
                found.setdefault(m.group(1), {})[m.group(2)] = a
        for version, archives in found.items():
            if best is None or version_key(version) > version_key(best[0]):
                best = (version, archives, r)
    if best is None:
        return None
    version, archives, r = best
    if r["id"] not in sums_cache:
        sums_cache[r["id"]] = sums(r)
    out = {}
    for platform, a in sorted(archives.items()):
        sha = sums_cache[r["id"]].get(a["name"])
        if sha is None:
            sys.exit(f"{r['tag_name']}: {a['name']} is not in SHA256SUMS.txt")
        out[platform] = {"url": a["browser_download_url"], "size": a["size"], "sha256": sha}
    return {"id": app_id, "name": name, "version": version, "release_url": r["html_url"], "archives": out}


def build():
    rels = releases()
    cache = {}
    launcher = entry("craft-launcher", APPS["craft-launcher"][2], rels, cache)
    if launcher is None:
        sys.exit("no release holds Fortibyte Studio")
    apps = []
    for app_id, (_, _, name, _) in APPS.items():
        if app_id == "craft-launcher":
            continue
        e = entry(app_id, name, rels, cache)
        if e is not None:
            apps.append(e)
    return {
        "schema": SCHEMA,
        "generated_at": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
        "launcher": launcher,
        "apps": sorted(apps, key=lambda e: e["id"]),
    }


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--out", default=str(ROOT / "catalog" / "fortibyte-catalog.json"))
    ap.add_argument("--check", action="store_true")
    a = ap.parse_args()
    catalog = build()
    text = json.dumps(catalog, ensure_ascii=False, indent=2) + "\n"
    if len(text.encode("utf-8")) > 1024 * 1024:
        sys.exit("the catalog is larger than 1 MiB")
    out = pathlib.Path(a.out)
    if a.check:
        old = json.loads(out.read_text(encoding="utf-8")) if out.exists() else {}
        old.pop("generated_at", None)
        new = dict(catalog)
        new.pop("generated_at")
        if old != new:
            sys.exit(f"{out} is out of date")
        print(f"{out} is up to date")
        return
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(text, encoding="utf-8", newline="\n")
    print(f"{out}: launcher {catalog['launcher']['version']}, " + ", ".join(f"{e['name']} {e['version']}" for e in catalog["apps"]))


if __name__ == "__main__":
    main()
