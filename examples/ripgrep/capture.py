"""Capture portable projections of Cargo's resolved edges for two ripgrep releases."""
import json
from pathlib import Path
import subprocess
import sys

TARGET = "x86_64-unknown-linux-gnu"
REVISIONS = {
    "before": "4649aa9700619f94cf9c66876e9549d83420e16c",
    "after": "af60c2de9d85e7f3d81c78601669468cf02dabab",
}


def run(*cmd, cwd=None):
    return subprocess.check_output(cmd, cwd=cwd, text=True, encoding="utf-8")


def capture(checkout):
    data = json.loads(run("cargo", "metadata", "--locked", "--format-version", "1",
                          "--filter-platform", TARGET, cwd=checkout))
    # IDs remain distinct even if two sources publish the same name and version.
    packages = sorted(data["packages"], key=lambda p: (p["name"], p["version"], p["id"]))
    ids = {p["id"]: str(i) for i, p in enumerate(packages)}
    return {
        "packages": [{"id": ids[p["id"]], "name": p["name"], "version": p["version"]} for p in packages],
        "workspace_members": sorted(ids[i] for i in data["workspace_members"]),
        "resolve": {"nodes": sorted(({"id": ids[n["id"]], "dependencies": sorted(ids[i] for i in n["dependencies"])}
                                     for n in data["resolve"]["nodes"]), key=lambda n: n["id"])},
    }


if __name__ == "__main__":
    before, after, destination = map(Path, sys.argv[1:])
    destination.mkdir(parents=True, exist_ok=True)
    for side, checkout in (("before", before), ("after", after)):
        assert run("git", "rev-parse", "HEAD", cwd=checkout).strip() == REVISIONS[side]
        (destination / (side + ".json")).write_text(json.dumps(capture(checkout), indent=2) + "\n", encoding="utf-8")
    (destination / "cargo-version.txt").write_text(run("cargo", "--version"), encoding="utf-8")
