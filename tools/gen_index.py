#!/usr/bin/env python3
"""Gera index.json a partir de MODULE.md; nunca edite o derivado à mão."""

from __future__ import annotations

import hashlib
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MANIFEST = ROOT / "MODULE.md"
INDEX = ROOT / "index.json"


def front_matter(text: str) -> list[str]:
    lines = text.splitlines()
    if not lines or lines[0] != "---":
        raise SystemExit("MODULE.md sem front matter")
    try:
        end = lines.index("---", 1)
    except ValueError as error:
        raise SystemExit("MODULE.md com front matter não fechado") from error
    return lines[1:end]


def parse(text: str) -> dict:
    fields: dict[str, list[str]] = {}
    current: str | None = None
    for line in front_matter(text):
        if line.startswith("  ") and current:
            fields[current].append(line.strip())
        elif ":" in line:
            key, value = line.split(":", 1)
            current = key.strip()
            fields[current] = [value.strip()] if value.strip() else []
    context_token = ""
    for item in fields.get("context", []):
        if item.startswith("token:"):
            context_token = item[6:].strip()
    roles: dict[str, list[str]] = {}
    role = None
    for item in fields.get("roles", []):
        if item.endswith(":") and not item.startswith("- "):
            role = item[:-1]
            roles[role] = []
        elif item.startswith("- ") and role:
            roles[role].append(item[2:].strip())
    commands = {}
    for item in fields.get("commands", []):
        if ":" in item:
            key, value = item.split(":", 1)
            commands[key.strip()] = value.strip()
    contracts = []
    in_contracts = False
    for item in fields.get("public", []):
        if item == "contracts:":
            in_contracts = True
            continue
        if in_contracts and item.startswith("- "):
            contracts.append(item[2:].strip())
        elif in_contracts and not item.startswith("- "):
            in_contracts = False
    invariants = []
    for item in fields.get("invariants", []):
        if item.startswith("- id: "):
            invariants.append(item[6:].strip())
    return {
        "id": fields.get("id", [""])[0],
        "token": fields.get("token", [""])[0],
        "name": fields.get("name", [""])[0],
        "owner": fields.get("owner", [""])[0],
        "commands": commands,
        "publicContracts": contracts,
        "invariants": invariants,
        "context": {"token": context_token},
        "roles": roles,
    }


def build() -> str:
    text = MANIFEST.read_text(encoding="utf-8")
    module = parse(text)
    payload = {
        "format": "index/1",
        "manifestsHash": "sha256:" + hashlib.sha256(text.encode()).hexdigest(),
        "modules": [module],
    }
    return json.dumps(payload, ensure_ascii=False, indent=2, sort_keys=True) + "\n"


def envelope(success: bool, data: dict, error: dict | None) -> None:
    print(json.dumps({"success": success, "command": "index", "data": data, "error": error, "warnings": []}, ensure_ascii=False))


def main(argv: list[str]) -> int:
    check = "--check" in argv
    as_json = "--json" in argv
    expected = build()
    if check:
        actual = INDEX.read_text(encoding="utf-8") if INDEX.exists() else ""
        if actual == expected:
            if as_json:
                envelope(True, {"checked": ["index.json"]}, None)
            else:
                print("index.json em dia")
            return 0
        error = {"code": "index.stale", "message": "índice divergente do manifesto", "reproduce": "python3 tools/gen_index.py", "hint": "regenere; não edite index.json", "retryable": False}
        if as_json:
            envelope(False, {}, error)
        else:
            print(json.dumps(error, ensure_ascii=False), file=sys.stderr)
        return 4
    INDEX.write_text(expected, encoding="utf-8")
    if as_json:
        envelope(True, {"generated": ["index.json"]}, None)
    else:
        print("escrito index.json")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
