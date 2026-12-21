# USAGE — template-auy

## O que é

`template-auy` compila views SSR declarativas em Rust tipado e devolve `html_auy::Markup` mais
metadados determinísticos para o adaptador HTTP. O template é código-fonte validado em compilação,
não um motor interpretado em runtime.

## Início rápido

```rust
use template_auy::prelude::*;

fn page(title: &str) -> View {
    view! {
        article(class=(Class::new("card"))) {
            h1 { Text::new(title) }
            p { Text::new("Conteúdo renderizado uma vez no servidor.") }
        }
    }
}
```

- `view!` é a macro principal; ela expande para uma expressão Rust que produz `Markup`.
- O prelude reúne o vocabulário de `html-auy` (`Text`, `Href`, `Class`, `Field`, `Picture`…) e
  os tipos de contrato (`AssetPlan`, `CachePlan`, `Rendered`, `SeoData`, `PartialResponse`…).
- O contrato normativo fica em [`MODULE.md`](MODULE.md); o guia completo em
  [`docs/usage/README.md`](docs/usage/README.md).

## Recursos

| Área | API principal | Papel |
|---|---|---|
| Autoria | `view!`, `Component`, `Text`, `Msg`, `Class` | compila sintaxe e valida spec/escape/tipos |
| Operação | `Operation`, `Path`, `Permission`, `ServerFn` | metadados; autoridade fica no adaptador |
| Fragmento | `Partial`, `PartialId`, `Swap`, `PartialResponse` | mesma AST para documento e fragmento |
| Assets | `AssetKey`, `AssetPlan`, `AssetPolicy`, `AssetManifest`, `SiteAssets` | declaração na view; resolução no root |
| Cache/CSP/SEO | `CachePlan`, `CspPlan`, `Sha256`, `VaryKey`, `Rendered`, `SeoData` | metadados para headers do adaptador |
| Terceiros/JSON | `ExternalFrame`, `RenderRegistry`, `TrustedMarkup`, `JsonForScript` | isolamento de conteúdo hostil |
| Agente/forms | `AgentFragment`, `AgentStreamEvent`, `Form`, `CsrfField` | partials e formulários tipados |

## O que o crate não faz

- Não lê `Request`/`Response`/`Session`, relógio, arquivo, ambiente ou rede.
- Não possui VDOM, hidratação, ilhas com estado ou avaliação JS no cliente.
- Não cria `Raw`, `|safe`, `From<String>` para marcador nem `include`/`extends` por string.
- Não depende de `css-auy`; classes usam `html_auy::Class`/`ClassList` e CSS é asset do root
  (ADR 0002).
- Não substitui testes de acessibilidade reais no navegador/leitor de tela.

## Verificação

```bash
cargo test --workspace --all-features --locked
cargo check --manifest-path examples/Cargo.toml --locked
./repo verify module=template-auy --strict
```

`./repo ctx module=template-auy --brief` fornece o contexto mínimo; `repo verify --self-test`
testa o envelope e os validadores.
