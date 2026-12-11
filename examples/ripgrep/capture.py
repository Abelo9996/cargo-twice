"""Capture portable projections of Cargo's resolved edges for two ripgrep releases."""
import json
from pathlib import Path
import subprocess
import sys

TARGET = "x86_64-unknown-linux-gnu"
REVISIONS = {
    "before": "af6b6c543b224d348a8876f0c06245d9ea7929c5",
    "after": "93429d0f85bf86ad5947b10f57e3ad864c60867a",
}


def run(*cmd, cwd=None):
    return subprocess.check_output(cmd, cwd=cwd, text=True, encoding="utf-8")


def capture(checkout, all_targets, all_features):
    options = [] if all_targets else ["--filter-platform", TARGET]
    if all_features:
        options.append("--all-features")
    data = json.loads(run("cargo", "metadata", "--locked", "--format-version", "1", *options, cwd=checkout))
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
    import argparse
    parser = argparse.ArgumentParser(description=__doc__)
    for field in ("before", "after", "destination"):
        parser.add_argument(field, type=Path)
    parser.add_argument("--all-targets", action="store_true")
    parser.add_argument("--all-features", action="store_true")
    args = parser.parse_args()
    before, after, destination = args.before, args.after, args.destination
    destination.mkdir(parents=True, exist_ok=True)
    for side, checkout in (("before", before), ("after", after)):
        assert run("git", "rev-parse", "HEAD", cwd=checkout).strip() == REVISIONS[side]
        (destination / (side + ".json")).write_text(json.dumps(capture(checkout, args.all_targets, args.all_features), indent=2) + "\n", encoding="utf-8")
    (destination / "cargo-version.txt").write_text(run("cargo", "--version"), encoding="utf-8")
