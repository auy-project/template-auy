# Implementação — template-auy

> **Estado:** F-1…F7 implementadas e verificadas; F8 com aceite executável coberto por `repo verify --strict` e evidência humana pendente. Contrato normativo: [`../../MODULE.md`](../../MODULE.md). Decisões vigentes: [`../adr/README.md`](../adr/README.md).
> Histórico: [`../design/`](../design/README.md). Dossiê: [`../ref/`](../ref/README.md).
> A ordem detalhada, incluindo P0/P1 nos crates irmãos, está em
> [`11-sequencia-implementacao.md`](11-sequencia-implementacao.md).
> Este diretório não cria segunda especificação: ele traduz o contrato em etapas verificáveis.
>
> **Removidos da superfície:** `slot` (metadado sem consumidor) e `ViewConfig` (sem efeito no
> documento). Onde os planos abaixo ainda os citam, o texto é histórico.

## Regras de execução

Todos os comandos sem `cd` são executados na raiz de `template-auy`. Comandos nos irmãos usam
`cd html-auy` ou `cd css-auy` explicitamente.

1. Uma fase por vez. A fase N+1 só começa com a fase N verde **duas vezes seguidas**.
2. Antes de qualquer linha de domínio, F-1 fixa workspace vazio, lint, MSRV, supply chain e CI.
3. Três crates publicáveis, nesta ordem de dependência:
   `template-auy-macros-core → template-auy-macros → template-auy`. Release é ferramenta de build,
   fora do workspace, sem `token` próprio.
4. `html_auy::Markup` é o único emissor de bytes. `template-auy` não escreve `String` HTML, não lê
   `Request`/`Response`/`Session`, não abre arquivo, não lê relógio, ambiente ou rede.
5. `HashMap`/`HashSet`, `SystemTime::now`, `std::env::var*`, `unwrap`/`expect`/`panic` em biblioteca
   são `deny`; exceção é `#[expect(..., reason = "...")]` local e ligada ao diff.
6. Todo erro tem `{code, message, span?, reproduce, hint?, retryable?}` e pelo menos um caso
   `trybuild`. Uma mensagem nova = um caso de teste.
7. Uma saída canônica = um golden versionado. Golden é byte-for-byte; regeneração é explícita.
8. Gate específico é **candidato** até ter sinal observável, linha de base, erro acionável,
   população, ADR ligada ao diff e teste de remoção. Nenhum candidato entra em `verify` por
   cerimônia.

Check de cada fase (mínimo):

```bash
cargo fmt --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
python3 docs/ref/verify_dossier.py
python3 tools/check_links.py
```

`verify_dossier.py` só é verde com o corpus `_ref/` restaurado: ele é ignorado pelo Git e registrado
em [`../ref/CORPUS.md`](../ref/CORPUS.md). Sem ele, o verificador reporta citações ausentes; o status
é `pending`, nunca uma aprovação por omissão.

## Sequência

| Etapa | Documento | Produto | Gate de saída |
|---|---|---|---|
| P0 | [`../design/11-preparacao-sibling-crates.md`](../design/11-preparacao-sibling-crates.md) | ponte documentada nos irmãos | links e manifests coerentes (concluído) |
| P1a | [`11-sequencia-implementacao.md`](11-sequencia-implementacao.md) §4.1 | `AssetPolicy` + `AssetPlan` em `html-auy` | concluído; `asset.plan.strict` candidato, ADR 0018, verify html/css 2× |
| P1b | [`11-sequencia-implementacao.md`](11-sequencia-implementacao.md) §4.2 | `ExternalFrame` + `TrustedMarkup` registrado | concluído; `third_party.port` candidato, ADR 0019, verify 2× |
| P1c | [`11-sequencia-implementacao.md`](11-sequencia-implementacao.md) §4.3 | extensões condicionais | sem gatilho observado; nenhuma extensão aberta |
| F-1 | [`00-rigor-e-gates.md`](00-rigor-e-gates.md) | workspace vazio + lint + CI + matriz de gates | concluído; fmt/clippy/test/deny/audit/docs/MSRV verdes 2× |
| F0 | [`01-nucleo-ast.md`](01-nucleo-ast.md) | `template-ast/1`, validadores puros, projetores | `ast.exhaustive`, `context.escape`, golden de AST |
| F1 | [`02-parser-e-diagnostico.md`](02-parser-e-diagnostico.md) | parser e ponte `proc_macro` com span | 8 `trybuild` congelados; fuzz de 10k pendente (`parser.no_panic` candidato) |
| F2 | [`03-codegen-e-canonical.md`](03-codegen-e-canonical.md) | gerador → `html_auy::Markup` | 15 fragmentos canônicos, ETag `sha256`, ordem independente; golden `.ast/.rs/.meta` inline |
| F3 | [`04-composicao-ssr.md`](04-composicao-ssr.md) | elementos, blocos, componentes, slots, config | concluído; `Component`, `ViewConfig`, slot vazio sem wrapper, clippy/MSRV verdes |
| F4 | [`05-interatividade-e-partials.md`](05-interatividade-e-partials.md) | `Operation`, `ServerFn`, `Partial`, `Swap`, POST→303 | contratos e cliente mínimo verdes; UI de `Request` coberta, negativos de swap pendentes |
| F5 | [`06-assets-e-terceiros.md`](06-assets-e-terceiros.md) | `AssetPlan::strict()` projetado, terceiros isolados | `AssetManifest`/`SiteAssets` + reexports de P1a/P1b; `JsonForScript` reexportado de `html-auy`, teste de template pendente |
| F6 | [`07-adaptador-e-entrega.md`](07-adaptador-e-entrega.md) | `CachePlan`, CSP estática, ETag, header pelo adaptador | `CachePlan`/`CspPlan`/`SeoData`/`Rendered` + adaptador de exemplo verdes |
| F7 | [`08-release-e-paridade.md`](08-release-e-paridade.md) | release tool, manifesto, minificação medida, modo parity | ferramenta fora do workspace com manifesto determinístico; paridade DOM manual, brotli candidato |
| F8 | [`09-aceite.md`](09-aceite.md) | aceite do protótipo | aceite executável em andamento; `repo verify` verde, dossiê e evidência humana pendentes |

O detalhe operacional de cada etapa — entrada, ação, saída, verificação, rollback e gate — está em
[`11-sequencia-implementacao.md`](11-sequencia-implementacao.md). A auditoria das 12 skills locais é
[`10-skills.md`](10-skills.md); ela não é fase nova.

## Matriz de status dos gates

| Status | Sentido | Hoje | Promoção planejada |
|---|---|---|---|
| `derivado` | vem do contrato ou da tese; precisa de teste, não de ADR nova | classe pronta | ativo na fase que o define |
| `candidato` | tem sinal, mas falta medição, ADR, população ou teste de remoção | `asset.plan.strict`, `third_party.port`, `client.no_eval`, `focus.preserved`, `cache.asset`, `parity.dom`, `minify.measured` | ver matriz em `11` §7 e tabelas de fase |
| `ativo` | entrou em `verify --strict` com ADR e teste de remoção | gates de F0…F7 | F8 |
| `manual` | evidência humana; nunca aprovado por gate interno | contraste composto, leitor de tela, teclado, navegador | permanece manual |

Uma fase só é aceita quando: seus testes e golden existem, o gate de saída falha com caso negativo
introduzido, o comando do gate roda verde duas vezes, a ADR de qualquer mudança de contrato está no
mesmo diff, e a documentação correspondente (`MODULE.md`, decisão, plano) foi atualizada. Rollback e
checklist de alinhamento estão em [`11-sequencia-implementacao.md`](11-sequencia-implementacao.md) §5 e §6.
