#!/usr/bin/env python3
"""Verifica links relativos em MODULE.md, README.md e docs/**/*.md.

Uso::

    python3 tools/check_links.py
    python3 tools/check_links.py --json

Apenas biblioteca padrão. Fences de código são ignoradas: exemplo não é link real.
Links externos (http, https, mailto) e âncoras puras também são ignorados.
"""

from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SCAN = [ROOT / "docs"]
ROOT_FILES = ["README.md", "MODULE.md"]
LINK = re.compile(r"\[[^\]]*\]\(([^)\s]+)\)")
FENCE = re.compile(r"^(```|~~~)")


def files() -> list[Path]:
    found = [ROOT / name for name in ROOT_FILES if (ROOT / name).exists()]
    for base in SCAN:
        if base.exists():
            found.extend(sorted(base.rglob("*.md")))
    return found


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--json", action="store_true", help="saída estruturada")
    args = parser.parse_args(sys.argv[1:] if argv is None else argv)

    broken: list[str] = []
    checked = 0
    for path in files():
        inside = False
        for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
            if FENCE.match(line.strip()):
                inside = not inside
                continue
            if inside:
                continue
            for target in LINK.findall(line):
                if target.startswith(("http://", "https://", "mailto:", "#")):
                    continue
                target_path = target.split("#", 1)[0]
                if not target_path:
                    continue
                checked += 1
                if not (path.parent / target_path).resolve().exists():
                    broken.append(f"{path.relative_to(ROOT)}:{number} -> {target}")

    if args.json:
        print(json.dumps({"checked": checked, "broken": broken}, ensure_ascii=False, indent=2))
    else:
        for item in broken:
            print(f"BROKEN {item}")
        print(f"{checked} link(s) relativos verificados, {len(broken)} quebrado(s)")
    return 1 if broken else 0


if __name__ == "__main__":
    raise SystemExit(main())
