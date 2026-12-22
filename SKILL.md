---
name: template-auy
description: >
  Write, review, or migrate Rust SSR views with template-auy: compiled view! AST,
  typed HTML values from html-auy, deterministic meta for adapters, assets/cache/SEO,
  partials, third-party isolation, and MAIA gate verification.
category: rust
version: "0.5.0"
tags: [rust, ssr, template, html]
license: "MIT OR Apache-2.0"
---

# template-auy — skill de uso correto

Use esta skill ao escrever, revisar ou migrar código que usa `template-auy`. O objetivo é código
que compila contra a API pública real, respeita o contrato do MAIA e não reintroduz motores de
runtime, markup cru ou CSS duplicado.

## Contrato

Fonte única: `MODULE.md`. Use `./repo ctx module=template-auy --brief` antes de editar e
`./repo verify module=template-auy --strict` como único sinal de pronto. O veredito deve citar
evidência executada; `not_verified`/`not_run` não são verde. Decisões vigentes estão em
`docs/adr/README.md`; o desenho histórico em `docs/design/`.

## Objetivos

- Produzir views SSR compiladas com `view!` sobre o vocabulário tipado de `html-auy`.
- Manter 100% da saída em `html_auy::Markup`; nunca construir HTML/CSS como `String` crua.
- Resolver request, sessão, locale, tema, assets, cache, CSP e SEO no composition root; a view só
  recebe valores tipados e devolve metadados.
- Usar a mesma AST para documento e partial; não criar segunda engine.
- Tratar terceiros como dados hostis: `ExternalFrame` com sandbox mínimo ou `TrustedMarkup` via
  `RenderRegistry` registrado.
- Validar mudanças com `python3 tools/check_manifest.py MODULE.md`,
  `python3 tools/check_surface.py`, `cargo test --workspace --all-features --locked`,
  `cargo check --manifest-path examples/Cargo.toml --locked` e `./repo verify --strict`.

## Não objetivo

- Framework HTTP, roteador, sessão, banco, I/O, relógio, ambiente ou rede.
- VDOM, hidratação, ilhas com estado serializado ou template interpretado em runtime.
- Sanitizador de HTML de terceiros ou escape hatch `Raw`/`|safe`.
- Dependência de `css-auy` ou reexport de `CssIdent`/`TwClass` (ADR 0002).
- Substituir auditoria real de acessibilidade (`sniff`, axe, teclado, leitor de tela, contraste
  composto).

## Restrições duras

1. Não existe `render(template, context)`: a view é expressão Rust macro-expandida; erros de
   elemento/atributo/escape/tipo falham em compilação.
2. `String`/`&str` cru não é filho de elemento; use `Msg`/`Text`/`SemanticNode` ou componente.
3. URL/classe/mídia usam `Href`, `LUrl`, `Class`, `ClassList`, `Img`/`Picture` etc. de `html-auy`.
4. `@if`/`@for`/`@match` não podem conter I/O, `SystemTime::now`, `random`, `std::env` ou path.
5. `Operation`/`Path`/`Permission`/`PartialId` são metadados; nunca recebem `Request`/`Response`/
   `Session`/`Principal`/`Router`.
6. `AssetKey` e `@asset` são declarados na raiz; URL/hash/SRI/prioridade são do root.
7. `CachePlan`/`CspPlan`/`SeoData` são metadados para o adaptador; `CspPlan::self_only()` não
   tem nonce e HTML cacheável nunca recebe nonce.
8. Terceiro entra por `ExternalFrame`/`RenderRegistry`; não há iframe/HTML cru sem política.
9. `css-auy` fica no root; a view usa `html_auy::Class` (ADR 0002).
10. Não editar `index.json`, golden ou derivados à mão; use `repo gen --check`/gerador.

## Árvore de decisão

### Página/documento

Use `TemplatePage` para compor `main` + regiões (`header`, `before_main`, `after_main`, `footer`)
como `View` e delegar o documento inteiro ao `html_auy::Page`; cada região só pode ser definida
uma vez (a segunda chamada não compila) e `finish` recebe `AssetPlan<StrictPlan>` e valida plano
estrito, posição de assets, conflito de região e posse do `h1` com `TemplatePageError`. Sem `h1`
no `main`, o `h1` do shell é mantido; mais de um `h1` no `main` ou `h1` em região falha com
`page.heading`. A view `view!` monta a região de conteúdo e pode declarar `@asset` na raiz; sem
composição, use `Page`/`ShellData` de `html-auy` no adaptador.

### Fragmento/partial

Use `Partial`/`PartialId`/`Swap` e `PartialResponse`; o conteúdo continua `Markup` da mesma AST.
POST mutante responde 303 por padrão.

### Formulário e operação

Use `Operation`, `Form`, `CsrfToken`/`CsrfField` como metadados; o token e a validação ficam no
root. Não coloque `on*`/JS inline na view. Para login/OTP/passkey, `FieldState` tipa
`autocomplete`, `inputmode`, `enterkeyhint`, `spellcheck`, `autocapitalize`, `autocorrect` e
`autofocus`; `Field::input(..., InputType::Password, ...)` nunca emite `value`; o prelude reexporta
`InputMode`, `EnterKeyHint`, `Autocapitalize` e `Autocorrect`. O `view!` aceita os mesmos atributos
globais da spec de `html-auy` 0.4 e `audit` exige no máximo um `autofocus` no documento final.
`template_auy::html_auy` reexporta o crate acompanhante; o prelude inclui `ShellData`, `Regions`,
`Id`, `LUrl`, `Src`, `WidthPx`, `Decoding` e `Integrity`. `href="/"`/`src="/a.png"` literais são
validados em compilação; `data-file-id` e `data_file_id` são equivalentes.

### Assets, cache e SEO

Declare `@asset("app.js", head);` na raiz; resolva `AssetPlan::strict()`/`AssetManifest` no root;
entregue `Rendered` com `CachePlan`, `CspPlan` e `SeoData` ao adaptador. Minificação é etapa de
build fora do workspace (`tools/template-auy-release::minify_document`), nunca da view nem do
request; o perfil `minified` ainda não é produzido nem medido.

### Conteúdo de terceiro ou JSON

`ExternalFrame::new(url, title, height)` para iframe sandbox mínimo; `JsonForScript::try_graph`
para JSON em script. Nunca interpole markup cru.

## Passos para mudar

1. Leia `MODULE.md`, a ADR ligada e o teste de invariante correspondente.
2. Se mudar superfície pública, atualize `public.contracts` e rode `check_surface.py`.
3. Se mudar gate/feature/release, registre ADR e atualize `repo`/CI no mesmo diff.
4. Escreva/ajuste o teste primeiro; erro novo requer caso `trybuild`.
5. Rode `cargo fmt --all -- --check`, clippy, testes e `./repo verify module=template-auy
   --strict`; anexe os comandos e resultados no relatório.

## Armadilhas comuns

- `Img` não tem `render` público direto: use `Picture::new(img).render()`.
- `Field::file` aceita `Accept` (ex.: `Accept::ALL`, `Accept::IMAGES_AND_PDF`), não `Some(AttrVal)`.
- Upload usa `Form::upload`/`upload_with_submit` com `UploadMethod::{Post, Put, Patch}(token)`; `GET`/`DELETE` não compilam. Resposta de upload/segredo efêmero usa `CacheClass::NoStore` (`no-store`, sem `304`).
- `Field::input(..., InputType::Password, ...)` não reemite `value`; `FieldState` emite `inputmode`/`enterkeyhint` só em campos de texto e `autofocus` em grupo vai para a primeira opção habilitada. `ShellData::status_id(Id)` move o `id` da região viva (`status` por padrão).
- `Class::of` recebe `&[T]` onde `T: html_auy::ClassToken`; para constante use `Class::new`.
- Região de `TemplatePage` é `View`, não `Markup` nem `String`; o plano de assets precisa ser
  `AssetPlan<StrictPlan>`. `h1_count` conta apenas `h1` literais da AST; componentes dinâmicos
  ainda dependem do `audit` do documento final.
- `minify_document` pertence a `tools/template-auy-release` (build, não publicável) e não pode ser
  chamado em request nem usado para escolher perfil por requisição.
- `docs/ref` não é contrato nem gate: sem `_ref/` o dossiê fica pendente.
