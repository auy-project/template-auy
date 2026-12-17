---
id: template-auy
token: view
name: Composição SSR compilada
owner: st-all-one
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
    - view!
    - View
    - Partial
    - PartialId
    - Operation
    - ServerFn
    - ConfirmationRequest
    - ConfirmationResult
    - AgentStreamEvent
    - Swap
    - CachePlan
    - AssetKey
    - AssetPlan
    - SeoData
    - ExternalFrame
    - TrustedMarkup
    - JsonForScript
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
    test: tests/ui/api_removed.rs
  - id: template.semantic_base
    rule: "Toda projeção de significado deriva de SemanticNode; html_auy::Markup é o único emissor de bytes."
    test: tests/semantic_exhaustive.rs
  - id: template.compile_time
    rule: "Sintaxe, elemento, atributo, posição de escape e tipo de valor são decididos antes de cargo run; não há render(template, context)."
    test: tests/ui/template_type_error.rs
  - id: template.no_client_state
    rule: "Sem VDOM, hidratação, ilhas com estado serializado ou avaliação de expressão no navegador; partial é projeção da mesma AST."
    test: tests/boundary_imports.rs
  - id: template.assets.declared
    rule: "A view declara `@asset(chave, head|body_end);` na raiz; chave é literal validada por AssetKey; URL, hash, SRI e prioridade são resolvidos no composition root; conflito de posição falha e ausência falha com asset.missing."
    test: tests/assets.rs, tests/asset_ui.rs
  - id: template.canonical_bytes
    rule: "Mesma entrada produz mesmos bytes; o adaptador deriva ETag de sha256 dos bytes canônicos; minificação por request não existe."
    test: tests/canonical.rs
  - id: template.operations.metadata_only
    rule: "Operation, Path, Permission e PartialId são metadados; Request, Response, Session, Principal e Router não entram na view."
    test: tests/ui/request_in_view.rs
  - id: template.fragment.equivalent
    rule: "Documento e fragmento saem da mesma AST; POST mutante usa 303 por padrão; nenhuma segunda engine no partial."
    test: tests/partial.rs::dom_equivalence
  - id: template.third_party.isolated
    rule: "Terceiro é dado hostil: ExternalFrame com sandbox mínimo é o default; TrustedMarkup exige renderer registrado, política nomeada e dono."
    test: tests/third_party.rs
  - id: template.config.values_only
    rule: "Preset, locale, tema, preferências e widgets são valores resolvidos antes da primeira pintura; configuração não muda estrutura compilada nem API."
    test: tests/config.rs
  - id: template.cache.metadata_only
    rule: "CachePlan, CSP e ETag são metadados; o adaptador publica headers. CspPlan::self_only é o default sem nonce; nonce é decisão explícita do adaptador, nunca de HTML cacheável."
    test: tests/cache.rs
  - id: template.gates.measured
    rule: "Nenhum gate específico entra em verify sem sinal observável, linha de base, erro acionável, população, ADR ligada ao diff e teste de remoção."
    test: docs/implementation/00-rigor-e-gates.md
  - id: template.import_tool
    rule: "O importador de legado é ferramenta não publicável: a saída é Markup tipado, o parser de terceiro não entra no núcleo e todo descarte é reportado."
    test: crates/template-auy-import/tests/import.rs
---

# Composição SSR compilada

> **Estado:** protótipo executável; nenhum crate publicado. O sinal do módulo é
> `repo verify module=template-auy --strict` (CLI em `repo`). Evidência de navegador,
> leitor de tela e contraste composto segue `manual`/`pending`. A sequência está em
> [`docs/implementation/`](docs/implementation/README.md); este arquivo é a fonte de verdade do
> contrato. `docs/design/20` consolida o histórico e `21` é o panorama.

## A frase de forma

`template-auy` transforma uma descrição declarativa em uma expressão Rust tipada, valida-a em
compilação e entrega `html_auy::Markup` mais metadados determinísticos ao adaptador HTTP. O
template é código-fonte, não dado de runtime; o produto é um artefato, não uma árvore mutável.

```text
middleware/roteador decide → view!/AST renderiza → adaptador publica
```

## Formas de autoria suportadas

A meta é expressividade sem segunda verdade: a sintaxe cobre o que uma página SSR real precisa
escrever, mas não decide autoridade, escape, URL, arquivo nem efeito.

| Forma | Exemplo | Contrato |
|---|---|---|
| Elemento conhecido | `article { h1 { M::Title } }` | nome literal validado pela spec de `html-auy` |
| Atributo calculado | `href=(Href::internal(path))` | tipo escolhe o escape; ordem canônica |
| Atributo enumerado | `method="post"` | literal só quando a spec declara o enum |
| Texto tipado | `M::Title`, `Text::new(&s)`, `node` | `Msg`, `Text`, `SemanticNode`; `String` crua falha |
| Bloco Rust fechado | `@if cond { … } @else { … }`, `@for x in xs { … }`, `@match v { … }` | só valores tipados; sem I/O, relógio, id, caminho ou aleatoriedade |
| Componente com props | `ArticleCard props(title: M::Title, href: href)` | struct Rust; props explícitas, sem abreviação; descoberta por caminho |
| Componente com filhos | `Panel props(dense: true) { p { M::Body } }` | filhos são `Markup` tipado, nunca `String` |
| Tabela estrutural | `Table::new(caption, head, body)` | `caption` obrigatório; `th` com `scope`; span só com `headers`; `aria-sort` e região rolável tipados |
| Operação | `form(action=(Action::new(Op::Save)))` | `Operation` é metadado; CSRF e autorização ficam no consumidor |
| Partial | `PartialId::Results` + `Swap::Replace` | documento e fragmento saem da mesma AST |
| Terceiro | `ExternalFrame::new(origin)` | iframe estrito por padrão; markup direto só com `TrustedMarkup` registrado |
| JSON em script externo | `JsonForScript::try_graph(&model)` | escapa `<`, `>`, `&` e `'`; nenhum `\|json\|safe` |

Não existem `include`, `extends`, `import` por string, nome de elemento interpolado, spread livre de
atributos, `on*` ou expressão avaliada no cliente. Reutilização é composição Rust.

Exemplo alvo:

```rust
let view = view! {
    article(class=(Class::of(&[CssIdent::Card]))) {
        h1 { M::Title }
        @if let Some(summary) = summary {
            p { Text::new(summary) }
        }
        @for item in items {
            ArticleCard props(title: item.title, href: item.href)
        }
    }
};
```

## Fronteira de autoria

| Responsabilidade | Dono | Não faz |
|---|---|---|
| Identidade, sessão, CSRF, autorização, rota, headers | consumidor/adaptador | entrar na AST como dado de autoridade |
| View model, locale, tema, preferências, `AssetPlan::strict()` | composition root | mudar estrutura compilada por configuração |
| Sintaxe, AST, validadores e codegen | `template-auy` | ler request, arquivo, relógio, ambiente ou rede |
| Bytes e semântica do HTML | `html-auy` | ser reimplementados pela macro |
| CSP, `ETag`, `Vary`, `Cache-Control` finais | adaptador | ser escritos no handler como texto livre |

## Como mudar

- Novo elemento/atributo: muda `spec/elements.toml` de `html-auy`; a macro apenas consome a spec.
- Nova forma de autoria: ADR ligada ao diff, caso `trybuild`, golden e invariant em `invariants`.
- Nova política de CSP/cache: muda `CachePlan`/metadados no root, com ADR e população afetada.
- Novo tipo de link, mídia, campo ou semântica: muda `html-auy` (spec, tipos, validadores e golden);
  a template só projeta o tipo existente na AST. Ver
  [`html-auy/docs/design/20-fronteira-de-aplicacao.md`](https://github.com/st-all-one/html-auy/blob/main/docs/design/20-fronteira-de-aplicacao.md).
- Novo token, regra de cascata ou folha: muda `css-auy`/`spec/css.toml`; a template só passa
  `CssIdent`/`TwClass` ou `AssetKey`. Ver
  [`css-auy/docs/design/10-integracoes.md`](https://github.com/st-all-one/css-auy/blob/main/docs/design/10-integracoes.md).
- Novo gate: preencher a matriz de [`docs/implementation/00-rigor-e-gates.md`](docs/implementation/00-rigor-e-gates.md) antes de entrar em `verify`.
- Novo crate: são três (`macros-core`, `macros`, `template-auy`); release é ferramenta de build fora do workspace.

## Não fazer

- Não reimplementar `html!`, escape, `Page`, `Markup`, `StyleSheet` ou `Composition`.
- Não aceitar `askama`/`maud` como motor padrão: são referências/interop opcional; nenhum adaptador
  reintroduz emissor, parser de runtime ou escape hatch na API pública.
- Não criar `SanitizedHtml` paralelo a `TrustedMarkup`: um único produtor auditado, um único tipo opaco.
- Não pôr nonce por requisição em HTML cacheável; CSP é estática por hash/allowlist.
- Não prometer LCP/INP/CLS, contraste ou resistência a ataque sem medição e evidência anexada.
- Não adicionar gate por preferência: sinal → gate barato → erro acionável → medição → ADR → remoção.
