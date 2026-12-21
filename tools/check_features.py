#!/usr/bin/env python3
"""Garante a matriz de features: hoje não há feature opcional declarada nas crates."""

from __future__ import annotations

import json
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MANIFESTS = sorted(ROOT.glob("crates/*/Cargo.toml"))


def main(argv: list[str]) -> int:
    found: list[str] = []
    for path in MANIFESTS:
        data = tomllib.loads(path.read_text(encoding="utf-8"))
        features = data.get("features") or {}
        for name in features:
            found.append(f"{path.relative_to(ROOT)}:{name}")
    errors = []
    if found:
        errors.append(
            "features declaradas; amplie a matriz explícita e o gate: " + ", ".join(found)
        )
    if "--json" in argv:
        print(
            json.dumps(
                {
                    "success": not errors,
                    "command": "check_features",
                    "data": {"manifests": [str(p.relative_to(ROOT)) for p in MANIFESTS], "features": found},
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
            print("features: ok (sem features opcionais; all-features == default)")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
