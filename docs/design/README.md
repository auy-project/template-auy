# Índice de decisões — template-auy

> A fonte normativa é [`../../MODULE.md`](../../MODULE.md). A sequência executável é
> [`../implementation/11-sequencia-implementacao.md`](../implementation/11-sequencia-implementacao.md).
> Em divergência, o `MODULE.md` prevalece; a decisão correspondente recebe emenda ligada ao diff.

## 1. Contrato e fundamento

| # | Documento | Função |
|---|---|---|
| 00 | [`00-principios.md`](00-principios.md) | o que a engine é, o que não é, fronteiras com a família auy |
| 01 | [`01-arquitetura.md`](01-arquitetura.md) | três crates, pipeline, AST fechada, ordem dos validadores |
| 02 | [`02-decisoes.md`](02-decisoes.md) | registro D1…D20 com alternativas e gatilho de revisão |
| 03 | [`03-fronteira-de-escape.md`](03-fronteira-de-escape.md) | posições fechadas e quem autoriza markup |
| 04 | [`04-compilacao-e-diagnostico.md`](04-compilacao-e-diagnostico.md) | erro estruturado, span e golden |
| 05 | [`05-integracao-auy.md`](05-integracao-auy.md) | direção das dependências com `html-auy`/`css-auy` |
| 10 | [`10-desenho-ssr-compilado.md`](10-desenho-ssr-compilado.md) | desenho adotado, prós/contras e ganhos de SSR |
| 17 | [`17-fronteira-middleware-roteamento.md`](17-fronteira-middleware-roteamento.md) | a engine facilita middleware/roteamento; não os implementa |
| 20 | [`20-especificacao-consolidada.md`](20-especificacao-consolidada.md) | consolidação histórica R1…R12; rastreabilidade, não norma |
| 21 | [`21-panorama-final.md`](21-panorama-final.md) | resumo executivo e diferenciais objetivos |

## 2. Demanda e contexto

| # | Documento | Função |
|---|---|---|
| 08 | [`08-demanda-maxima-v7.md`](08-demanda-maxima-v7.md) | contratos observáveis no Maxima v7 |
| 09 | [`09-adr-demanda-maxima.md`](09-adr-demanda-maxima.md) | ADR: Maxima como referência, não alvo de substituição |
| 18 | [`18-comparativo-custo-beneficio.md`](18-comparativo-custo-beneficio.md) | encaixe em projeto real, custo e ganho |
| 19 | [`19-demandas-r-frotas-vs-askama.md`](19-demandas-r-frotas-vs-askama.md) | demanda do r-frotas e o que seria preciso para superar Askama |

## 3. Extensões, costuras e pendências

| # | Documento | Função |
|---|---|---|
| 06 | [`06-entrega-otimizada.md`](06-entrega-otimizada.md) | build, minificação medida, compressão, cache; sem ofuscação |
| 07 | [`07-assets-runtime.md`](07-assets-runtime.md) | `AssetKey`, resolução no composition root, SRI, prioridade |
| 11 | [`11-preparacao-sibling-crates.md`](11-preparacao-sibling-crates.md) | estado atual e extensões mínimas em `html-auy`/`css-auy` |
| 12 | [`12-conteudo-terceiros.md`](12-conteudo-terceiros.md) | `ExternalFrame` por padrão; `TrustedMarkup` registrado |
| 13 | [`13-flexibilidade-controlada.md`](13-flexibilidade-controlada.md) | escada `strict → policy → dynamic` sem relaxar a saída |
| 14 | [`14-interatividade-ssr.md`](14-interatividade-ssr.md) | formulários, `Operation`, partials e cliente mínimo |
| 15 | [`15-revisao-plano-interatividade.md`](15-revisao-plano-interatividade.md) | revisão de prioridade do protótipo |
| 16 | [`16-formulario-resultado-na-pagina.md`](16-formulario-resultado-na-pagina.md) | rascunho: formulário, resultado na página, verbos e JS mínimo |
| 22 | [`22-reflexoes-de-composicao.md`](22-reflexoes-de-composicao.md) | base comum, JS, runtime, dinamismo, Tiptap, casos comuns |
| 23 | [`23-integracao-ia-profunda.md`](23-integracao-ia-profunda.md) | view do agente, partials de streaming, confirmação e citação |
| 24 | [`24-arquivos-especiais.md`](24-arquivos-especiais.md) | referência tipada de robots, sitemap, well-known e arquivos de IA no documento |
| 25 | [`25-identidade-e-seo.md`](25-identidade-e-seo.md) | o que o template monta de identidade de página e o que só transporta |
| 26 | [`26-headers-derivados-de-metadados.md`](26-headers-derivados-de-metadados.md) | metadados que viram header e a divisão com o Caddy |
| 27 | [`27-orquestracao-de-scripts.md`](27-orquestracao-de-scripts.md) | prioridade de assets, hints e o que é póstumo ou do app |

Documentos de contexto não autorizam contrato novo. Quando uma recomendação vira requisito, ela entra
em `MODULE.md`, em `02-decisoes.md` e na fase correspondente de `../implementation/` no mesmo diff.

Referência: [`../ref/CORPUS.md`](../ref/CORPUS.md) e os rascunhos por família em `../ref/`.
