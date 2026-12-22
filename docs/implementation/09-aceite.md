# F8 — Aceite do protótipo

> **Entrada:** F7 verde. **Saída:** decisão documentada de que o recorte paga o custo, com gates
> ativos/candidatos separados e evidência humana onde nenhum gate interino pode aprovar.

## Objetivo

Fechar o ciclo sinal → gate barato → erro acionável → medição → ADR → teste de remoção. Um protótipo
é aceito quando o caminho único funciona de ponta a ponta e quando a remoção de cada gate ativo muda
diff, erro ou custo. Caso contrário, a peça específica sai; a tese não é adaptada ao protótipo.

## DoD — critérios de aceite

| # | Critério | Comando/evidência | Resultado |
|---|---|---|---|
| 1 | Rigor verde duas vezes | `fmt`, `clippy -D warnings`, `test`, `deny`, `msrv`, `docs` | verde: fmt/clippy/test e `repo verify` 2× |
| 2 | Workspace com três crates, nenhum quarto | `Cargo.toml` + `MODULE.md` | três crates, consistente |
| 3 | Caso de uso de F3 compila e gera golden | `cargo test -p template-auy --test composition` | verde na suíte |
| 4 | Erros estruturados com span e `reproduce` | `cargo test -p template-auy-macros --test ui` | 11 casos verdes |
| 5 | AST/golden/código/bytes estáveis | `cargo test -p template-auy-macros-core` e `cargo test -p template-auy --test canonical` | verde na suíte |
| 6 | ETag/304 estáveis por contexto fechado | `cargo test -p template-auy --test cache` | verde na suíte |
| 7 | Documento e partial equivalentes por DOM | `cargo test -p template-auy --test partial` | bytes verdes; DOM real é manual |
| 8 | Nenhum sink cru, request/response ou segundo emissor | `ui/*.rs` + varredura do JS | `api_removed` e `boundary_imports` verdes |
| 9 | Assets e terceiros fechados e auditados | `assets.rs`, `third_party.rs`, ADRs | verde na suíte |
| 10 | Release determinístico e sem runtime | `cargo test --manifest-path tools/template-auy-release/Cargo.toml` | 2 testes verdes |
| 11 | `repo verify module=template-auy --strict` | CLI `repo`; fallback até existir: `cargo test --workspace --all-features` + `repo gen --check` | verde 2× |
| 12 | Evidência humana de UI | `axe`/`sniff`, teclado, leitor de tela, navegador | `pending`/`manual` até executar |

## Gates — matriz final

| Gate | Status ao aceitar | Prova |
|---|---|---|
| `lint.rigor`, `msrv.declared`, `supply.chain`, `template.gates.measured` | ativo | CI + F-1 |
| `schema.valid`, `schema.version`, `ast.exhaustive`, `context.escape`, `effect.absent`, `determinism.injected`, `diag.structured` | ativo | F0 |
| `template.parse`, `diag.span`, `diag.accumulated`, `syntax.rejected`, `parser.no_panic` | ativo | F1 |
| `template.canonical_bytes`, `codegen.golden`, `order.deterministic`, `emitter.single` | ativo | F2 |
| `template.semantic_base`, `template.no_raw_html`, `template.config.values_only`, `composition.shell_only`, `slot.empty_no_wrapper` | ativo | F3 |
| `template.fragment.equivalent`, `template.operations.metadata_only`, `template.no_client_state`, `form.method_closed`, `path.registered`, `swap.closed`, `partial.registered` | ativo | F4 |
| `template.assets.declared`, `asset.missing`, `asset.live`, `template.third_party.isolated`, `client.no_eval` | ativo | F5 |
| `template.cache.metadata_only`, `cache.canonical`, `cache.partial`, `sri.external`, `cache.asset`, `seo.graph` | ativo | F6 |
| `build.deterministic`, `response.canonical`, `no.obfuscation` | ativo | F7 |
| `focus.preserved`, `a11y.field`, `parity.dom`, `parity.bytes`, `minify.measured`, `browser.evidence` | candidato/manual | ADR por rota, evidência humana ou perfil não produzido; nunca aprovado por gate interino |

## Teste de remoção agregado

Para cada gate `ativo`, executar:

1. desligar o gate em um branch descartável;
2. introduzir o contraexemplo correspondente (como nas tabelas de cada fase);
3. registrar se `diff`, erro, custo ou uso muda;
4. se nada mudar, remover o gate do `verify --strict` e atualizar a matriz no mesmo diff.

Gates de produto (teclado, foco, leitor de tela, contraste composto) são exceção documentada:
removê-los muda o produto, não apenas o custo. Ainda assim, nenhum deles é aprovado sem amostragem
real com pessoas e tecnologia assistiva.

## Decisão de continuidade

| Resultado | Ação |
|---|---|
| Todos os critérios 1–11 verdes e 12 com evidência real | publicar a versão vigente (`0.2.0`); marcar módulo como implementado em `MODULE.md` |
| Critérios 1–11 verdes, 12 pendente | publicar protótipo com `manual`/`pending` explícito; não reivindicar A11y/desempenho de campo |
| Algum gate ativo sem teste de remoção | rebaixar a candidato e reabrir a fase correspondente |
| Custo de compilação ou monomorphização estourar o orçamento | ADR com medição; reavaliar D1 (três crates) e D18 (sintaxe), não relaxar escape/determinismo |

## Limites

- O protótipo está implementado; evidência de navegador, teclado, leitor de tela e contraste composto
  continua pendente de execução humana.
- `auy gen`, `auy verify`, `mcp-auy` e runner de evals são alvos fora deste módulo.
- Conformidade real, resistência a ataque e desempenho de campo continuam sob verificação humana.

Adições das skills locais ([`10-skills.md`](10-skills.md) §3): LCP/INP/CLS seguem como metas de
campo do consumidor; `axe`/sniff são sinal candidato, nunca aprovação de teclado, foco, leitor de
tela ou contraste composto.

