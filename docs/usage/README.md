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
vocabulário tipado de `html-auy` (`Markup`, `Text`, `Msg`, `Href`, `Class`, `Field`, `FieldState`,
`InputMode`, `EnterKeyHint`, `Autocapitalize`, `Autocorrect`, `Img`, `Picture`, `Render`,
`SemanticNode`, `ShellData`, `Regions`, `Id`, `LUrl`, `Src`, `WidthPx`, `Decoding`, `Integrity`…).
O crate `html_auy` acompanha o `template-auy` e também está reexportado em
`template_auy::html_auy`; quem declara `html-auy` direto deve alinhar a versão. A lista de
contratos está em [`../../MODULE.md`](../../MODULE.md) e `public.contracts` é conferido contra
`lib.rs` por `python3 tools/check_surface.py`.

## Regras de autoria

- Elemento, atributo, posição de escape e tipo de valor são validados em compilação pela spec de
  `html-auy`; um nome novo não entra por string.
- Texto usa `Msg` (catálogo estático) ou `Text::new(&str)` (dado dinâmico). `String`/`&str` cru
  como filho falha.
- URL usa `Href`/`LUrl`; literais seguros como `href="/"` e `src="/a.png"` também compilam e são
  validados pelo `html!` (`javascript:`, `data:`, `//host` falham em compilação). Classe usa
  `Class`/`ClassList`; mídia usa `Img`/`Picture`/`Video`/`Audio` de `html-auy`.
- Atributos hifenizados (`aria-labelledby`, `data-file-id`) e com sublinhado (`aria_labelledby`,
  `data_file_id`) são equivalentes.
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

## Composição de documento tipada

Para montar o documento inteiro a partir de views, sem concatenar HTML no consumidor, use
`TemplatePage`. O `main` é obrigatório; cada região (`header`, `before_main`, `after_main`,
`footer`) só pode ser definida uma vez — a segunda chamada não compila porque a presença é um
parâmetro `const` booleano:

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

`finish` delega a emissão ao `html_auy::Page` (ADR 0005): o `h1` do shell só é suprimido quando o
`main` declara exatamente um `h1`; sem `h1` no `main`, o `h1` do shell é mantido; mais de um `h1`
no `main` ou qualquer `h1` em região vira `page.heading`. As chaves `@asset` precisam existir no
plano estrito (`asset.missing`/`asset.plan.*`); posições divergentes da mesma chave viram
`page.asset_position`; `body_end` vai para o fim do `<body>` (depois de modais) e as demais para o
`<head>`. Conflitos de região com o `ShellData` retornam `page.region_conflict`; o erro expõe
`code`, `message`, `reproduce`, `hint` e `retryable`, sem repetir valores do chamador. Regiões
definidas apenas no `ShellData` são preservadas. Para mover o `id` da região viva persistente
(`role="status"`), use `ShellData::status_id(Id)`: o padrão de `html-auy` 0.4 é `id="status"`.

## Login, OTP e passkey

O formulário é composto no `view!`; a view não abre sessão, não valida credenciais e não decide
MFA. O estado do campo usa `FieldState` e os builders tipados de `html-auy` 0.4:

```rust
use template_auy::prelude::*;
use html_auy::{Action as FormAction, LUrl};

let action = FormAction::new(LUrl::new("/entrar").expect("rota interna"));
let token = CsrfToken::new(csrf).expect("csrf");
let fields = view! {
    (Field::input(
        FieldName::new("usuario"),
        "E-mail",
        InputType::Email,
        &FieldState::new(AttrVal::new(&state.email))
            .required(true)
            .autocomplete(Autocomplete::parse("username").expect("token"))
            .inputmode(InputMode::Email)
            .enterkeyhint(EnterKeyHint::Next),
    ));
    (Field::input(
        FieldName::new("codigo"),
        "Código",
        InputType::Text,
        &FieldState::new(AttrVal::new(""))
            .required(true)
            .autocomplete(Autocomplete::parse("one-time-code").expect("token"))
            .inputmode(InputMode::Numeric)
            .enterkeyhint(EnterKeyHint::Done)
            .spellcheck(false)
            .autocapitalize(Autocapitalize::None)
            .autocorrect(Autocorrect::Off),
    ));
    (Field::input(
        FieldName::new("senha"),
        "Senha",
        InputType::Password,
        &FieldState::new(AttrVal::new(""))
            .required(true)
            .autocomplete(Autocomplete::parse("current-password").expect("token")),
    ))
    button type="submit" { Text::new("Entrar") }
}
.into_markup();
let form = Form::open(&action, Method::Post(token), fields);
```

- `FieldState` emite `autocomplete`, `inputmode`, `enterkeyhint`, `spellcheck`, `autocapitalize`,
  `autocorrect` e `autofocus` tipados; `inputmode`/`enterkeyhint` ficam restritos a `<input>` de
  texto (`Text`, `Email`, `Tel`, `Url`, `Search`, `Password`).
- `Field::input(..., InputType::Password, ...)` nunca emite `value`, mesmo que o estado carregue um
  valor; use `Autocomplete` (`current-password`, `new-password`, `username webauthn`).
- `view!` valida os mesmos atributos globais contra a spec de `html-auy` 0.4; `autofocus` é presença
  e `html_auy::audit` acusa `autofocus_unique` quando há mais de um no documento final.
- Passkey é `Autocomplete::parse("username webauthn")`; a cerimônia WebAuthn e a política de MFA
  ficam no adaptador/composition root, não no template.

A view não abre conexão, não escolhe bucket e não recebe `Request`. O formulário nativo é um
`POST` multipart para uma rota interna; o composition root valida CSRF/sessão, grava o arquivo no
`storage-auy` e responde com redirecionamento (`303`) ou renderiza a página de resultado. O upload
direto por URL assinada é um `PUT` de bytes feito pelo adaptador/navegador fora do `<form>`; a URL
assinada nunca vira `Action` livre (use `FormAction::new(LUrl::new("/arquivos"))` apenas para a rota
interna).

```rust
use template_auy::prelude::*;
use html_auy::{Action as FormAction, LUrl};

let action = FormAction::new(LUrl::new("/arquivos").expect("rota interna"));
let token = CsrfToken::new(csrf).expect("csrf");
let key = SubmitKey::new("upload-2026-12-22-1").expect("chave única");

let fields = view! {
    (Field::file(
        FieldName::new("arquivo"),
        "Arquivo",
        Accept::ALL,
        false,
        &FieldState::new(AttrVal::new("")).required(true),
    ))
    button type="submit" { Text::new("Enviar") }
}
.into_markup();

let form = Form::upload_with_submit(&action, UploadMethod::Post(token), &key, fields);
```

- `UploadMethod::{Post, Put, Patch}(token)` é o único método aceito por `Form::upload`; `GET` e
  `DELETE` não representam upload e não compilam.
- `Accept::ALL` reúne a allowlist de conteúdo de usuário; o servidor ainda valida bytes, tamanho e
  antivírus. `Field::file` nunca emite `value`.
- Para a página/resposta que contém o resultado de upload ou um segredo efêmero, use
  `CacheClass::NoStore`: `cache_control()` é `no-store` e `allows_304()` é `false`; não reutilize
  `Public`/`Private` para uma resposta de upload.
- O adaptador é o dono de `Cache-Control`, `Content-Disposition`, `Content-Type` e URL assinada;
  a view só entrega `Form`/`Field`/`CachePlan` tipados.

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
cargo check --manifest-path tools/template-auy-release/Cargo.toml --locked
./repo verify module=template-auy --strict
```

`./repo ctx module=template-auy --brief` devolve o pacote de contexto mínimo dentro do orçamento
de 12.288 bytes e termina com o comando de verificação.

## Publicação e limites

Os três crates são publicados em ordem `template-auy-macros-core → template-auy-macros →
template-auy` pelo workflow de release a partir da tag `v0.5.0`. O importador legado
`template-auy-import` e a ferramenta de build `tools/template-auy-release` não são publicados.

A ferramenta de build expõe `minify_document(&str) -> Result<String, MinifyError>` para o perfil
`minified`: preserva byte a byte `script`/`style`/`pre`/`textarea`, colapsa whitespace e quebras de
atributos fora deles, remove comentários comuns (mantém condicionais) e falha explicitamente em
entrada malformada. Nada disso roda em request; o perfil `minified` ainda não foi produzido nem
medido (`minify.measured` segue candidato).

Conformidade de acessibilidade real (navegador, teclado, leitor de tela e contraste composto)
permanece verificação humana do consumidor; o crate garante os tipos e metadados, não substitui
testes de produto.
