#!/usr/bin/env python3
"""Autoteste do runner: operações inválidas falham alto e validadores rejeitam caso negativo."""

from __future__ import annotations

import json
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "tools"))
import check_manifest  # noqa: E402
import check_surface  # noqa: E402


def run(*args: str) -> tuple[int, str, str]:
    proc = subprocess.run(
        [str(ROOT / "repo"), *args],
        cwd=ROOT,
        text=True,
        capture_output=True,
        check=False,
    )
    return proc.returncode, proc.stdout, proc.stderr


def main() -> int:
    errors: list[str] = []
    code, out, _ = run("bogus", "--json")
    if code != 2:
        errors.append(f"repo bogus deveria sair 2, saiu {code}")
    try:
        payload = json.loads(out)
        if payload.get("success") is not False or payload.get("error", {}).get("code") != "unmatched.operation":
            errors.append("envelope de operação desconhecida inválido")
    except json.JSONDecodeError:
        errors.append("repo bogus --json não emitiu JSON válido")
    code, out, _ = run("verify", "module=outro", "--json")
    if code != 2:
        errors.append(f"módulo inválido deveria sair 2, saiu {code}")
    if not out.strip().startswith("{"):
        errors.append("módulo inválido não emitiu envelope JSON")
    if check_manifest.validate(ROOT / "MODULE.md"):
        errors.append("MODULE.md atual deveria validar")
    with tempfile.TemporaryDirectory() as tmp:
        bad = Path(tmp) / "MODULE.md"
        text = (ROOT / "MODULE.md").read_text(encoding="utf-8").replace("adoption: critical", "adoption: inválida")
        bad.write_text(text, encoding="utf-8")
        if not check_manifest.validate(bad):
            errors.append("MODULE com adoption inválida foi aceito")
    exported = check_surface.exported_names()
    declared = check_surface.declared_names()
    if exported != declared:
        errors.append("superfície atual diverge de public.contracts")
    if not (exported - {"View"}):
        errors.append("parser de superfície não encontrou exports")
    result = {
        "success": not errors,
        "command": "verify_self_test",
        "data": {"errors": errors, "checks": 6, "exports": len(exported)},
        "error": errors[0] if errors else None,
        "warnings": [],
    }
    print(json.dumps(result, ensure_ascii=False))
    return 0 if not errors else 1


if __name__ == "__main__":
    raise SystemExit(main())
