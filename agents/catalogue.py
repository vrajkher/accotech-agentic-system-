"""Generate versioned role definitions directly from the reviewed v1.3 tables."""

import json
import re
from pathlib import Path

root = Path(__file__).resolve().parents[1]
plan = (root / "MASTER_PLAN.md").read_text()
agents = {}
for key, title in re.findall(r"^\| (A\d\d(?:\.\d\d)*) \| ([^|]+) \|", plan, re.M):
    assert key not in agents
    parent = key.rpartition(".")[0] or ("A00" if key != "A00" else None)
    agents[key] = dict(
        id=key, parent=parent, goal=title.strip(), excluded=key in {"A04.01", "A04.12"}
    )
assert len(agents) == 301
assert len({v["parent"] for v in agents.values()} - {None}) == 29
roles = dict(version="1.3", roles=list(agents.values()))
(root / "agents/roles.json").write_text(json.dumps(roles, indent=2) + "\n")
items = {}
for key, name in re.findall(r"^\| ([FC]\d\d) \| ([^|]+) \|", plan, re.M):
    items[key] = "excluded" if key in {"C08"} else "deferred"
for key in "F01 F02 F03 F04 F06 F08 F09 F11 F12 F13 F14 F15 F19 F20 F21 F22 F24 F25 F26 F27 F39 F41 F42 F49 F58 F59 F60 C01 C02 C03 C04 C05".split():
    items[key] = "partial-local"
assert len(items) == 80
(root / "schemas/coverage.json").write_text(json.dumps(items, indent=2) + "\n")
