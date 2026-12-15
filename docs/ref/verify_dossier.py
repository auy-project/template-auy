#!/usr/bin/env python3
"""Verificador mecânico dos dossiês de referência em ``docs/ref/``.

Uso (a partir da raiz do repositório)::

    python3 docs/ref/verify_dossier.py

Apenas biblioteca padrão do Python 3 (UTF-8, sem dependências). Para cada
``docs/ref/**/*.md`` (exceto ``CORPUS.md`` e este próprio script) emite uma
linha ``OK <arquivo>`` ou ``FAIL <arquivo>: <erros>`` e termina com código 1
se qualquer dossiê falhar. O verificador não corrige nada: apenas reporta.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

# Raiz do repositório, derivada da localização do script (docs/ref/<aqui>).
ROOT = Path(__file__).resolve().parents[2]
REF_DIR = ROOT / "docs" / "ref"
CORPUS = REF_DIR / "CORPUS.md"

# Citação: <caminho>:N ou <caminho>:N-M. O caminho não pode conter ':', '`',
# espaços, colchetes nem parênteses, o que torna o especificador de linha
# inequívoco. Qualquer prefixo é capturado; a classificação (_ref/ ou não)
# acontece depois, para poder detectar citações fora de _ref/.
PATH_LINE_RE = re.compile(
    r"(?P<path>[^\s:`\[\]()]+):(?P<n>\d+)(?:-(?P<m>\d+))?"
)
FENCE_RE = re.compile(r"^\s*(`{3,}|~{3,})")
H2_LIMITES_RE = re.compile(r"^##\s+Limites\b")
ELLIPSIS = {"…", "..."}
FILE_EXT_RE = re.compile(r"\.[A-Za-z0-9]{1,8}$")


def rel(path: Path) -> str:
    """Caminho determinístico, relativo à raiz, com '/' (não '\\')."""
    try:
        return path.resolve().relative_to(ROOT).as_posix()
    except ValueError:
        return path.as_posix()


def read_lines(path: Path) -> list[str]:
    """Linhas UTF-8 sem os terminadores de linha (splitlines)."""
    return path.read_text(encoding="utf-8", errors="replace").splitlines()


def looks_like_path(token: str) -> bool:
    """Distinguir um caminho de número de versão/identificador solto."""
    return "/" in token or bool(FILE_EXT_RE.search(token))


def parse_blocks(lines: list[str]) -> tuple[list[tuple[int, int, list[str]]], set[int]]:
    """Localizar cercas de código.

    Devolve ``(blocos, dentro)`` onde cada bloco é
    ``(índice_abertura, índice_fechamento, linhas_de_conteúdo)`` e ``dentro``
    contém os índices de linhas que estão no interior de alguma cerca.
    """
    blocks: list[tuple[int, int, list[str]]] = []
    inside: set[int] = set()
    n = len(lines)
    i = 0
    while i < n:
        opener_match = FENCE_RE.match(lines[i])
        if not opener_match:
            i += 1
            continue
        marker = opener_match.group(1)[0]
        opener = i
        j = i + 1
        while j < n:
            close_match = FENCE_RE.match(lines[j])
            if close_match and close_match.group(1)[0] == marker:
                break
            j += 1
        close = j if j < n else n
        content = lines[opener + 1 : close]
        inside.update(range(opener + 1, close))
        blocks.append((opener, close, content))
        i = (j + 1) if j < n else n
    return blocks, inside


def in_order(block_lines: list[str], file_lines: list[str]) -> bool:
    """Sequência ordenada: cada linha do bloco existe no arquivo, em ordem.

    Linhas vazias e linhas ``…`` já foram removidas do bloco. A comparação é
    literal (apesar de espaços à direita, que costumam sumir na cópia), e o
    arquivo pode conter linhas intermediárias (omissões marcadas por ``…``).
    """
    it = iter(file_lines)
    for wanted in block_lines:
        target = wanted.rstrip()
        if not any(target == candidate.rstrip() for candidate in it):
            return False
    return True


class Verifier:
    def __init__(self) -> None:
        self.systems = self._load_systems()
        self.cache: dict[Path, list[str] | None] = {}

    @staticmethod
    def _load_systems() -> set[str]:
        """Sistemas listados na primeira coluna da tabela de CORPUS.md."""
        systems: set[str] = set()
        if not CORPUS.is_file():
            return systems
        for line in read_lines(CORPUS):
            if not line.lstrip().startswith("|"):
                continue
            match = re.search(r"`([^`]+)`", line)
            if match:
                systems.add(match.group(1))
        return systems

    def file_lines(self, path: Path) -> list[str] | None:
        if path not in self.cache:
            self.cache[path] = read_lines(path) if path.is_file() else None
        return self.cache[path]


def verify_md(path: Path, verifier: Verifier) -> list[str]:
    """Devolver a lista de erros de um dossiê (vazia quando está correto)."""
    errors: list[str] = []
    lines = read_lines(path)

    # 4) cabeçalho de nível 1 no início e seção '## Limites'.
    first_nonblank = next((ln for ln in lines if ln.strip()), "")
    if not first_nonblank.startswith("# "):
        errors.append("falta cabeçalho '# ' no início do arquivo")
    if not any(H2_LIMITES_RE.match(ln) for ln in lines):
        errors.append("falta seção '## Limites'")

    blocks, inside = parse_blocks(lines)

    # 1/2/5) citações em texto inline: qualquer linha fora de uma cerca.
    cites_by_line: dict[int, list[tuple[str, int, int]]] = {}
    for idx, line in enumerate(lines):
        if idx in inside or FENCE_RE.match(line):
            continue
        found: list[tuple[str, int, int]] = []
        for match in PATH_LINE_RE.finditer(line):
            raw_path = match.group("path")
            start = int(match.group("n"))
            end = int(match.group("m")) if match.group("m") else start
            found.append((raw_path, start, end))
        cites_by_line[idx] = found

        for raw_path, start, end in found:
            if not raw_path.startswith("_ref/"):
                continue  # fora de _ref/ é tratado abaixo, só em código inline
            parts = raw_path.split("/")
            if len(parts) < 3 or not all(parts[:2]):
                errors.append(f"citação _ref malformada: '{raw_path}:{start}'")
                continue
            system = parts[1]

            # 5) todo sistema citado deve constar em CORPUS.md.
            if system not in verifier.systems:
                errors.append(f"sistema '{system}' ausente de docs/ref/CORPUS.md")

            # 2) arquivo existe e N (ou N-M) está dentro do número de linhas.
            target = ROOT.joinpath(*parts)
            try:
                target.resolve().relative_to((ROOT / "_ref" / system).resolve())
            except ValueError:
                errors.append(f"citação escapa de _ref/{system}: '{raw_path}'")
                continue
            source_lines = verifier.file_lines(target)
            if source_lines is None:
                errors.append(f"arquivo citado não existe: '{raw_path}'")
                continue
            if start < 1 or end < start or end > len(source_lines):
                errors.append(
                    f"linha {start}-{end} fora de intervalo "
                    f"(arquivo tem {len(source_lines)} linhas): '{raw_path}'"
                )

    # 5) nenhuma citação usa repositório fora de _ref/. Um "caminho:linha"
    # com aparência de caminho (barra ou extensão de arquivo) é tratado como
    # citação; o heurístico evita confundir números de versão em prosa.
    for idx, line in enumerate(lines):
        if idx in inside or FENCE_RE.match(line):
            continue
        for match in PATH_LINE_RE.finditer(line):
            raw_path = match.group("path")
            start = int(match.group("n"))
            if raw_path.startswith("_ref/") or "//" in raw_path:
                continue  # URL ou citação válida já processada acima
            if looks_like_path(raw_path):
                errors.append(
                    f"citação fora de _ref/: '{raw_path}:{start}'"
                )

    # 3) conteúdo de cada cerca precedida por citação _ref/ confere com o
    # arquivo citado, literalmente e em ordem.
    for opener, _close, content in blocks:
        if opener == 0:
            continue
        preceding = [
            cite
            for cite in cites_by_line.get(opener - 1, [])
            if cite[0].startswith("_ref/")
        ]
        if not preceding:
            continue
        raw_path, start, _end = preceding[0]
        parts = raw_path.split("/")
        if len(parts) < 3:
            continue
        source_lines = verifier.file_lines(ROOT.joinpath(*parts))
        if source_lines is None:
            continue  # inexistência já reportada na etapa 2
        block_lines = [
            ln
            for ln in content
            if ln.strip() != "" and ln.strip() not in ELLIPSIS
        ]
        if not in_order(block_lines, source_lines):
            errors.append(
                f"bloco após '{raw_path}:{start}' não aparece literalmente "
                "no arquivo citado, em ordem"
            )

    # Erros estáveis: deduplicados, mantendo a ordem de descoberta.
    seen: set[str] = set()
    unique: list[str] = []
    for error in errors:
        if error not in seen:
            seen.add(error)
            unique.append(error)
    return unique


def main() -> int:
    verifier = Verifier()
    dossiers = sorted(p for p in REF_DIR.rglob("*.md") if p.name != "CORPUS.md")
    failed = False
    for dossier in dossiers:
        errors = verify_md(dossier, verifier)
        if errors:
            failed = True
            print(f"FAIL {rel(dossier)}: {'; '.join(errors)}")
        else:
            print(f"OK {rel(dossier)}")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
