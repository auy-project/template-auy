# Operação — template-auy

O módulo é biblioteca `no_std + alloc`: não abre sockets, arquivos, relógio ou ambiente e não
emite logs nem telemetria de runtime. O processo que hospeda a view é o adaptador HTTP do
consumidor; cabe a ele registrar erro e métricas.

## Verificação e publicação

- `./repo verify module=template-auy --strict` é o sinal único de pronto; o envelope é
  `gate-report/1` com `claim`/`not_proven` por gate.
- `./repo verify --self-test` valida o envelope de erro, módulo inválido e negativos dos
  validadores.
- O CI roda fmt, clippy, testes, docs, exemplos, supply-chain e `repo verify --strict`.
- O release é disparado pela tag `v*`, confere a versão e publica em ordem
  `template-auy-macros-core → template-auy-macros → template-auy` com espera no índice entre
  etapas. O token fica em `CARGO_REGISTRY_TOKEN` no environment `crates-io`.

## Dependências e supply chain

`deny.toml` governa advisories, licenças, bans e fontes. `tools/check_features.py` falha se uma
feature opcional for adicionada sem ampliar a matriz; hoje todas as crates são sem features.
Dependências internas de workspace usam path+version e não são wildcards de registry.

## Observabilidade

Não há `tracing`, `log`, `metrics` ou OTLP no crate público (regra dura 13). O adaptador pode
medir latência/erros fora da view. O comando `repo verify` mede o tempo de cada gate em `ms` e
mantém o orçamento de 60 s para `--strict`.

Detalhes de telemetria e privacidade: [`telemetry.md`](telemetry.md).

## Falhas comuns

| Sintoma | Causa provável | Ação |
|---|---|---|
| `repo verify --strict` retorna 1 | gate `fail`, `not_verified` ou `waived` | leia o campo `hint` e o `status` no relatório |
| `cargo deny` lento localmente | busca de banco de advisories sem rede | o runner usa `--offline` por padrão; use `TEMPLATE_AUY_DENY_ONLINE=1` quando houver rede |
| `cargo package` de macros/template falha | `template-auy-macros-core`/`html-auy` ainda não publicados | publique em ordem pelo release; localmente valide `pkg.check` do núcleo com `--allow-dirty` |
| dossiê `pending` | corpus externo `_ref/` não versionado | restaure `_ref/` e rode `python3 docs/ref/verify_dossier.py`; não é gate de contrato |
