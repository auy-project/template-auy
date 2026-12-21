# Uso — template-auy

`template-auy` compila uma descrição declarativa de página SSR em uma expressão Rust tipada e
produz `html_auy::Markup` mais metadados determinísticos para o adaptador HTTP. O template é
código-fonte, não dado de runtime; não existe `render(template, context)`.

## Superfície mínima

```rust
use template_auy::prelude::*;

fn card(title: &str, href: Href<'static>) -> View {
    view! {
        article(class=(Class::new("card"))) {
            h1 { Text::new(title) }
            a href=(href) { Text::new("Abrir") }
        }
    }
}
```

O caminho normal é `template_auy::prelude::*`. O prelude reexporta `view!`, o contrato de
metadados (`AssetPlan`, `CachePlan`, `Rendered`, `SeoData`, `Partial`, `AgentFragment`…) e o
vocabulário tipado de `html-auy` (`Markup`, `Text`, `Msg`, `Href`, `Class`, `Field`, `Img`,
`Picture`, `Render`, `SemanticNode`…). A lista completa está em
[`../../MODULE.md`](../../MODULE.md) e `public.contracts` é conferido contra `lib.rs` por
`python3 tools/check_surface.py`.

## Regras de autoria

- Elemento, atributo, posição de escape e tipo de valor são validados em compilação pela spec de
  `html-auy`; um nome novo não entra por string.
- Texto usa `Msg` (catálogo estático) ou `Text::new(&str)` (dado dinâmico). `String`/`&str` cru
  como filho falha.
- URL usa `Href`/`LUrl`; classe usa `Class`/`ClassList`; mídia usa `Img`/`Picture`/`Video`/`Audio`
  de `html-auy`.
- Blocos Rust (`@if`, `@for`, `@match`) aceitam valores tipados; não há I/O, relógio, id aleatório,
  ambiente ou path escolhido pelo template.
- Componentes são structs Rust chamadas com `Component` e props explícitas; filhos são `Markup`.
- `Partial`/`PartialId`/`Swap` são a mesma AST projetada para fragmento; documento e fragmento não
  têm segunda engine.
- Não existem `include`, `extends`, `import` por string, `on*`, `<style>` inline, `Raw`, `|safe`
  ou `From<String>` para `Markup`.
- CSS não é dependência da template (ADR 0002): monte a folha em `css-auy` no root e passe
  `Class`/`AssetKey` para a view.

## Composição com o adaptador HTTP

O composition root resolve request, sessão, locale, tema, assets e cache; a view recebe valores já
resolvidos. O fluxo típico é:

```text
adaptador recebe request
  → composition root resolve dados, autorização e AssetPlan/CachePlan/SeoData
  → view! renderiza Markup canônico
  → adaptador publica status, headers, ETag, CSP, Vary e resposta
```

Metadados como `Rendered`, `PartialResponse`, `SeoData`, `CachePlan`, `CspPlan` e `AssetPlan`
não escrevem HTML: o adaptador é o dono dos headers. `CspPlan::self_only()` é o default sem nonce;
nonce é decisão explícita do adaptador, nunca de HTML cacheável.

## Terceiros e JSON

Terceiro entra como dado hostil: `ExternalFrame::new(url, title, height)` nasce com sandbox
mínimo e `referrerpolicy=no-referrer`; `TrustedMarkup` só nasce de `RenderRegistry` com
`RenderPolicy` nomeada. JSON para script usa `JsonForScript::try_graph(&dados)`; não há JSON cru.

## Diagnóstico e testes

Erros de macro são spans estruturados (`TemplateDiag`) com `code`, `message`, `reproduce` e
dica; os casos negativos congelados ficam em `crates/template-auy-macros/tests/ui/` e
`crates/template-auy/tests/ui/`. Para validar localmente:

```bash
python3 tools/check_manifest.py MODULE.md
python3 tools/check_surface.py
cargo test --workspace --all-features --locked
cargo check --manifest-path examples/Cargo.toml --locked
./repo verify module=template-auy --strict
```

`./repo ctx module=template-auy --brief` devolve o pacote de contexto mínimo dentro do orçamento
de 12.288 bytes e termina com o comando de verificação.

## Publicação e limites

Os três crates são publicados em ordem `template-auy-macros-core → template-auy-macros →
template-auy` pelo workflow de release. O importador legado `template-auy-import` é ferramenta
não publicável. Conformidade de acessibilidade real (navegador, teclado, leitor de tela e
contraste composto) permanece verificação humana do consumidor; o crate garante os tipos e
metadados, não substitui testes de produto.
