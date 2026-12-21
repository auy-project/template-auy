#!/usr/bin/env python3
"""Valida o índice de ADRs: toda decisão versionada é listada e tem cabeçalho mínimo."""

from __future__ import annotations

import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
ADR_DIR = ROOT / "docs/adr"


def main(argv: list[str]) -> int:
    errors: list[str] = []
    readme = ADR_DIR / "README.md"
    if not readme.exists():
        errors.append("docs/adr/README.md ausente")
        text = ""
    else:
        text = readme.read_text(encoding="utf-8")
    adrs = sorted(p for p in ADR_DIR.glob("0*.md") if p.name != "README.md")
    if not adrs:
        errors.append("nenhuma ADR versionada")
    for adr in adrs:
        if adr.name not in text:
            errors.append(f"ADR não indexada em README: {adr.name}")
        body = adr.read_text(encoding="utf-8")
        for field in ("- **Status:**", "- **Dono:**", "- **Data:**"):
            if field not in body:
                errors.append(f"{adr.name}: cabeçalho sem {field}")
    for line in text.splitlines():
        if "000" in line and ".md" in line:
            name = line.split("](", 1)[-1].split(")", 1)[0]
            if name.startswith("0") and not (ADR_DIR / name).exists():
                errors.append(f"README indexa ADR inexistente: {name}")
    if "--json" in argv:
        print(
            json.dumps(
                {
                    "success": not errors,
                    "command": "check_adr",
                    "data": {"adrs": [p.name for p in adrs], "errors": errors},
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
            print(f"adr: ok ({len(adrs)} decisões indexadas)")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
