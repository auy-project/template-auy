#!/usr/bin/env bash
# Gate `size.file_length`: arquivo editável novo tem <= 500 linhas.
# Arquivos legados listados em tools/file_length_baseline.txt são uma dívida rastreada:
# não podem crescer e precisam sair da lista quando forem divididos. Nenhuma isenção nova.
set -euo pipefail

limit=500
status=0
roots=("$@")
if ((${#roots[@]} == 0)); then
  roots=(.)
fi
for root in "${roots[@]}"; do
  if [[ ! -d "$root" ]]; then
    printf 'ERRO: raiz inexistente: %s\n' "$root" >&2
    exit 1
  fi
done
root_abs=$(cd "${roots[0]}" && pwd)
baseline_file="$root_abs/tools/file_length_baseline.txt"
declare -A baseline=()
if [[ -f "$baseline_file" ]]; then
  while read -r path lines; do
    [[ -z "${path:-}" || "${path:0:1}" == "#" ]] && continue
    baseline["$path"]="$lines"
  done < "$baseline_file"
fi
legacy=0
while IFS= read -r -d '' file; do
  if head -n 5 "$file" | grep -q '@generated'; then continue; fi
  if [[ "$(basename "$file")" == "llms-full.txt" ]]; then continue; fi
  rel="${file#./}"
  lines=$(wc -l <"$file")
  allowed="${baseline[$rel]:-}"
  if [[ -n "$allowed" ]]; then
    legacy=$((legacy + 1))
    if ((lines > allowed)); then
      printf 'ERRO: legado %s cresceu de %d para %d linhas; divida por responsabilidade.\n' "$rel" "$allowed" "$lines" >&2
      status=1
    fi
  elif ((lines > limit)); then
    printf 'ERRO: %s tem %d linhas (limite %d). Separe por responsabilidade.\n' "$file" "$lines" "$limit" >&2
    status=1
  fi
done < <(find "${roots[@]}" \
  -type d \( -name target -o -name .git -o -name _ref -o -name draft -o -name .knudge \) -prune -o \
  -type f ! -name '*.lock' \
    \( -name '*.rs' -o -name '*.md' -o -name '*.sh' -o -name '*.toml' \
       -o -name '*.yml' -o -name '*.yaml' -o -name '*.txt' \) -print0)
if ((status == 0)); then
  printf 'file-length: ok (limite %d; %d legado(s) rastreado(s))\n' "$limit" "$legacy"
fi
exit "$status"
