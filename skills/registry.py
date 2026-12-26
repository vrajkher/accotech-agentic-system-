"""Validate an immutable package before proposing, reviewing or using a version."""

import hashlib
import json
from datetime import date
from pathlib import Path

import yaml
from jsonschema import Draft202012Validator

FILES = (
    "SKILL.md",
    "manifest.yaml",
    "input.schema.json",
    "output.schema.json",
    "rules.yaml",
    "permissions.yaml",
    "examples/input.json",
    "tests/fixture.json",
    "CHANGELOG.md",
)


def validate(folder):
    folder = Path(folder)
    content = {}
    for name in FILES:
        path = folder / name
        if not path.resolve().is_relative_to(folder.resolve()) or not path.is_file():
            raise ValueError("Package file missing or outside root")
        content[name] = path.read_text()
        if not content[name].strip():
            raise ValueError("Empty package file")
    manifest = yaml.safe_load(content["manifest.yaml"])
    version = manifest["version"]
    if (
        manifest["owner"] != "A01"
        or manifest["name"] != "source_index"
        or not isinstance(version, int)
        or version < 1
        or manifest["rollback"] != version - 1
        or manifest["dependencies"] != []
        or manifest["jurisdiction"] != "synthetic"
        or not manifest["sources"]
    ):
        raise ValueError("Unsupported package")
    if date.fromisoformat(manifest["start"]) > date.fromisoformat(manifest["end"]):
        raise ValueError("Invalid dates")
    if yaml.safe_load(content["permissions.yaml"]) != ["read_scoped_documents"]:
        raise ValueError("Excess permissions")
    rules = yaml.safe_load(content["rules.yaml"])
    if rules not in ({"order": "source"}, {"order": "sorted"}):
        raise ValueError("Unknown rule")
    schemas = []
    for side in ("input", "output"):
        schema = json.loads(content[side + ".schema.json"])
        if "$ref" in json.dumps(schema) or "$dynamicRef" in json.dumps(schema):
            raise ValueError("External schema references disabled")
        Draft202012Validator.check_schema(schema)
        schemas.append(Draft202012Validator(schema))

    def execute(refs):
        schemas[0].validate(refs)
        result = sorted(refs) if rules["order"] == "sorted" else list(refs)
        schemas[1].validate(result)
        return result

    execute(json.loads(content["examples/input.json"]))
    case = json.loads(content["tests/fixture.json"])
    if execute(case["input"]) != case["output"]:
        raise ValueError("Fixture failed")
    digest = hashlib.sha256(json.dumps(content, sort_keys=True).encode()).hexdigest()
    return manifest, digest, execute


def proposal(folder):
    manifest, digest, _ = validate(folder)
    return dict(
        kind="M05",
        key="skill/source_index",
        summary=digest,
        source=f"source_index/v{manifest['version']}",
        ttl_seconds=31536000,
    )


def installed(folder, facts, period):
    manifest, digest, execute = validate(folder)
    if not manifest["start"][:7] <= period <= manifest["end"][:7]:
        raise ValueError("Outside approved period")
    if not any(
        f["kind"] == "M05"
        and f["key"] == "skill/source_index"
        and f["source"] == f"source_index/v{manifest['version']}"
        and f["summary"] == digest
        for f in facts
    ):
        raise PermissionError("Unapproved package")
    return execute
