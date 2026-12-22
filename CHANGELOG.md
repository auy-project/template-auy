# Changelog

Formato baseado em [Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/); versões seguem SemVer.

## [0.5.0] — 2026-12-22

### Adicionado

- `pub use html_auy` na raiz e prelude ampliado com `ShellData`, `Regions`, `Id`, `LUrl`, `Src`,
  `WidthPx`, `Decoding` e `Integrity`, reduzindo o consumidor a um único caminho normal.
- `view!` preserva atributos de string literal e delega `href`/`src` ao validador tipado do
  `html!`; valores inseguros falham em compilação (`tests/view_ui.rs`).
- Nomes de atributo com hífen (`data-file-id`, `aria-labelledby`) são aceitos e normalizados como
  sublinhado, sem segunda allowlist.
- ADR 0008 e testes positivos/negativos de ergonomia em `tests/view.rs`.

### Alterado

- Versão do workspace e das três crates publicáveis elevada para `0.5.0`; dependência interna
  `template-auy-macros-core`/`template-auy-macros` alinhada e importador atualizado.
- README, `USAGE.md`, `docs/usage/README.md`, `SKILL.md`, `llms.txt` e `llms-full.txt`
  sincronizados com a versão e a superfície de atributos literais/reexport.
- Exemplos atualizados para `css-auy 0.2.3` (registry) no workspace separado de `examples/`.

## [0.4.0] — 2026-12-22

### Adicionado

- Integração com `html-auy 0.4.0` (spec `2.3.0`): `view!` aceita os atributos globais tipados
  `autocapitalize`, `autocorrect` e `autofocus` (além de `inputmode`, `enterkeyhint` e
  `spellcheck` já herdados da spec) via `GLOBALS`; `FieldState` expõe os builders de autenticação.
- O prelude reexporta `Autocapitalize`, `Autocorrect`, `EnterKeyHint` e `InputMode`; o prelude
  mantém `FieldState` e `Autocomplete`.
- Testes `tests/auth.rs` (OTP/senha, senha sem `value`, atributos globais literais) e
  `tests/page.rs` (`ShellData::status_id` via `TemplatePage`).
- Documentação de login/OTP/passkey em `docs/usage/README.md`, `USAGE.md`, `SKILL.md` e
  `llms*.txt`; ADR 0007.

### Alterado

- Requer `html-auy 0.4.0`; `html_auy::Page` passa a emitir `id="status"` por padrão e
  `ShellData::status_id(Id)` move o id. `Field::input(..., InputType::Password, ...)` não emite
  `value`; `audit` acrescenta `autofocus_unique`.
- Versão do workspace `template-auy 0.4.0`; três crates publicáveis acompanham o bump minor e os
  exemplos usam `html-auy 0.4.0`.

## [0.3.0] — 2026-12-22

### Adicionado

- `CacheClass::NoStore`: `Cache-Control: no-store`, `allows_304() == false`, para respostas de
  upload ou segredo efêmero; `Mutation` permanece para mutações com `303` (ADR 0006).
- `UploadMethod` reexportado na raiz e no prelude; o prelude também reexporta `Accept`,
  `MediaSource` e `Mime` de `html-auy` para escrever upload e mídia com um único import.
- Receita de upload e URL assinada em `docs/usage/README.md`: formulário multipart interno,
  `Accept::ALL`, `Form::upload_with_submit` e `CacheClass::NoStore`; URL assinada/`PUT` de bytes
  continuam no adaptador/`storage-auy`.

### Alterado

- Requer `html-auy` 0.3.0: `Form::upload` usa `UploadMethod` (GET/DELETE não são upload),
  `Video::/Audio::from_sources` aceitam `MediaSource` e `Mime` cobre vídeo/áudio.
- `template-auy 0.3.0` acompanha a quebra 0.x de `html-auy`; `CacheClass` ganha variante e
  consumidores com match exaustivo precisam de `NoStore`.

## [0.2.0] — 2026-12-21

### Adicionado

- `TemplatePage`/`TemplatePageError`: composição tipada de `main` e regiões (`header`,
  `before_main`, `after_main`, `footer`) com presença type-state (região duplicada não compila),
  assets validados contra `AssetPlan<StrictPlan>`, posição `head`/`body_end` e posse do `h1`;
  `View::h1_count`/`has_single_h1` derivados da AST. Registrado na ADR 0005.
- `template-auy-release`: `minify_document`/`MinifyError` para o perfil `minified` no build,
  determinístico, com colapso de whitespace fora de `script`/`style`/`pre`/`textarea`, remoção de
  comentários comuns e falha explícita em entrada malformada; não é exposto pelas crates
  publicáveis nem usado em request.

### Alterado

- Requer `html-auy` 0.2.4 (ADR 0030) para composição de página tipada.
- `View` passou a expor o campo público `h1_count` e o método `has_single_h1()`; o codegen de
  `template-auy-macros-core` conta os `h1` literais da AST e o prelude exporta `TemplatePage`,
  `TemplatePageError` e `StrictPlan`.
- `TemplatePage` mantém o `h1` do shell quando o `main` não declara `h1`; apenas `main` com mais de
  um `h1` ou `h1` em região falha com `page.heading`.

## [0.1.2] — 2026-12-21

### Adicionado

- `template-auy`: macro `view!` compilada com AST `template-ast/1`, validadores puros e
  codegen sobre `html-auy` (`no_std + alloc`, sem `unsafe`, sem I/O nem relógio).
- Composição SSR tipada: `Component`, `Partial`/`PartialId`, `Swap`, `Operation`, `ServerFn`,
  `ConfirmationRequest`/`ConfirmationResult`, `AgentFragment` e `AgentStreamEvent`.
- Metadados determinísticos para o adaptador: `AssetKey`/`AssetPlan`/`AssetPolicy`,
  `CachePlan`/`CspPlan`/`VaryKey`/`Sha256`, `Rendered`/`SeoData`, `ParityReport`.
- Terceiros isolados: `ExternalFrame` com sandbox mínimo e `TrustedMarkup` via `RenderRegistry`.
- `template-auy-macros-core`: parser, AST canônica, validadores em ordem fixa e codegen sem
  `proc_macro`, com golden e testes de propriedade/escape.
- `template-auy-macros`: ponte proc-macro fina, com diagnósticos estruturados e UI tests.
- `template-auy-import`: importador de legado não publicável com relatório de descartes.
- Runner `repo` em conformidade com MAIA `gate-report/1` (`pass`/`fail`/`not_verified`/`waived`,
  `not_run`, `--strict`, `--self-test`) e gates de links, manifesto, superfície, ADR, features,
  lints e identidade de publicação.
- Documentação operacional: `USAGE.md`, `SKILL.md`, `docs/usage/`, `docs/ops/`,
  `docs/evidence/`, `docs/adr/` e pacote único `llms-full.txt`.
- Workflows CI e release para publicação ordenada
  `template-auy-macros-core → template-auy-macros → template-auy`.

### Alterado

- Requisitos atualizados para `html-auy 0.2.3`; exemplos usam `Picture::render` e o e2e usa
  `html_auy::Accept::IMAGES_AND_PDF`.
- Decisão CSS registrada em ADR 0002: `css-auy` não é dependência da template; classes usam
  `html_auy::Class`/`ClassList` e artefatos CSS são resolvidos no composition root.

### Limites conhecidos

- Conformidade de acessibilidade real (navegador, teclado, leitor de tela e contraste composto)
  permanece verificação humana do consumidor; o dossiê em `docs/ref/` exige o corpus externo
  `_ref/` e não é gate do workspace.
