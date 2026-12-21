#!/usr/bin/env python3
"""Compara a superfície reexportada em lib.rs com public.contracts do MODULE.md."""

from __future__ import annotations

import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
LIB = ROOT / "crates/template-auy/src/lib.rs"
MANIFEST = ROOT / "MODULE.md"


def exported_names() -> set[str]:
    source = LIB.read_text(encoding="utf-8")
    names: set[str] = set()
    for match in re.finditer(r"pub use ([^;]+);", source, re.S):
        stmt = match.group(1).replace("\n", " ")
        if "{" in stmt:
            prefix, rest = stmt.split("{", 1)
            body = rest.rsplit("}", 1)[0]
            for part in body.split(","):
                part = part.strip()
                if not part:
                    continue
                if part == "self":
                    names.add(prefix.strip().split("::")[-1])
                elif " as " in part:
                    names.add(part.split(" as ", 1)[1].strip())
                else:
                    names.add(part.split("::")[-1].strip())
        else:
            names.add(stmt.strip().split(" as ")[-1].strip().split("::")[-1])
    return names


def declared_names() -> set[str]:
    lines = MANIFEST.read_text(encoding="utf-8").splitlines()
    try:
        end = lines.index("---", 1)
    except ValueError:
        return set()
    in_public = False
    in_contracts = False
    out: set[str] = set()
    for line in lines[1:end]:
        if line == "public:":
            in_public = True
            continue
        if in_public and line and not line.startswith(" "):
            break
        if in_public and line.strip() == "contracts:":
            in_contracts = True
            continue
        if in_contracts:
            stripped = line.strip()
            if stripped.startswith("- "):
                out.add(stripped[2:].strip())
            elif stripped and not stripped.startswith("- "):
                in_contracts = False
    return out


def main(argv: list[str]) -> int:
    exported = exported_names()
    declared = declared_names()
    missing = sorted(exported - declared)
    extra = sorted(declared - exported)
    errors = []
    if missing:
        errors.append("export fora de public.contracts: " + ", ".join(missing))
    if extra:
        errors.append("public.contracts sem export: " + ", ".join(extra))
    if "--json" in argv:
        print(
            json.dumps(
                {
                    "success": not errors,
                    "command": "check_surface",
                    "data": {
                        "exports": len(exported),
                        "declared": len(declared),
                        "missing": missing,
                        "extra": extra,
                    },
                    "error": errors[0] if errors else None,
                    "warnings": [],
                },
                ensure_ascii=False,
            )
        )
    else:
        for error in errors:
            print(f"ERRO: {error}")
        if not errors:
            print(f"surface: ok ({len(exported)} exports == {len(declared)} contratos)")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
