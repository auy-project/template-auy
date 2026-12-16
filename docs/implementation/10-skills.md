# 10 — Operacionalização das skills locais

> **Estado:** auditoria de 2026-12-15, com três revisões paralelas (web, engine, periféricas).
> **Não é contrato:** é a tradução das 12 skills em `../../.agents/skills/` para o plano F-1…F8.
> A fonte normativa continua [`../../MODULE.md`](../../MODULE.md). Toda ação marcada `candidato`
> precisa de sinal, medição, ADR ligada ao diff, população e teste de remoção antes de entrar em
> `verify --strict`.

## 1. Inventário e classificação

| Skill | Uso no projeto | Dono | Resultado |
|---|---|---|---|
| `rust/SKILL.md` | F-1, F0, F1, F2: lints, fases tipadas do parser, testes e Cargo | núcleo | absorver regras de tooling e pureza |
| `jsx/SKILL.md` | F1/F2/F4: transform como contrato, triagem,de pureza, limites de cliente | núcleo/adaptador | absorver diagnóstico e tipos; rejeitar VDOM/hidratação |
| `javascript-moderno/SKILL.md` | F4/F5: módulo ESM único do cliente mínimo | adaptador | absorver ESM/erros/Intl; rejeitar globais e mutação de estado |
| `html-moderno/SKILL.md` | F3/F5/F6: semântica, links, mídia, formulário, documento base | núcleo + `html-auy` | absorver projeções tipadas; rejeitar HTML cru |
| `css-moderno/SKILL.md` | F3/F5: tokens, folha `a11y`, responsividade | `css-auy`/consumidor | nenhum emissor CSS novo na template |
| `web-accessibility/SKILL.md` | F3/F4/F8: `SemanticNode`, `Field`, foco, região viva | núcleo + evidência humana | contrato tipado; conformidade real é manual |
| `web-performance/SKILL.md` | F5/F6/F7: assets, prioridade, cache, orçamento de bytes | adaptador/consumidor | metas de campo não viram gate do crate |
| `web-security-review/SKILL.md` | F5/F6: CSP, SRI, headers, fronteira de ameaça | adaptador | CSP estática por hash; nonce de request rejeitado |
| `protobuf/SKILL.md` | nenhuma no núcleo; só API binária interna real | consumidor | fora da wire SSR; JSON é porta de dados validada |
| `pwa/SKILL.md` | manifesto/service worker/offline | consumidor | assets já publicados; nenhum runtime na template |
| `mdn-web-api-docs/SKILL.md` | estilo de documentação: sentence case, definição curta, exemplo com erro | docs | somente convenção transferível; sem macros MDN |
| `xml-moderno/SKILL.md` | nenhuma; XML legado é artefato separado | fora/consumidor | sem `DOMParser`/XSLT no core |

## 2. Contradições resolvidas a favor do contrato

| Tensão | Origem na skill | Resolução | Fase |
|---|---|---|---|
| CSP com nonce por request vs CSP estática | `web-security-review/SKILL.md:109,124-127` | manter `CspPlan` sem nonce; `script-src` por hash de build ou `self` para same-origin versionado; sem `unsafe-inline`, `unsafe-eval` ou `strict-dynamic`; ADR registra o desvio | F5/F6 |
| CSS crítico inline vs proibição de `<style>`/`style=` | `web-performance/SKILL.md:26`; `css-moderno/03-performance.md:141-144` | `css.critical` vira `AssetKey`, emitido como um `<link>` no início de `<head>`, versionado/SRI; inline só com medição, ADR e hash estático | F3/F5/F7 |
| LCP/INP/CLS como meta vs gate | `web-performance/06-core-web-vitals.md:13-15` | permanecem meta de campo do consumidor; F7 mede orçamento de bytes; F8 registra `manual`/`pending` | F7/F8 |
| Sanitizar `__html` com allowlist vs porta única | `jsx/11:27-35` | `ExternalFrame` por padrão; renderer registrado produz o único tipo confiável, com política e dono | F5 |
| Validação de props em runtime vs compilação | `jsx/SKILL.md:44` | matriz `ExprTy × Position` no núcleo; schema de dados fica na borda do consumidor, nunca em `macros-core` | F0/F1 |
| Protobuf/XML/PWA como transporte ou emissor | `protobuf/SKILL.md:45,69-70`; `xml-moderno/SKILL.md:29`; `pwa/SKILL.md:24-33` | fora do núcleo; wire SSR é HTML canônico; JSON externo é dado validado; worker serve bytes já publicados | MODULE/F6 |

## 3. Ações por fase

### F-1 — rigor

| Ação | Origem | Gate/DoD |
|---|---|---|
| Acrescentar `[workspace.lints.cargo]` com `unused_dependencies = "deny"`, `unused_workspace_dependencies = "warn"`, `missing_lints_inheritance = "deny"`; manter `cargo machete` só para dev-dependencies | `rust/15:470-473,477-489,493` | derivado `lint.rigor`; cada crate herda lints automaticamente |
| Rodar `build --locked` e `test --locked` também no job `check`; commitar `Cargo.lock` | `rust/15:502`; `rust/01:82` | derivado `msrv.declared`; tarball reprodutível |
| Fixar ordem do job `check`: `fmt` → `clippy -D warnings` → `test --doc` → `test --workspace` → `doc` → `package` | `jsx/07:71-81`; `rust/13:263` | derivado `lint.rigor`; lint antes de teste |
| `.cargo/config.toml` com `global-min-publish-age = "3 days"` no supply-chain | `rust/15:320-349,513` | candidato; registries sem `pubtime` não são protegidas |

### F0/F1 — AST e parser

| Ação | Origem | Gate/DoD |
|---|---|---|
| Representar fases como tipos distintos: `RawTokens → ParsedAst → ValidatedAst`; codegen só consome validada | `rust/SKILL.md:24-26`; `rust/16:185,275` | derivado `ast.exhaustive`; nenhuma AST inválida gerada |
| Triagem "transform primeiro": todo `trybuild` investiga `.ast`, `.rs` e `.stderr` antes de hipótese de runtime; nenhuma regra na ponte | `jsx/14:19`; `jsx/01:3-8` | derivado `diag.span` |
| Caso negativo para `bool`/número em posição de texto (`count && M::X`); positivo é `@if count > 0` | `jsx/02:81` | derivado `context.escape`; erro aponta o token |
| `trybuild` para spread de props (`Componente { ..props }`) e chaves dinâmicas | `jsx/02:124-128`; `jsx/17:41` | derivado `syntax.rejected` |
| `proptest` com semente persistida; fuzz de 10k casos promove `parser.no_panic` | `rust/13:269`; `rust/14:128,447` | candidato → ativo em F1 |
| Testes colocalizados para o parser; API em doc-test; superfície de erro em `tests/ui` | `rust/13:7-10,249-250` | organizacional; sem duplicação de casos |

### F2 — codegen

| Ação | Origem | Gate/DoD |
|---|---|---|
| Golden `children_one.rs` e `children_many.rs`, distinguindo um `Markup` de sequência agregada | `jsx/01:53-54`; `jsx/17:51` | derivado `codegen.golden` |
| Nenhum `fileName`, `lineNumber`, `columnNumber`, `self` ou path absoluto em `.rs`/`.html` normalizados | `jsx/01:33,62,83` | derivado `template.canonical_bytes` |
| Toda regra da ordem canônica com caso negativo: escrita inversa de atributos, `HashMap`, locale, relógio | `jsx/17:78-79` | derivado `order.deterministic` |
| Doc-test AST → tokens → `html_auy::Markup` | `rust/SKILL.md:39`; `rust/13:92` | derivado `emitter.single` |

### F3 — composição e expressividade

| Ação | Origem | Gate/DoD |
|---|---|---|
| Destino de link: usar `Href`/`Fragment`/`MailAddr`/`PhoneNumber` e a regra `blank_target_implies_noopener`; se `LinkIntent` for necessário, ele entra em `html-auy` | `html-moderno/SKILL.md:29`; `html-auy/docs/design/20-fronteira-de-aplicacao.md:183-195` | html-auy é dono; template só projeta. `link.closed` candidato no adaptador |
| Campo e validação nativa: `Field`/`FieldState`/`InputType`/`Autocomplete`/`PatternId` em `html-auy`; `novalidate` e placeholder como rótulo não existem | `web-accessibility/06:158-168`; `web-security-review/13:27-37` | html-auy é dono; `form.native_constraints` candidato lá, `a11y.field` candidato até F8 |
| Mídia: projetar `Img`/`Picture`/`Source`/`SrcSet`/`Sizes`/`Alt`/`Track`/`Transcript`/`Controls`, sem criar tipos na template | `html-moderno/06:100-110`; `html-auy/docs/usage/07-midia.md:25-108` | html-auy é dono; `media.typed` candidato; template só declara `AssetKey` |
| Golden do documento base: doctype, `lang`, charset/viewport, um `h1`, skip link e `main` | `html-moderno/SKILL.md:23-28`; `html-auy/docs/design/06-shell-e-tema.md` | html-auy `Page` é dona; golden da template verifica só a chamada do shell |
| `ui/no_style.rs`: `<style>` e `style=` falham; dimensões viram `WidthPx`/`HeightPx` ou classes | `web-performance/SKILL.md:26`; `css-moderno/13:100-132` | html-auy/css-auy são donos da regra; AST da template só rejeita a string |

### F4 — interatividade

| Ação | Origem | Gate/DoD |
|---|---|---|
| Região viva vazia `aria-live="polite"` emitida no shell **antes** do swap; `FocusRegion` move foco no fragmento | `web-accessibility/05:93-101`; `web-accessibility/03:85,95-104` | `live.region.preexisting` candidato; `focus.preserved` candidato até F8 |
| Cliente mínimo é um único módulo ESM, sem globais, com `applyPartial(root, fragment)` e reporter único de erro | `js/04:12-15`; `js/SKILL.md:26,29` | derivado `template.no_client_state`; erro é subclasse de `Error`, nunca string |
| Proibir `eval`, `new Function`, `innerHTML`, hidratação, `hydrateRoot`, estado de módulo e `Date.now`/`Math.random` no cliente | `jsx/11:13-14,77`; `jsx/17:43,60`; `js/SKILL.md:32-33` | derivado `template.no_client_state`; `client.no_eval` ativo em F5 |
| `ServerFn<In, Out>` valida e autoriza `In` no adaptador; cliente nunca escolhe URL | `jsx/11:16,68-69` | derivado `template.operations.metadata_only` |
| Formatação de data/moeda/locale no root com formatador explícito; cliente só insere valor já formatado | `js/15:201-205` | derivado `template.config.values_only` |

### F5/F6 — assets, CSP, entrega

| Ação | Origem | Gate/DoD |
|---|---|---|
| CSP fechada: `default-src 'none'`, `object-src 'none'`, `base-uri 'none'`, `frame-ancestors 'none'`, `form-action` fechado, `frame-src` só para origens de `ExternalFrame`, `upgrade-insecure-requests` | `web-security-review/SKILL.md:104-118`; `html-moderno/05:37-47` | derivado `template.cache.metadata_only`; `cache.rs::csp_static` |
| Hash dos bundles calculado no build e resolvido no root; nenhum nonce em HTML cacheável | `web-security-review/07:63-79` | derivado `cache.canonical`; ADR de desvio da skill |
| `css.critical` é `Asset::style` de `css-auy`, resolvido no root e emitido por `Page`; não é tipo da template | `web-performance/03:69-90`; `css-auy/docs/design/10-integracoes.md:116-134` | css-auy é dono; `critical.css` candidato até medição e ADR |
| Fechar saída padrão de `JsonForScript<T>`: `data-auy-*` tipado ou asset `.json` versionado; nunca script executável escrito na view | `html-moderno/SKILL.md:30`; `jsx/17:61` | derivado `template.no_raw_html`; ADR resolve a tensão pendente |
| Tipos de prioridade/dimensão/SRI pertencem a `html-auy`: `FetchPriority`, `Loading`, `Decoding`, `SrcSet`, `Integrity`, `CrossOrigin` | `web-performance/15:43-59,87-92`; `html-auy/docs/usage/04-valores-tipados.md:20-24,38` | html-auy é dono; template só passa `AssetKey`; `sri.external` promovido em F6 |
| Headers de segurança (`HSTS`, `nosniff`, `Referrer-Policy`, `Permissions-Policy`, CORP/COOP, cookies `__Host-*`) no adaptador de exemplo, nunca na AST | `web-security-review/SKILL.md:104-118` | nenhum gate no core; `headers.complete` candidato no adaptador |
| Variante dev/debug de bundle não troca silenciosamente em HTML público; ambiente é dimensão resolvida no root | `jsx/01:131-133` | derivado `template.canonical_bytes` |

### F7/F8 — evidência

| Ação | Origem | Gate/DoD |
|---|---|---|
| F7 mede orçamento de bytes, não tempo de parede; LCP/INP/CLS ficam no consumidor (RUM/CrUX p75 mobile) | `web-performance/06:13-15`; `web-performance/07:60-62` | derivado `template.gates.measured`; manual `browser.evidence` |
| `axe`/sniff são sinal candidato; teclado, foco, leitor de tela e contraste composto permanecem `manual`/`pending` | `web-accessibility/11:6-8,110-121` | manual; nenhuma aprovação por gate interno |
| Folha `a11y` e regras `:focus-visible`/`prefers-*`/`forced-colors`/zoom/alvo ≥24 px são de `css-auy`; template não promete pintura | `css-moderno/13:100-132,191-222`; `css-auy/docs/design/05-acessibilidade.md` | css-auy é dono; manual `browser.evidence` no consumidor |

## 3.1 Delegações a crates irmãos

Esta matriz não transforma `template-auy` em dono de domínio já resolvido. Quando uma skill sugerir
novo tipo ou regra, o dono é:

| Domínio | Dono | O que a template faz |
|---|---|---|
| Link, URL, `rel`, `target`, `mailto`, `tel`, âncora | `html-auy` | projeta `Href`/`Fragment`/`MailAddr`/`PhoneNumber` na AST |
| Campo, `autocomplete`, restrição nativa, `pattern`, `label` | `html-auy` | projeta `Field`/`FieldState`/`InputType`/`Autocomplete` |
| Imagem, `picture`, `srcset`, vídeo, áudio, `track`, legenda | `html-auy` | declara `AssetKey` e escolhe posição; não cria tipo de mídia |
| Documento base, skip link, região viva, `id` | `html-auy`/`Page` | garante que a view chama o shell; não reescreve `<html>` |
| Tokens, `@layer`, folha `a11y`, SRI de CSS, CSS crítico | `css-auy` | passa `CssIdent`/`TwClass` ou `AssetKey` |
| Escape, ordem de atributos, semântica | `html-auy` | consome os tipos; nunca reimplementa |

Se alguma dessas crates não tiver o tipo necessário, a mudança começa nela — spec, tipo, validador,
golden e `trybuild` — e só depois `template-auy` ganha uma projeção. Não se cria um tipo paralelo na
template para "destravar" a implementação.

## 4. O que explicitamente não entra

- `protobuf`, `protoc`, `prost`, payload binário ou `.proto` nos três crates; wire SSR é HTML canônico.
- Service worker, manifesto PWA, push, background sync ou fallback offline dentro do núcleo.
- `DOMParser`, `XMLSerializer`, XPath, XSLT, DTD ou entidades externas no core ou em partials.
- Front matter, macros `{{Compat}}`/`{{EmbedLiveSample}}` e page types MDN no projeto: o job `docs` já usa `verify_dossier.py` e `tools/check_links.py`.
- `eval`, `new Function`, `innerHTML`, VDOM, hidratação, ilhas com estado, globais de módulo e parsedores de runtime na ponte.
- Exceções de workspace para limpar CI; `#[expect(..., reason)]` local é a única saída.
- Gate `cwv.*`, `headers.complete`, `critical.css`, `live.region.preexisting` ou `wire.binary_internal` em `verify --strict` sem medição e ADR.

## 5. Critérios de adoção

Uma recomendação desta matriz só vira contrato quando:

1. o diff liga a skill de origem (`skill:linha`) à decisão;
2. o teste negativo existe e falha antes da correção;
3. o golden correspondente muda de forma observável quando a regra é removida;
4. a fase é executada verde duas vezes;
5. o gate está classificado em [`README.md`](README.md) — `derivado`, `candidato`, `ativo` ou `manual`.

## Limites

As skills são corpus de referência, não norma. Nenhuma delas foi executada contra um protótipo de
`template-auy`; não há código, benchmark, navegador ou medição de campo nesta rodada.
