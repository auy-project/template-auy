#!/usr/bin/env python3
"""Confere que os crates herdam os lints do workspace e declaram a identidade de publicação."""

from __future__ import annotations

import json
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PUBLISHABLE = (
    "crates/template-auy-macros-core/Cargo.toml",
    "crates/template-auy-macros/Cargo.toml",
    "crates/template-auy/Cargo.toml",
)


def main(argv: list[str]) -> int:
    errors: list[str] = []
    root = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
    lints = root.get("workspace", {}).get("lints", {})
    for key in ("rust", "clippy", "rustdoc", "cargo"):
        if key not in lints:
            errors.append(f"workspace.lints.{key} ausente")
    for rel in PUBLISHABLE:
        path = ROOT / rel
        data = tomllib.loads(path.read_text(encoding="utf-8"))
        package = data.get("package", {})
        if data.get("lints") != {"workspace": True}:
            errors.append(f"{rel}: [lints] workspace = true ausente")
        for key in ("description", "license", "repository", "readme", "keywords", "categories"):
            if not package.get(key):
                errors.append(f"{rel}: metadado {key} ausente")
        include = package.get("include", [])
        if not isinstance(include, list) or not include:
            errors.append(f"{rel}: include ausente")
        else:
            joined = " ".join(include)
            for required in ("src/**", "LICENSE-*", "CHANGELOG.md"):
                if required not in joined:
                    errors.append(f"{rel}: include sem {required}")
        docs = data.get("package", {}).get("metadata", {}).get("docs", {}).get("rs")
        if not (ROOT / rel).with_name("README.md").exists() and package.get("readme"):
            readme = (ROOT / rel).parent / str(package["readme"])
            if not readme.exists():
                errors.append(f"{rel}: readme não resolve: {package['readme']}")
        if docs not in ({"all-features": True}, None):
            errors.append(f"{rel}: docs.rs inválido")
    if "--json" in argv:
        print(
            json.dumps(
                {
                    "success": not errors,
                    "command": "check_lints",
                    "data": {"errors": errors},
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
            print("lints/identidade: ok")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
