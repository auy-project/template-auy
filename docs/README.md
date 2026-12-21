# Documentação — template-auy

## Hierarquia de fontes

1. [`../MODULE.md`](../MODULE.md) — contrato normativo do módulo; prevalece em divergência.
2. [`adr/`](adr/README.md) — decisões operacionais e de contrato vigentes.
3. [`usage/`](usage/README.md) e [`ops/`](ops/README.md) — uso público, verificação, release e operação.
4. [`implementation/`](implementation/README.md) — ordem executável, gates e DoD; não cria segunda especificação.
5. [`design/`](design/README.md) — decisões históricas, contexto e rastreabilidade; não é autoridade de implementação.
6. [`ref/`](ref/README.md) — corpus de referência e verificador de dossiê; evidência externa, não contrato.
7. [`evidence/`](evidence/README.md) — escopo de evidência interna versus evidência humana do consumidor.

## Leitura mínima

| Ordem | Documento | Para responder |
|---|---|---|
| 1 | [`../MODULE.md`](../MODULE.md) | o que a crate promete e o que não entra |
| 2 | [`implementation/11-sequencia-implementacao.md`](implementation/11-sequencia-implementacao.md) | por onde começar, incluindo html-auy/css-auy |
| 3 | [`implementation/README.md`](implementation/README.md) | índice das fases F-1…F8 e matriz de gates |
| 4 | [`design/20-especificacao-consolidada.md`](design/20-especificacao-consolidada.md) | de onde veio cada requisito |
| 5 | [`design/11-preparacao-sibling-crates.md`](design/11-preparacao-sibling-crates.md) | o que pertence aos crates irmãos antes da macro |

## Regra de fronteira

Se uma melhoria cabe em `html-auy` ou `css-auy`, a mudança começa nela: spec, tipo, validador e golden
em `html-auy`; `spec/css.toml`, `LayerOrder` e golden em `css-auy`. `template-auy` só projeta tipos
que já existem. Não se cria tipo paralelo na template para destravar implementação.

## Convenções

- Fases são `P0`/`P1` (pré-etapas nos irmãos) e `F-1`, `F0`…`F8` (núcleo). Uma fase só avança com a
  anterior verde duas vezes.
- Gate `derivado` precisa de teste; `candidato` precisa de sinal, medição, ADR, população e teste de
  remoção antes de entrar em `verify --strict`; `manual` nunca é aprovado por gate interno.
- Nenhum documento de `design/` autoriza código sem decisão ligada ao diff e atualização de
  `MODULE.md`, plano de fase e matriz de gates no mesmo commit.
