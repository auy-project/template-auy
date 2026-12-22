# 11 — Sequência detalhada de implementação
> **Estado:** F-1…F7 implementadas e verificadas; F8 tem o aceite executável coberto por `verify` e mantém evidência humana (navegador/AT/contraste) pendente. A publicação segue a ordem `template-auy-macros-core → template-auy-macros → template-auy`.
> Contrato normativo: [`../../MODULE.md`](../../MODULE.md). Índice de fases:
> [`README.md`](README.md). Auditoria das skills: [`10-skills.md`](10-skills.md).
> Este documento dá a **ordem e o checklist operacional**; `00`–`09` continuam sendo a especificação
> detalhada de cada fase. Em divergência, `MODULE.md` e a especificação da fase prevalecem.

## 1. Escopo e regras

`template-auy` recebe valores já resolvidos e entrega `html_auy::Markup` mais metadados. O caminho
padrão do framework (`Operation + RequestContext + Artifact + Verify`), SQLite/SQLx como persistência
e JSON como wire pública pertencem ao consumidor; a template expõe `Operation`, `Rendered` e
metadados compatíveis, mas não implementa `RequestContext`, `Verify`, sessão, rota, banco ou header
final.

Regras de execução:

1. Uma etapa por vez. A etapa seguinte só começa com a anterior verde **duas vezes seguidas**.
2. Se uma melhoria cabe em `html-auy` ou `css-auy`, ela muda nesses crates: spec/tipo/validador/golden
   em `html-auy`; `spec/css.toml`/`LayerOrder`/golden em `css-auy`. A template só projeta o que já
   existe. Ver [`../design/11-preparacao-sibling-crates.md`](../design/11-preparacao-sibling-crates.md).
3. Gate `derivado` entra com teste; `candidato` só entra em `verify --strict` com sinal observável,
   linha de base, erro acionável, população, ADR ligada ao diff e teste de remoção; `manual` nunca é
   aprovado por gate interno.
4. Toda regressão de contrato atualiza no mesmo diff: `MODULE.md`, decisão em
   [`../design/02-decisoes.md`](../design/02-decisoes.md), especificação da fase e matriz de gates.
5. Toda etapa tem rollback: remover o diff da etapa, regenerar golden de forma explícita e provar que
   a etapa anterior continua verde. Nunca se remove gate para limpar CI.

Verificação comum, executada ao fim de cada etapa do núcleo:

```bash
cargo fmt --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
python3 docs/ref/verify_dossier.py   # pending enquanto _ref/ não for restaurado
python3 tools/check_links.py
```

## 2. Matriz da sequência

| Etapa | Entrada | Produto | Saída verificável | Gate de saída | Especificação |
|---|---|---|---|---|---|
| P0 | contratos atuais dos irmãos | ponte documentada | links e manifests coerentes em três repos | `docs.links` | §3 |
| P1a | P0 verde | `AssetPolicy` + `AssetPlan` em `html-auy` | `strict()` falha com entrada flexível; ordem estável 2× | `asset.plan.strict` candidato | §4.1 |
| P1b | P0 verde | `ExternalFrame` + `TrustedMarkup` registrado | iframe estrito; nenhum `From<String>` | `third_party.port` candidato | §4.2 |
| P1c | gatilho real | hash de CSS, allowlist Tailwind e manifesto | evidência e ADR; nada entra por preferência | `css.sri.derived` candidato | §4.3 |
| F-1 | P0 e P1a verdes | workspace vazio, lints, CI e matriz de gates | quatro comandos verdes 2× | `lint.rigor`, `msrv.declared` | [`00-rigor-e-gates.md`](00-rigor-e-gates.md) |
| F0 | F-1 verde | `template-ast/1` e validadores puros | golden de AST estável 2× | `ast.exhaustive`, `context.escape` | [`01-nucleo-ast.md`](01-nucleo-ast.md) |
| F1 | F0 verde | parser e ponte `view!` com span | um `trybuild` por código; fuzz 10k | `diag.span`, `parser.no_panic` | [`02-parser-e-diagnostico.md`](02-parser-e-diagnostico.md) |
| F2 | F1 + P1a verdes | gerador → `html_auy::Markup` | AST, código e bytes idênticos 2× | `template.canonical_bytes` | [`03-codegen-e-canonical.md`](03-codegen-e-canonical.md) |
| F3 | F2 verde | componentes, slots, campos, config por valores | caso de uso de aceite compila; golden estável | `template.semantic_base` | [`04-composicao-ssr.md`](04-composicao-ssr.md) |
| F4 | F3 verde | `Operation`, `ServerFn`, partial e swap | documento e fragmento equivalentes por DOM | `template.fragment.equivalent` | [`05-interatividade-e-partials.md`](05-interatividade-e-partials.md) |
| F5 | F4 + P1a + P1b verdes | `AssetPlan::strict()`, terceiros isolados | Clientes e SRI versionados; `client.no_eval` ativo | `template.assets.declared` | [`06-assets-e-terceiros.md`](06-assets-e-terceiros.md) |
| F6 | F5 verde | `Rendered`, `CachePlan`, adaptador de exemplo | ETag/304 estáveis; headers fora da view | `template.cache.metadata_only` | [`07-adaptador-e-entrega.md`](07-adaptador-e-entrega.md) |
| F7 | F6 verde | release tool, manifesto, `parity` | manifesto byte-idêntico 2× | `build.deterministic` | [`08-release-e-paridade.md`](08-release-e-paridade.md) |
| F8 | F7 verde | aceite do protótipo | verificação dupla + evidência humana explícita | `repo verify module=template-auy --strict` | [`09-aceite.md`](09-aceite.md) |

P0/P1 não são crates novos nem fases do módulo: são mudanças prévias nos crates irmãos. F-1…F8 são
as fases de `template-auy`.

## 3. P0 — Registro da fronteira (concluído)

### Entrada

Tipos existentes em `html-auy` e `css-auy` e as decisões já tomadas em
[`../design/20-especificacao-consolidada.md`](../design/20-especificacao-consolidada.md),
[`../design/21-panorama-final.md`](../design/21-panorama-final.md) e
[`../design/22-reflexoes-de-composicao.md`](../design/22-reflexoes-de-composicao.md).

### Passos executados

1. Registrar em `html-auy` que links, campos, mídia, documento e Tiptap pertencem ao crate:
   [`html-auy/docs/design/20-fronteira-de-aplicacao.md`](https://github.com/auy-project/html-auy/blob/main/docs/design/20-fronteira-de-aplicacao.md) §7.
2. Registrar em `css-auy` que CSS crítico, folha `a11y`, `prefers-*`, `forced-colors` e SRI de CSS
   pertencem ao crate:
   [`css-auy/docs/design/10-integracoes.md`](https://github.com/auy-project/css-auy/blob/main/docs/design/10-integracoes.md) §6.1.
3. Atualizar os dois `MODULE.md` com a regra “novo tipo muda no dono, template só projeta”.
4. Atualizar `template-auy/MODULE.md`, `docs/implementation/10-skills.md` e o plano de fases para
   apontar aos donos corretos.

### Saída

Ponte documentada nos três repositórios; nenhum tipo paralelo criado na template.

### Verificação

```bash
(cd template-auy && python3 tools/check_links.py)
(cd html-auy && python3 tools/check_links.py)
(cd css-auy && python3 tools/check_links.py)
```

Resultado observado: template 114 links/0 quebrados; html 554/0; css “links ok”.

### Rollback

Reverter os diffs documentais e reabrir a decisão de fronteira. Isso invalida P1 e F3/F5; não é uma
saída aceitável sem ADR.

## 4. P1 — Extensões mínimas nos crates irmãos

### 4.1 P1a — Contrato de assets

**Entrada:** P0 verde. **Bloqueia:** F2 e F5.

1. Em `html-auy`, acrescentar `AssetPolicy` com campos fechados usados por F5: `sri`, `crossorigin`,
   `priority`, `media` e `order`. Cada política tem nome, dono e erro estruturado. `same_origin` e
   `immutable` são derivados pelo resolvedor, não `bool` solto.
2. Em `html-auy`, acrescentar `AssetPlan` com `insert_strict`, `insert_policy`, `merge` e `resolve`.
   `strict()` falha se qualquer entrada for `policy`/`dynamic`; `trybuild` cobre o caso negativo.
3. Manter `Asset` e `Assets` como estão: `Asset::style(&'static str)` valida caminho, externo exige
   SRI + CORS, `Assets::insert/extend` deduplica preservando a ordem. Não genericar `Asset` em v1.
4. Em `css-auy`, corrigir exemplos para `html_auy::Asset::style`: o crate não reexporta `Asset` e não
   ganha dependência normal nova. Verificar o golden de `LayerOrder` com `a11y` depois das camadas
   estéticas.
5. Registrar `asset.plan.strict` como candidato; promover a ativo em F5 com teste de remoção.

**Verificação:**

```bash
(cd html-auy && cargo test --workspace --all-features)
(cd css-auy && cargo test --workspace --all-features)
```

**Saída:** dois planos com o mesmo conjunto produzem a mesma ordem; `strict()` rejeita política;
nenhum nonce, relógio, sessão ou `HashMap` entra no plano.

**Estado observado (2026-12-15):** implementado em `html-auy` com ADR 0018, 14 testes comportamentais,
`trybuild` negativo para `strict()` em plano aberto e ordem `(order, key)` independente da inserção.
`./repo verify module=html-auy --strict` ficou verde duas vezes. Em `css-auy`, os exemplos passaram a
usar `html_auy::Asset::style`, o golden de `LayerOrder` foi verificado e
`./run.sh verify module=css-auy --strict` ficou verde duas vezes. `asset.plan.strict` permanece
candidato até F5.

**Rollback:** remover `AssetPolicy`/`AssetPlan`; `Asset`/`Assets` permanecem. Reverter o gate
`asset.plan.strict` para não classificado.

### 4.2 P1b — Porta de terceiros

**Entrada:** P0 verde. **Bloqueia:** F5.

1. Em `html-auy`, acrescentar `ExternalFrame` com `sandbox` mínimo, `title` obrigatório,
   `referrerpolicy=no-referrer`, altura reservada e dimensões tipadas. Nunca combinar
   `allow-scripts` com `allow-same-origin`.
2. Em `html-auy`, acrescentar um único tipo opaco `TrustedMarkup`. Construtor privado; produtor é
   renderer registrado no composition root; `RenderPolicy` tem nome, dono, allowlist versionada e
   gatilho de reavaliação. `From<String>`, `Raw`, `|safe` e `PreEscaped` não existem.
3. Anexar ADR de ameaça ao diff que registra o renderer.
4. Registrar `third_party.port` como candidato; promover a ativo em F5.

**Verificação:** golden do iframe, `trybuild` de `From<String>` e `Raw`, ADR anexada.

**Saída:** terceiro entra por iframe estrito por padrão; markup direto só com política nomeada.

**Estado observado (2026-12-15):** implementado em `html-auy` com ADR 0019, 10 testes
comportamentais, `Sandbox` fechado e dois `trybuild` negativos (`From<String>` e construtor direto).
`./repo verify module=html-auy --strict` ficou verde duas vezes. `third_party.port` permanece
candidato até F5.

**Rollback:** remover o produtor registrado e o tipo; manter `ExternalFrame` como porta padrão.

### 4.3 P1c — Extensões condicionais

| ID | Extensão | Gatilho | Onde entra |
|---|---|---|---|
| C2 | derivar `sha384` de CSS canônico | perfil de release com folha versionada | F7, com `css.sri.derived` candidato |
| C4 | `tw_policy` com allowlist gerada | classe derivada de dados precisar de política real | F3/F5, com ADR; `tw!` continua literal |
| C5 | manifesto compartilhado CSS/Tailwind/html | build com duas saídas precisando de ordem e hash idênticos | F7 |

Nenhuma dessas extensões abre sem sinal observado. `tw!`, `LayerOrder` e `StyleSheet` já existem e
não são reimplementados na template.

**Estado observado:** P1c não abriu nenhuma extensão; nenhum dos gatilhos de C2/C4/C5 foi medido.


## 5. Fases do núcleo

### F-1 — Rigor de compilação

**Entrada:** P0 e P1a verdes. **Produto:** workspace vazio com lints, CI e matriz de gates.

1. Criar `[workspace]` com três crates e `resolver = "3"`.
2. Fixar pin `1.100`, MSRV `1.92`, `rustfmt.toml`, `deny.toml`, `clippy.toml` e CI com `check`,
   `msrv`, `supply-chain`, `miri`, `fuzz`, `docs`.
3. Fazer cada crate repetir `[lints] workspace = true`; exceção só com `#[expect(..., reason)]` local.
4. Copiar a matriz de gates para [`README.md`](README.md) com status explícito.
5. Rodar os quatro comandos de verificação duas vezes.

**Saída/gate:** `lint.rigor`, `msrv.declared`, `supply.chain` e `template.gates.measured` ativos.

**Estado observado (2026-12-15):** workspace com três crates vazios criado com pin `1.100`, MSRV
`1.92`, lints de workspace, `deny.toml`, `rustfmt.toml`, `clippy.toml` e CI. `fmt`, `clippy -D
warnings`, `cargo test --workspace --all-features`, `cargo deny check`, `cargo audit`, docs, MSRV
`1.92` e `cargo package` dos três crates ficaram verdes duas vezes. O dossiê segue `pending` porque
o corpus `_ref/` não resolve todas as citações.

**Rollback:** remover o commit do workspace; nenhuma regra de domínio depende dele.

### F0 — Núcleo AST

**Entrada:** F-1 verde. **Produto:** `template-ast/1`, validadores puros e três projetores.

1. Definir nós fechados: `literal`, `element`, `attr`, `expr`, `block`, `component`, `slot`,
   `fragment`, `operation` e `asset`.
2. Codificar a matriz `ExprTy × Position`; nenhum campo `String` livre entra na AST.
3. Rodar validadores em ordem fixa: `schema.valid`, `schema.version`, `element.known`,
   `attribute.known`, `children.valid`, `context.escape`, `effect.absent`,
   `determinism.injected`, `ast.exhaustive`.
4. Congelar golden de AST, exaustividade, ordem de validadores e matriz de escape.
5. Manter `parser.no_panic` como candidato até F1.

**Saída/gate:** AST imutável, versionada e sem I/O; `ast.exhaustive` e `context.escape` ativos.

**Estado observado (2026-12-15):** núcleo entregue com AST de 10 `kind`, validadores na ordem
fixa, matriz de escape, detecção de efeito, walker único e projetores `golden`/`diag`. Testes de
golden, exaustividade, ordem, escape e efeito verdes 2×; clippy, docs e MSRV 1.92 verdes.
`parser.no_panic` segue candidato até F1.

**Rollback:** remover o módulo `ast`/`validate`; F1 não pode começar sem ele.

### F1 — Parser e diagnóstico

**Entrada:** F0 verde. **Produto:** `view!` que converte tokens em `template-ast/1` com span.

1. Congelar a gramática: elemento, void, `attr=(expr)`, enum literal, texto tipado, `@if`/`@else`,
   `@for`, `@match`, componente com props/filhos, `slot(nome)` e `Partial(...)`.
2. Manter toda regra em `macros-core`; a ponte só faz `parse → validate → diag|codegen`.
3. Criar um `trybuild` por código de erro, com `code`, `message`, `reproduce`, `hint?` e span.
4. Acumular erros em ordem de travessia, no máximo 8; `template.parse` e `ast.version` são fatais.
5. Rodar 20 snippets positivos, fuzz de 10k casos e promover `parser.no_panic` a ativo.

**Saída/gate:** `diag.span`, `diag.accumulated` e `syntax.rejected` ativos; nenhuma regra na ponte.

**Estado observado (2026-12-15):** parser puro e ponte `view!` implementados; 8 casos `trybuild`
negativos congelados; erros acumulam até 8 e o span volta ao token do autor por `SpanTable`; efeito
aninhado em chamadas é detectado. Fuzz de 10k não executado: `parser.no_panic` segue candidato.

**Rollback:** remover a ponte e os `trybuild`; o núcleo de F0 permanece verde.

### F2 — Codegen e saída canônica

**Entrada:** F1 e P1a verdes. **Produto:** gerador que emite `html_auy::Markup` e metadados.

1. Implementar `CodegenProjector` como terceiro consumidor de `walk()`.
2. Aplicar ordem canônica: atributos pela spec, classes deduplicadas, assets pelo `AssetPlan`, slots
   pela declaração do shell, `@for` pelo iterador, nomes sintéticos por contador e hash em minúsculo.
3. Gerar quatro artefatos por caso: `.ast`, `.rs`, `.html` e `.meta`; regeneração explícita.
4. Provar byte igualdade e `ETag sha256` estável em duas execuções.
5. Manter `cache.canonical` e `response.canonical` como candidatos.

**Saída/gate:** `template.canonical_bytes`, `codegen.golden`, `order.deterministic` e `emitter.single`
ativos; nenhum `fmt::Write`, `write!` de HTML ou segundo emissor.

**Estado observado (2026-12-15):** `CodegenProjector` emite `html!` balanceado com `Group`,
metadados de operação/asset/slot e ordem canônica; `View` público compõe o resultado.
`tests/canonical.rs` cobre 15 fragmentos, ETag `sha256` e ordem independente da escrita; workspace,
clippy, MSRV e `trybuild` verdes. Golden de AST/código `.ast/.rs/.meta` ainda é inline nos testes;
não há sidecars versionados por caso.

**Rollback:** remover `codegen.rs` e os golden de código/bytes; AST e parser permanecem.

### F3 — Composição SSR

**Entrada:** F2 verde. **Produto:** páginas reais com componentes, slots, campos e config por valores.

1. Projetar apenas tipos de `html-auy`: `Href`, `Fragment`, `MailAddr`, `PhoneNumber`, `Field`,
   `FieldState`, `InputType`, `Autocomplete`, `Img`, `Picture`, `Source`, `SrcSet`, `Alt`,
   `Track`, `Transcript`, `FocusRegion`.
2. Manter `Page` como dona de doctype, `lang`, charset/viewport, skip link, `main` e região viva.
3. Aceitar `PageMeta`/`SeoInput` com fallback de `SeoDefaults`; `config_version` entra na chave de
   cache por dimensão fechada.
4. Registrar `BlockId`/`BlockSpec` e `Block::RichText` como escolha de blocos compilados; Tiptap
   `getJSON()` fica no adaptador do consumidor.
5. Rejeitar `<style>`, `style=`, `<html>` na view, slot com nome calculado e `a11y.*` paralelo.

**Saída/gate:** `template.semantic_base`, `template.no_raw_html`, `template.config.values_only`,
`composition.shell_only` e `slot.empty_no_wrapper` ativos.

**Estado observado (2026-12-15):** `Component` projeta componente como struct tipada com filhos
`Markup`; `ViewConfig` carrega só valores; `slot` vazio não emite wrapper; prelude reexporta
`Field`, `FieldState`, `InputType`, `Autocomplete`, `Label`, `Lang`, mídia e semântica de
`html-auy`. `composition`, `config`, `view` e `canonical` verdes; workspace, clippy e MSRV 1.92
verdes. `a11y.field` e `seo.graph` seguem candidatos.

**Rollback:** remover os módulos de composição/config; os golden de F2 continuam válidos.

### F4 — Interatividade e partials

**Entrada:** F3 verde. **Produto:** formulário nativo, `Operation`, `ServerFn` e partial nomeado.

1. Registrar conjuntos fechados: `Operation`, `Path`, `Permission`, `PartialId`, `Swap` e `Trigger`.
2. Gerar `Action` sem URL livre; CSRF é argumento do adaptador, não string solta na AST.
3. Emitir documento e fragmento pelo mesmo `walk()`; `POST` responde `303` por padrão.
4. Definir `auy-mini.js` como asset externo único: intercepta submit, aplica `Swap`, move foco e
   atualiza região viva; sem `eval`, `new Function`, `innerHTML`, estado de módulo ou escolha de URL.
5. Emitir região viva vazia no shell antes do swap.

**Saída/gate:** `template.fragment.equivalent`, `template.operations.metadata_only`,
`template.no_client_state`, `form.method_closed`, `path.registered`, `swap.closed` e
`partial.registered` ativos.

**Estado observado (2026-12-15):** `Operation`/`Path`/`Permission`/`ServerFn` tipados, `Action`
como metadado, `PartialId`/`Trigger` fechados e `PartialResponse` reutilizando
`html_auy::{Partial, Swap}` com foco e região viva. `Form`/`Method`/`CsrfToken` são os do
`html-auy`; `assets/auy-mini.js` usa `DOMParser` + `replaceChildren` e não contém
`eval`/`new Function`/`innerHTML`/`hx-on`/`js:`. Testes de interação, partial, formulário e
varredura do cliente verdes; workspace, clippy e MSRV verdes. UI negativos de `Request`/swap
seguem pendentes.

**Rollback:** remover `interaction.rs`/`partial.rs` e o cliente; F3 permanece.

### F5 — Assets e terceiros

**Entrada:** F4, P1a e P1b verdes. **Produto:** `AssetPlan::strict()`, `ExternalFrame` e tipo único
de markup confiável.

1. Declarar `AssetKey` e `ScriptRef(AssetKey, Load, Position)` na AST; `Load ∈ {Module, Defer}` e
   `Position ∈ {head, body_end}`.
2. Resolver no composition root contra manifesto fechado: URL versionada, ordem, SRI, `crossorigin`,
   `FetchPriority` e `Loading`. Nenhum `latest`, CDN flutuante ou dado de request.
3. Usar `SiteAssets::page(extra)` para união determinística de globais + página; remover asset comum
   exige política nomeada e ADR.
4. Escolher a saída padrão de `JsonForScript<T>`: `data-auy-*` tipado ou asset `.json` versionado;
   nunca `<script>` executável escrito na view.
5. Emitir `ExternalFrame` por padrão; `TrustedMarkup` só pelo renderer registrado com ADR de ameaça.
6. Promover `client.no_eval`, `asset.missing`, `asset.live`, `sri.external` e `third_party.port` a
   pelo menos quando houver evidência do asset versionado.

**Saída/gate:** `template.assets.declared` e `template.third_party.isolated` ativos; CSP estática sem
nonce em HTML cacheável.

**Estado observado (2026-12-15):** `AssetManifest`/`SiteAssets` projetam `html_auy::AssetPlan`
sem duplicar `Asset`/`Assets`; `ExternalFrame`, `TrustedMarkup`, `RenderPolicy`,
`RenderRegistry`, `Sandbox` e `ThirdPartyError` são reexportados do `html-auy`. Testes cobrem
dedupe, ordem canônica, chave ausente/conflito, iframe estrito, sandbox conflitante e produtor
único. `JsonForScript` não foi implementado; o caminho segue `data-auy-*`/asset JSON e nunca
script executável na view.

**Rollback:** remover resolvedor e registro de renderer; manter P1a/P1b nos irmãos.

### F6 — Adaptador e entrega

**Entrada:** F5 verde. **Produto:** `Rendered` + `CachePlan` aplicados por adaptador de exemplo.

1. Definir `CacheClass ∈ {Public, Private, PartialGet, Mutation, NoStore}`.
2. Derivar `ETag sha256`, `Vary` por dimensões fechadas, `304` estável e `immutable` para asset
   versionado.
3. Manter `Request`, `Response`, `HeaderMap`, `IntoResponse`, `Session` e `Principal` fora da API da
   crate.
4. Emitir `SeoData` determinístico: canonical/hreflang ordenados e `@graph` versionado.
5. Promover `cache.canonical`, `cache.partial` e `sri.external` com evidência; manter foco e
   `a11y.field` como candidatos até F8.

**Saída/gate:** `template.cache.metadata_only` e `cache.canonical` ativos; nenhum header escrito na
view.

**Estado observado (2026-12-16):** `CachePlan`/`CacheClass`/`VaryKey`/`CspPlan`/`Sha256` e
`Rendered`/`SeoData` implementados; adaptador de exemplo deriva `304`, `Cache-Control`, `Vary` e
CSP sem tipos HTTP na crate. `seo.graph` determinístico; `focus.preserved`/`a11y.field` seguem
manuais.

**Rollback:** remover o adaptador de exemplo e `cache.rs`; `Rendered` volta a ser só dado interno.

### F7 — Release e paridade

**Entrada:** F6 verde. **Produto:** ferramenta de build fora do workspace e manifesto determinístico.

1. Criar `tools/template-auy-release/` sem `token`, sem entrada em `[workspace]` e sem dependência
   das três crates.
2. Gerar manifesto com ordem, URL versionada, hash e SRI; sem timestamp, caminho absoluto, id
   aleatório ou `latest`.
3. Adicionar perfis `canonical` (default), `minified` (opcional e medido) e `compressed`; ofuscação
   não existe.
4. Implementar `parity` por rota com fixtures congeladas; `parity.dom` por ADR quando bytes legados
   não forem estáveis.
5. Medir orçamento de bytes, não tempo de parede; LCP/INP/CLS continuam no consumidor.
6. Ativar `css.sri.derived` e `build.deterministic` quando P1c tiver gatilho.

**Saída/gate:** `build.deterministic`, `response.canonical` e `no.obfuscation` ativos; `parity.*`
permanece por rota.

**Estado observado (2026-12-16):** ferramenta `tools/template-auy-release` fora do workspace
gera manifesto ordenado e gzip determinístico; paridade de bytes é automática e a de DOM é
`Manual` no contrato. `minify_document` foi implementado na ferramenta com golden e preservação
de `script`/`style`/`pre`/`textarea`; o perfil `minified` ainda não foi produzido nem medido e
`minify.measured` segue candidato.

**Rollback:** remover a ferramenta e o manifesto gerado; os golden canônicos permanecem.

### F8 — Aceite

**Entrada:** F7 verde. **Produto:** decisão documentada de viabilidade do protótipo.

1. Rodar os 12 critérios de [`09-aceite.md`](09-aceite.md), incluindo verificação dupla.
2. Executar teste de remoção de cada gate ativo em branch descartável.
3. Rebaixar a candidato todo gate cuja remoção não muda diff, erro, custo ou uso.
4. Registrar `browser.evidence`, foco, teclado, leitor de tela e contraste composto como
   `manual`/`pending` até evidência real.
5. Atualizar `MODULE.md` com o estado implementado e publicar a versão vigente (`0.5.0`) apenas se os critérios
   1–11 estiverem verdes.

**Saída/gate:** `repo verify module=template-auy --strict` verde duas vezes; nenhuma promessa manual
aprovada por gate interno.

**Estado observado (2026-12-22, versão 0.5.0):** `./repo verify module=template-auy --strict`
verde 2×, cobrindo workspace, clippy, docs, links, exemplos, ferramenta de release, `cargo deny`,
`cargo machete` e pacote. A composição tipada `TemplatePage`/`TemplatePageError` (ADR 0005), o
`minify_document` da ferramenta de build, o upload multipart com `UploadMethod`/`Accept::ALL` e
`CacheClass::NoStore` (ADR 0006), a autenticação de campo tipada, `status_id` e os reexports do
prelude com `html-auy 0.4.0` (ADR 0007) foram incluídos; o perfil `minified` ainda não foi produzido nem
medido. O núcleo empacota; a ordem de publicação `template-auy-macros-core →
template-auy-macros → template-auy` é exercitada pelo workflow de release com
`--dry-run`/`--locked`. O CLI `repo` existe e emite `gate-report/1`. O dossiê de referência depende
do corpus externo `_ref/` (não versionado) e não é gate do módulo; evidência de
navegador/AT/contraste composto permanece humana.

**Rollback:** não publicar; reabrir a fase que falhou com ADR ligada ao diff.

## 6. Checklist final de alinhamento

- [ ] Nenhum tipo de `html-auy`/`css-auy` foi duplicado em `template-auy`.
- [ ] `docs/design/11-preparacao-sibling-crates.md` reflete o estado real dos irmãos.
- [ ] `docs/implementation/README.md` aponta para esta sequência como ordem executável.
- [ ] Cada gate ativo tem sinal, erro acionável, ADR, população e teste de remoção.
- [ ] `MODULE.md`, decisão e especificação da fase foram atualizados no mesmo diff de cada mudança.
- [ ] `check_links.py` e `verify_dossier.py` foram executados; `pending` não virou aprovação.

## 7. Matriz única de gates

As tabelas por fase continuam com a condição de falha e o teste de remoção; esta matriz é o índice
de status. `derivado` entra com teste; `candidato` entra em `verify --strict` só com ADR, medição e
teste de remoção; `manual` nunca é aprovado por gate interno.

| Fase | Gates | Status hoje | Promoção/evidência |
|---|---|---|---|
| P1 | `asset.plan.strict`, `third_party.port`, `css.sri.derived`, `tw.allowlist` | candidato | F2/F5/F7 com golden do irmão |
| F-1 | `lint.rigor`, `msrv.declared`, `supply.chain`, `template.gates.measured` | derivado | ativo em F-1 |
| F0 | `schema.valid`, `schema.version`, `ast.exhaustive`, `context.escape`, `effect.absent`, `determinism.injected`, `diag.structured` | derivado | ativo em F0 |
| F1 | `template.parse`, `diag.span`, `diag.accumulated`, `syntax.rejected`, `parser.no_panic` | derivado/candidato | `parser.no_panic` ativo com fuzz 10k |
| F2 | `template.canonical_bytes`, `codegen.golden`, `order.deterministic`, `emitter.single` | derivado | ativo em F2; `cache.canonical` e `response.canonical` seguem candidatos |
| F3 | `template.semantic_base`, `template.no_raw_html`, `template.config.values_only`, `composition.shell_only`, `slot.empty_no_wrapper` | derivado | ativo em F3; `link.closed`, `attr.allowlisted`, `media.typed`, `calc.pure`, `format.resolved` permanecem candidatos até evidência |
| F4 | `template.fragment.equivalent`, `template.operations.metadata_only`, `template.no_client_state`, `form.method_closed`, `path.registered`, `swap.closed`, `partial.registered` | derivado | ativo em F4; `client.no_eval` promovido em F5 |
| F5 | `template.assets.declared`, `asset.missing`, `asset.live`, `template.third_party.isolated` | derivado | ativo em F5; `sri.external`/`cache.asset` em F6 |
| F6 | `template.cache.metadata_only`, `cache.canonical`, `cache.partial`, `sri.external`, `cache.asset`, `seo.graph` | candidato → ativo | promovidos em F6 com golden/headers; `focus.preserved` e `a11y.field` seguem para F8 |
| F7 | `build.deterministic`, `response.canonical`, `no.obfuscation`, `parity.dom`, `parity.bytes`, `minify.measured`, `css.sri.derived` | derivado/candidato | `build.deterministic`/`response.canonical`/`no.obfuscation` ativos; `parity.*` por ADR de rota; `minify.measured` só se perfil produzido |
| F8 | `template.gates.measured`, `manifest.identity`, `adr.linked`, `pkg.check` | ativo | aceite executável via `repo verify --strict`; evidência de navegador/AT/contraste permanece manual do consumidor |

## 8. Pendências com dono

| Pendência | Dono | Critério de fechamento |
|---|---|---|
| CLI `repo verify module=template-auy --strict` | ferramenta `repo` | concluído: comando existe, emite `gate-report/1` e roda 2×; fallback `cargo test --workspace --all-features` + `repo gen --check` |
| Restauração de `_ref/` | consumidor do verificador | corpus conforme [`../ref/CORPUS.md`](../ref/CORPUS.md); sem ele `verify_dossier.py` fica `pending` |
| `JsonForScript<T>` | F5 | resolvido: dado tipado/asset versionado; nenhum script executável na view |
| Whitespace canônico | F0/F1/F2 | regra pura e golden de `<pre>`/`<textarea>` com caso negativo |
| `focus.preserved`, `a11y.field`, `browser.evidence` | consumidor/adaptador | evidência de teclado, foco, leitor de tela e contraste composto; nunca aprovado internamente |
| Candidatos de [`10-skills.md`](10-skills.md) | fase dona | ADR, medição e teste de remoção, ou descarte documentado por falta de sinal |
| Rollback de golden/manifesto | fase que gerou | revert do diff e regeneração explícita; nunca regeneração automática para esconder mudança |
| Extensões P1c | `html-auy`/`css-auy`/release | gatilho observado e ADR; nenhuma abertura por preferência |

## Limites

- Nada aqui foi compilado ou medido nesta rodada; é plano, não evidência de produto.
- `auy gen`, `auy verify`, `mcp-auy` e runner de evals são alvos fora deste módulo.
- Correção de domínio, acessibilidade real, resistência a ataque e desempenho de campo continuam sob
  verificação humana.
