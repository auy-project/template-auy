# ADR 0001 — Runner `repo` em conformidade com `gate-report/1`

- **Status:** aceito
- **Dono:** st-all-one
- **Data:** 2026-12-21

## Contexto

O runner anterior emitia gates sem `claim`/`not_proven`, usava `skip` como estado arbitrário e
`--strict` retornava sucesso mesmo com gates pendentes. O gate de ADR passava quando o arquivo de
asset existia, sem exigir decisão registrada. Isso não satisfaz o contrato MAIA de verificação.

## Decisão

O comando `repo verify module=template-auy` emite o envelope de dados `gate-report/1` com:

- catálogo fixo `catalog_version: "1.0.0"` e `adoption: "critical"`;
- cada gate com `id`, `status`, `claim`, `not_proven`, `file`, `line`, `hint`, `ms`;
- `status` restrito a `pass`, `fail`, `not_verified` e `waived`; `not_run` é lista separada de
  `{gate, required_at, reason}`;
- `--strict` falha com qualquer `fail`, `not_verified` ou `waived`;
- `--self-test` exercita o envelope de erro, o módulo desconhecido e o negativo dos validadores.

Gates de evidência para população final (`evidence.semantic`, `agent.measure`) não pertencem a esta
biblioteca: não há superfície de produto nem população final no crate; a justificativa está em
[`../evidence/README.md`](../evidence/README.md). Quando existir aplicação consumidora, a evidência
é do app e entra na matriz daquele produto.

O gate `adr.linked` executa `python3 tools/check_adr.py`, que exige índice e cabeçalho mínimo de
cada ADR. O gate `manifest.valid` valida `MODULE.md`, papéis, invariantes e existência das provas
apontadas por `test`.

## Consequências

- Um gate novo só passa a existir com comando real e erro acionável.
- Ferramentas ausentes viram `not_run` com `required_at: "critical"` e motivo; `not_run` não é
  contado como `pass`.
- O runner não depende de rede: `cargo deny` usa `--offline` por padrão e só consulta a rede
  quando `TEMPLATE_AUY_DENY_ONLINE=1`; os workflows definem esse opt-in explicitamente.
- O gate `pkg.check` usa `--allow-dirty` para provar o tarball antes do commit; no CI limpo o
  resultado é o mesmo e `cargo publish --dry-run`/`publish --locked` rodam no release ordenado.

## Revisão

Reabrir se o módulo passar a expor superfície de produto para população final ou se o catálogo de
gates do MAIA exigir novos estados.
