"""Capture portable examples from Cargo, retaining the fields cargo-twice reads."""
import json
from pathlib import Path
import subprocess
import sys

root = Path(__file__).resolve().parent
destination = Path(sys.argv[1])
destination.mkdir(parents=True, exist_ok=True)
for side in ("before", "after"):
    manifest = root / side / "Cargo.toml"
    cmd = ["cargo", "metadata", "--format-version", "1", "--manifest-path", str(manifest)]
    if "--locked" in sys.argv[2:]:
        cmd.append("--locked")
    data = json.loads(subprocess.check_output(cmd))
    # These two small fixtures contain one source per (name, version).
    ids = {p["id"]: p["name"] + "@" + p["version"] for p in data["packages"]}
    assert len(set(ids.values())) == len(ids)
    packages = sorted(({"id": ids[p["id"]], "name": p["name"], "version": p["version"]}
                       for p in data["packages"]), key=lambda p: p["id"])
    nodes = sorted(({"id": ids[n["id"]], "dependencies": sorted(ids[i] for i in n["dependencies"])}
                    for n in data["resolve"]["nodes"]), key=lambda n: n["id"])
    archive = {"packages": packages, "workspace_members": sorted(ids[i] for i in data["workspace_members"]),
               "resolve": {"nodes": nodes}}
    (destination / (side + ".json")).write_text(json.dumps(archive, indent=2) + "\n")
