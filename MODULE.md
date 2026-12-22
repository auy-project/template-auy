---
id: template-auy
token: view
name: Composição SSR compilada
owner: st-all-one
adoption: critical
waivers: []
context:
  token: template-auy.view
summary: Descrição declarativa validada em compilação, saída HTML canônica e metadados determinísticos para o adaptador HTTP.
roles:
  contract:
    - crates/template-auy/src/lib.rs
  use_case:
    - crates/template-auy-macros-core/src/parse.rs
    - crates/template-auy-macros-core/src/validate.rs
    - crates/template-auy-macros-core/src/codegen.rs
  world:
    - crates/template-auy-macros/src/lib.rs
  proof:
    - crates/template-auy/tests
    - crates/template-auy-macros-core/tests
public:
  contracts:
    - Action
    - AgentFragment
    - AgentStreamEvent
    - AlternateLink
    - Asset
    - AssetKey
    - AssetKind
    - AssetManifest
    - AssetManifestError
    - AssetMeta
    - AssetMode
    - AssetOrder
    - AssetPlan
    - AssetPlanError
    - AssetPolicy
    - AssetPosition
    - Assets
    - CacheClass
    - CachePlan
    - CancelAgentEffect
    - compare_bytes
    - compare_dom
    - Component
    - ConfirmAgentEffect
    - confirmation_form
    - ConfirmationDecision
    - ConfirmationId
    - ConfirmationOutcome
    - ConfirmationRequest
    - ConfirmationResult
    - CrossOriginMode
    - CspPlan
    - CspSource
    - CsrfField
    - CsrfToken
    - ExternalFrame
    - ExternalHtml
    - Form
    - html_auy
    - JsonForScript
    - MediaMode
    - Method
    - OpenPlan
    - Operation
    - OperationMeta
    - ParityMode
    - ParityOutcome
    - ParityReport
    - Partial
    - PartialId
    - PartialResponse
    - Path
    - Permission
    - Rendered
    - RenderPolicy
    - RenderRegistry
    - ResolvedAsset
    - ResolvedAssets
    - Sandbox
    - SandboxToken
    - SeoData
    - ServerFn
    - Sha256
    - SiteAssets
    - SriMode
    - StrictPlan
    - SubmitKey
    - Swap
    - TemplatePage
    - TemplatePageError
    - ThirdPartyError
    - Trigger
    - TrustedMarkup
    - UploadMethod
    - VaryKey
    - view
    - View
  events: []
data:
  tables: []
  migrations: []
commands:
  test: cargo test --workspace --all-features
  verify: repo verify module=template-auy --strict
  context: repo ctx module=template-auy
  generate: repo gen --check
read_first:
  - MODULE.md
  - README.md
  - docs/implementation/README.md
  - docs/implementation/00-rigor-e-gates.md
  - docs/design/20-especificacao-consolidada.md
invariants:
  - id: template.no_raw_html
    rule: "Raw, |safe, PreEscaped, From<String> para markup e interpolação de nome não existem; HTML confiável só nasce de produtor registrado."
    test: crates/template-auy-macros/tests/ui/api_removed.rs
    oracle: derived
    counterexample: "From<String> para Markup ou view! { Raw(...) } compila sem erro."
  - id: template.semantic_base
    rule: "Toda projeção de significado deriva de SemanticNode; html_auy::Markup é o único emissor de bytes."
    test: crates/template-auy/tests/semantic_exhaustive.rs
    oracle: derived
    counterexample: "ProjectionKind novo sem projetor ou view que emite bytes fora de html_auy::Markup."
  - id: template.compile_time
    rule: "Sintaxe, elemento, atributo, posição de escape e tipo de valor são decididos antes de cargo run; não há render(template, context)."
    test: crates/template-auy-macros/tests/ui/template_type_error.rs
    oracle: derived
    counterexample: "Tipo errado em atributo compila ou o binário aceita template por caminho em runtime."
  - id: template.view.literal_attr
    rule: "Literal string em view! chega ao html! como literal (href/src validados em compilação); atributos hifenizados são aceitos e o prelude reexporta html_auy."
    test: crates/template-auy/tests/view_ui.rs
    oracle: derived
    counterexample: "href=\"javascript:alert(1)\" compila ou data-file-id=\"42\" falha."
  - id: template.no_client_state
    rule: "Sem VDOM, hidratação, ilhas com estado serializado ou avaliação de expressão no navegador; partial é projeção da mesma AST."
    test: crates/template-auy/tests/client.rs
    oracle: derived
    counterexample: "Cliente mínimo contém eval/new Function/innerHTML ou a view aceita Request/Response/Session."
  - id: template.assets.declared
    rule: "A view declara `@asset(chave, head|body_end);` na raiz; chave é literal validada por AssetKey; URL, hash, SRI e prioridade são resolvidos no composition root; conflito de posição falha e ausência falha com asset.missing."
    test: crates/template-auy/tests/assets.rs
    oracle: derived
    counterexample: "AssetKey inválida ou posição conflitante é aceita, ou asset ausente não falha com asset.missing."
  - id: template.canonical_bytes
    rule: "Mesma entrada produz mesmos bytes; o adaptador deriva ETag de sha256 dos bytes canônicos; minificação por request não existe."
    test: crates/template-auy/tests/canonical.rs
    oracle: derived
    counterexample: "Mesma view produz bytes diferentes ou ETag diverge de sha256 dos bytes canônicos."
  - id: template.operations.metadata_only
    rule: "Operation, Path, Permission e PartialId são metadados; Request, Response, Session, Principal e Router não entram na view."
    test: crates/template-auy-macros/tests/ui/request_in_view.rs
    oracle: derived
    counterexample: "Request/Response/Session/Principal/Router compila como valor de view."
  - id: template.fragment.equivalent
    rule: "Documento e fragmento saem da mesma AST; POST mutante usa 303 por padrão; nenhuma segunda engine no partial."
    test: crates/template-auy/tests/partial.rs::dom_equivalence
    oracle: derived
    counterexample: "Fragmento de Partial diverge do DOM do documento ou POST mutante não usa 303."
  - id: template.third_party.isolated
    rule: "Terceiro é dado hostil: ExternalFrame com sandbox mínimo é o default; TrustedMarkup exige renderer registrado, política nomeada e dono."
    test: crates/template-auy/tests/third_party.rs
    oracle: derived
    counterexample: "ExternalFrame nasce sem sandbox mínimo ou TrustedMarkup é construível fora do RenderRegistry."
  - id: template.config.values_only
    rule: "Preset, locale, tema, preferências e widgets são valores resolvidos antes da primeira pintura; configuração não muda estrutura compilada nem API."
    test: crates/template-auy/tests/config.rs
    oracle: derived
    counterexample: "Configuração altera a forma compilada da view ou exige #[cfg]/feature na view."
  - id: template.cache.metadata_only
    rule: "CachePlan, CSP e ETag são metadados; o adaptador publica headers. CspPlan::self_only é o default sem nonce; nonce é decisão explícita do adaptador, nunca de HTML cacheável."
    test: crates/template-auy/tests/cache.rs
    oracle: derived
    counterexample: "CspPlan::self_only contém nonce ou view cristaliza Cache-Control/ETag no HTML."
  - id: template.gates.measured
    rule: "Nenhum gate específico entra em verify sem sinal observável, linha de base, erro acionável, população, ADR ligada ao diff e teste de remoção."
    test: tools/verify_self_test.py
    oracle: derived
    counterexample: "Grupo de gates passa sem comando real ou repo verify não detecta gate falho/fora do schema."
  - id: template.import_tool
    rule: "O importador de legado é ferramenta não publicável: a saída é Markup tipado, o parser de terceiro não entra no núcleo e todo descarte é reportado."
    test: crates/template-auy-import/tests/import.rs
    oracle: derived
    counterexample: "Importador gera String crua, aceita javascript: ou omite descarte no relatório."
  - id: template.page_composition
    rule: "TemplatePage compõe regiões View type-state; conflito de região, h1 duplicado no main/região, asset fora do plano estrito ou posição conflitante falha com TemplatePageError; sem h1 no main mantém o do shell; Page é o único emissor."
    test: crates/template-auy/tests/page.rs
    oracle: derived
    counterexample: "TemplatePage aceita header duplicado, asset ausente, posição divergente ou h1 em região; ou emite fora de html_auy::Page."
---

# Composição SSR compilada

> **Estado:** versão 0.5.0; release (tag `v0.5.0`), sem publicar importador nem
> ferramenta de build. Sinal: `repo verify module=template-auy --strict`. Evidência de
> navegador/AT/contraste é `manual`/`pending`. Sequência em
> [`docs/implementation/`](docs/implementation/README.md); este arquivo é o contrato; histórico em
> `docs/design/20` e `21`.

## A frase de forma

`template-auy` transforma descrição declarativa em expressão Rust tipada, validada em compilação,
entregando `html_auy::Markup` e metadados determinísticos ao adaptador HTTP. Template é código-fonte,
não dado de runtime; produto é artefato, não árvore mutável.

```text
middleware/roteador decide → view!/AST renderiza → adaptador publica
```

## Formas de autoria suportadas

A sintaxe cobre SSR real sem decidir autoridade, escape, URL, arquivo nem efeito.

| Forma | Contrato |
|---|---|
| Elemento/atributo conhecido | nome/atributo validados pela spec de `html-auy`; tipo escolhe o escape |
| Texto tipado (`Msg`/`Text`/`SemanticNode`) | `String` crua falha; ordem canônica |
| Bloco Rust (`@if`/`@for`/`@match`) | só valores tipados; sem I/O, relógio, id, path ou aleatoriedade |
| Componente `props(...)` e filhos | props explícitas; filhos são `Markup`, nunca `String` |
| `Table`, `Operation`, `Partial`, `ExternalFrame`, `JsonForScript` | `Table` exige `caption`/`scope`; `Operation` é metadado; partial usa a mesma AST; terceiro é estrito; JSON escapa `<>&'` |

Não existem `include`, `extends`, import por string, nome interpolado, spread livre, `on*` ou
expressão no cliente; reutilização é composição Rust. Exemplo:
`view! { article(class=(Class::new("card"))) { h1 { M::Title } } }`.

## Fronteira de autoria

| Responsabilidade | Dono | Não faz |
|---|---|---|
| Identidade, sessão, CSRF, autorização, rota, headers | consumidor/adaptador | entrar na AST como dado de autoridade |
| View model, locale, tema, preferências, `AssetPlan::strict()` | composition root | mudar estrutura compilada por configuração |
| Sintaxe, AST, validadores e codegen | `template-auy` | ler request, arquivo, relógio, ambiente ou rede |
| Bytes e semântica do HTML | `html-auy` | ser reimplementados pela macro |
| CSP, `ETag`, `Vary`, `Cache-Control` finais | adaptador | ser escritos no handler como texto livre |

## Como mudar

- Novo elemento/atributo: muda `spec/elements.toml` de `html-auy`; a macro consome a spec.
- Nova forma de autoria: ADR ligada ao diff, caso `trybuild`, golden e invariant em `invariants`.
- Nova política de CSP/cache: muda `CachePlan`/metadados no root, com ADR e população afetada.
- Novo tipo de link/mídia/campo/semântica: muda `html-auy`; a template projeta o tipo da AST
  ([fronteira](https://github.com/auy-project/html-auy/blob/main/docs/design/20-fronteira-de-aplicacao.md)).
- Novo token/regra/folha CSS: muda `css-auy`; a template usa `html_auy::Class`/`ClassList` (ADR 0002);
  integração futura exige ADR, feature e golden
  ([integrações](https://github.com/auy-project/css-auy/blob/main/docs/design/10-integracoes.md)).
- Novo gate: preencher a matriz de [`docs/implementation/00-rigor-e-gates.md`](docs/implementation/00-rigor-e-gates.md) antes de entrar em `verify`.
- Novo crate: são três (`macros-core`, `macros`, `template-auy`); release fica fora do workspace.

## Não fazer

- Não reimplementar `html!`, escape, `Page`, `Markup`, `StyleSheet` ou `Composition`.
- Não usar `askama`/`maud` como motor padrão: são interop opcional; nenhum adaptador reintroduz
  emissor, parser de runtime ou escape hatch.
- Não criar `SanitizedHtml` paralelo a `TrustedMarkup`: um produtor auditado, um tipo opaco.
- Não pôr nonce por requisição em HTML cacheável; CSP é estática por hash/allowlist.
- Não minificar em request: `minify_document` vive em `tools/template-auy-release`
  (build, fora do workspace); entrada malformada falha.
- Não prometer LCP/INP/CLS, contraste ou resistência a ataque sem medição e evidência anexada.
- Não adicionar gate por preferência: sinal → gate barato → erro acionável → medição → ADR → remoção.
