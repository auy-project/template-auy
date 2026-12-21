# ADR 0004 — Linha de base rastreada de tamanho de arquivo

- **Status:** aceito
- **Dono:** st-all-one
- **Data:** 2026-12-21

## Contexto

O gate `size.file_length` (limite de 500 linhas) não existia no template; seis arquivos legados
já ultrapassavam o limite (`parse.rs`, `ast.rs`, `validate.rs`, `project.rs`, `convert.rs` do
importador e `pages.rs` dos exemplos). Separar todos no mesmo diff misturaria refatoração de
parser/exemplos com a correção de contrato e release.

## Decisão

- Arquivos novos ou não listados devem ter até 500 linhas.
- Os seis arquivos legados ficam em `tools/file_length_baseline.txt` com o tamanho atual; o gate
  falha se qualquer um crescer ou se um arquivo fora da lista passar de 500 linhas.
- Remover um arquivo da linha de base é obrigatório quando ele for dividido; a dívida não é
  renovada por conveniência.

## Consequências

O gate já bloqueia crescimento e novos arquivos grandes enquanto a separação incremental ocorre
em mudanças próprias, sem esconder a dívida no relatório do `repo verify`.

## Revisão

Reabrir ao dividir cada arquivo legado ou se o limite canônico do MAIA mudar.
