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

- `view!` é a macro principal; ela expande para uma expressão Rust que produz `View`
  (`Markup` + operações + assets + `h1_count`).
- O prelude reúne o vocabulário de `html-auy` (`Text`, `Href`, `Class`, `Field`, `Picture`,
  `ShellData`, `Regions`, `Id`, `LUrl`, `Src`, `WidthPx`, `Decoding`, `Integrity`…) e os tipos de
  contrato (`TemplatePage`, `TemplatePageError`, `StrictPlan`, `AssetPlan`, `CachePlan`, `Rendered`,
  `SeoData`, `PartialResponse`…). `template_auy::html_auy` reexporta o crate acompanhante.
  `FieldState` aceita os builders de autenticação (`autocomplete`, `inputmode`, `enterkeyhint`,
  `spellcheck`, `autocapitalize`, `autocorrect`, `autofocus`); `InputMode`, `EnterKeyHint`,
  `Autocapitalize` e `Autocorrect` estão no prelude. `href="/"` e `data-file-id="42"` compilam
  como literais validados; `javascript:`/`data:` falham em compilação. O guia completo está em
  [`docs/usage/README.md`](docs/usage/README.md).
- O contrato normativo fica em [`MODULE.md`](MODULE.md); o guia completo em
  [`docs/usage/README.md`](docs/usage/README.md) e a decisão da composição de página em
  [`docs/adr/0005-composicao-tipada-de-pagina.md`](docs/adr/0005-composicao-tipada-de-pagina.md).

## Recursos

| Área | API principal | Papel |
|---|---|---|
| Autoria | `view!`, `Component`, `Text`, `Msg`, `Class` | compila sintaxe e valida spec/escape/tipos |
| Operação | `Operation`, `Path`, `Permission`, `ServerFn` | metadados; autoridade fica no adaptador |
| Fragmento | `Partial`, `PartialId`, `Swap`, `PartialResponse` | mesma AST para documento e fragmento |
| Assets | `AssetKey`, `AssetPlan`, `AssetPolicy`, `AssetManifest`, `SiteAssets` | declaração na view; resolução no root |
| Página | `TemplatePage`, `TemplatePageError` | compõe main + regiões tipadas e delega bytes ao `Page` |
| Cache/CSP/SEO | `CachePlan`, `CacheClass` (`NoStore` para upload), `CspPlan`, `Sha256`, `VaryKey`, `Rendered`, `SeoData` | metadados para headers do adaptador |
| Terceiros/JSON | `ExternalFrame`, `RenderRegistry`, `TrustedMarkup`, `JsonForScript` | isolamento de conteúdo hostil |
| Agente/forms | `AgentFragment`, `AgentStreamEvent`, `Form`, `CsrfField`, `UploadMethod` | partials, formulários e upload multipart tipados |
| Autenticação | `FieldState` (`inputmode`, `enterkeyhint`, `autocapitalize`, `autocorrect`, `autofocus`), `Field::input(..., InputType::Password, ...)` | login, OTP e passkey tipados; senha nunca emite `value`; `autofocus` único no audit |

## Composição de página

`TemplatePage` compõe o documento inteiro a partir de `View`s, sem concatenação de HTML no
consumidor:

```rust
use template_auy::prelude::*;

fn page(
    shell: &html_auy::ShellData<'_>,
    cache: CachePlan,
    seo: SeoData,
    plan: AssetPlan<StrictPlan>,
) -> Result<Rendered, TemplatePageError> {
    let main = view! {
        @asset("app.js", body_end);
        h1 { Text::new("Título") }
        p { Text::new("Conteúdo") }
    };
    TemplatePage::new(main)
        .header(view! { header { p { Text::new("Início") } } })
        .footer(view! { footer { p { Text::new("Base") } } })
        .finish(shell, cache, seo, plan)
}
```

Cada região (`header`, `before_main`, `after_main`, `footer`) só pode ser definida uma vez: a
presença é um parâmetro `const` booleano, então a segunda chamada não compila. `finish` delega a
emissão exclusivamente a `html_auy::Page`, exige `AssetPlan<StrictPlan>` e falha com
`TemplatePageError` (`code`, `message`, `reproduce`, `hint`, `retryable`) nos códigos
`asset.plan.*`, `asset.missing`, `page.asset_position`, `page.region_conflict` e `page.heading`.
Sem `h1` no `main`, o `h1` do shell é mantido; mais de um `h1` no `main` ou `h1` em região falha.
Regiões definidas apenas no `ShellData` são preservadas; definir a mesma região nos dois lugares
falha com `page.region_conflict`.

## Ferramenta de build

`tools/template-auy-release` fica fora do workspace e não é publicável; expõe
`minify_document(&str) -> Result<String, MinifyError>` para o build. O minificador preserva
`script`, `style`, `pre` e `textarea`, colapsa whitespace e quebras de tag fora desses elementos,
remove comentários comuns (mantém condicionais) e falha explicitamente em comentário, tag ou
elemento preservado sem fechamento. Nada disso roda em request; o perfil `minified` ainda não é
produzido nem medido (`minify.measured` segue candidato).

## O que o crate não faz

- Não lê `Request`/`Response`/`Session`, relógio, arquivo, ambiente ou rede.
- Não possui VDOM, hidratação, ilhas com estado ou avaliação JS no cliente.
- Não cria `Raw`, `|safe`, `From<String>` para marcador nem `include`/`extends` por string.
- Não depende de `css-auy`; classes usam `html_auy::Class`/`ClassList` e CSS é asset do root
  (ADR 0002).
- Não minifica, comprime nem escolhe perfil em runtime; minificação é ferramenta de build.
- Não substitui testes de acessibilidade reais no navegador/leitor de tela.

## Verificação

```bash
cargo test --workspace --all-features --locked
cargo check --manifest-path examples/Cargo.toml --locked
cargo check --manifest-path tools/template-auy-release/Cargo.toml --locked
./repo verify module=template-auy --strict
```

`./repo ctx module=template-auy --brief` fornece o contexto mínimo; `repo verify --self-test`
testa o envelope e os validadores.
