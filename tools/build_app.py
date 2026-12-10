#!/usr/bin/env python3
"""Build one app of the Fortibyte suite for the current platform and lay it out the way the suite expects.

Usage: python3 tools/build_app.py <app-id> --out <dir>

Writes, inside <dir>:
- the launcher: fortibyte-studio (Linux), fortibyte-studio.exe (Windows) or "Fortibyte Studio.app"
  (macOS, ad-hoc signed), plus fortibyte-studio-licenses/ with its licence files;
- any other app: <app-id>/<app-id> (<app-id>.exe on Windows) with .fortibyte-app, fortibyte-app.json and
  its licence files;
  Pdfbyte also gets models/, the text recognition models fetched by `cargo xtask models`.

Fortibyte Studio finds an app in a folder named after its id, next to the launcher or up to five
folders above it, when the folder holds .fortibyte-app with the app's name.
"""
import argparse
import datetime
import json
import os
import pathlib
import shutil
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
APPS = {
    # id: folder in this repository, cargo package and binary, Fortibyte name, version
    "craft-launcher": ("craft-launcher", "artcraft-launcher", "Fortibyte Studio", "0.23.1"),
    "photocraft": ("fotobyte-workspace/fotobyte", "photocraft", "Fotobyte", "0.23.3"),
    "pdfcraft": ("pdfcraft", "pdfcraft", "Pdfbyte", "0.22.3"),
    "wordcraft": ("wordcraft", "wordcraft", "Testobyte", "0.7.2"),
    "gridcraft": ("gridcraft", "gridcraft", "Cellabyte", "0.7.2"),
    "deckcraft": ("deckcraft", "deckcraft", "Slidebyte", "0.7.2"),
    "soundcraft": ("soundcraft", "soundcraft", "Suonobyte", "0.7.2"),
    "cadcraft": ("cadcraft", "cadcraft", "Disegnobyte", "0.7.2"),
    "anicraft": ("anicraft", "anicraft", "Animabyte", "0.3.1"),
    "texturecraft": ("texturecraft", "texturecraft", "Texturebyte", "0.6.2"),
    "materialcraft": ("materialcraft", "materialcraft", "Materiabyte", "0.4.2"),
    "craft-anything": ("craft-anything", "craft-anything", "Radiobyte", "0.6.2"),
    "designcraft": ("designcraft", "designcraft", "Paginabyte", "0.22.1"),
    "lightcraft": ("lightcraft", "lightcraft", "Lucebyte", "0.22.1"),
    "figcraft": ("figcraft", "figcraft", "Prototipobyte", "0.20.1"),
    "effectcraft": ("effectcraft", "effectcraft", "Effettobyte", "0.26.1"),
    "filmcraft": ("filmcraft", "filmcraft", "Videobyte", "0.21.1"),
    "vectorcraft": ("vectorcraft", "vectorcraft", "Vettorbyte", "0.25.3"),
    "stencilcraft": ("stencilcraft", "stencilcraft", "Taglibyte", "0.1.1"),
}
LEGAL = ["LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "ATTRIBUTION.md", "assets/brand/LICENSE-brand.txt"]
# Apps whose asset attributions are in another file, as in the original app.
ATTRIBUTION = {"designcraft": "ASSETS.md", "lightcraft": "assets/ATTRIBUTION.md", "stencilcraft": "ASSETS.md"}
MACOS = sys.platform == "darwin"
WINDOWS = sys.platform == "win32"
EXE = ".exe" if WINDOWS else ""


def run(cmd, cwd):
    print("+", " ".join(str(c) for c in cmd), flush=True)
    subprocess.run(cmd, cwd=cwd, check=True)


def copy_legal(src, dst, app=None):
    dst.mkdir(parents=True, exist_ok=True)
    for f in LEGAL:
        if f == "ATTRIBUTION.md":
            f = ATTRIBUTION.get(app, f)
        shutil.copy2(src / f, dst / pathlib.Path(f).name)


def macos_app(binary, src, out, version):
    """Fortibyte Studio.app from the fork's Info.plist template and icon, signed ad hoc."""
    app = out / "Fortibyte Studio.app"
    shutil.rmtree(app, ignore_errors=True)
    (app / "Contents" / "MacOS").mkdir(parents=True)
    (app / "Contents" / "Resources").mkdir(parents=True)
    shutil.copy2(binary, app / "Contents" / "MacOS" / "Fortibyte Studio")
    plist = (src / "packaging/macos/Info.plist.in").read_text(encoding="utf-8")
    sha = subprocess.run(["git", "rev-parse", "--short", "HEAD"], cwd=ROOT, capture_output=True, text=True).stdout.strip()
    plist = plist.replace("@SHORT_VERSION@", version).replace("@VERSION@", version).replace("@BUILD_SHA@", sha or "unknown")
    (app / "Contents" / "Info.plist").write_text(plist, encoding="utf-8")
    shutil.copy2(src / "assets/app-icon/artcraft-launcher.icns", app / "Contents" / "Resources" / "Fortibyte Studio.icns")
    run(["codesign", "--force", "--deep", "--sign", "-", str(app)], cwd=out)
    return app


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("app", choices=sorted(APPS))
    ap.add_argument("--out", required=True)
    a = ap.parse_args()
    folder, package, name, version = APPS[a.app]
    src = ROOT / folder
    out = pathlib.Path(a.out).resolve()
    out.mkdir(parents=True, exist_ok=True)
    env_target = os.environ.get("CARGO_TARGET_DIR")
    target = pathlib.Path(env_target) if env_target else src / "target"
    if MACOS:
        os.environ.setdefault("MACOSX_DEPLOYMENT_TARGET", "11.0")
    run(["cargo", "build", "--release", "-p", package], cwd=src)
    binary = target / "release" / (package + EXE)
    if not binary.is_file():
        sys.exit(f"{binary} not found after the build")
    if a.app == "craft-launcher":
        if MACOS:
            macos_app(binary, src, out, version)
        else:
            shutil.copy2(binary, out / ("fortibyte-studio" + EXE))
            os.chmod(out / ("fortibyte-studio" + EXE), 0o755)
        copy_legal(src, out / "fortibyte-studio-licenses")
        return
    dest = out / a.app
    shutil.rmtree(dest, ignore_errors=True)
    dest.mkdir(parents=True)
    shutil.copy2(binary, dest / (a.app + EXE))
    os.chmod(dest / (a.app + EXE), 0o755)
    (dest / ".fortibyte-app").write_text(name, encoding="utf-8")
    info = {
        "id": a.app,
        "nome": name,
        "versione": version,
        "data_compilazione": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
        "dimensione_exe": (dest / (a.app + EXE)).stat().st_size,
    }
    (dest / "fortibyte-app.json").write_text(json.dumps(info, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    copy_legal(src, dest, a.app)
    if a.app == "pdfcraft":
        # Pdfbyte looks for the OCR models in models/ beside its executable; xtask checks their SHA-256.
        run(["cargo", "xtask", "models", str(dest / "models")], cwd=src)
        if not any((dest / "models").glob("*.onnx")):
            sys.exit("no OCR models after cargo xtask models")


if __name__ == "__main__":
    main()
