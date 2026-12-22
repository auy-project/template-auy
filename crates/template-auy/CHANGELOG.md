# Changelog

Formato baseado em [Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/); versões seguem SemVer.

## [0.5.0] — 2026-12-22

### Adicionado

- `template_auy::html_auy` reexporta o crate acompanhante; o prelude ganha `ShellData`,
  `Regions`, `Id`, `LUrl`, `Src`, `WidthPx`, `Decoding` e `Integrity`.
- `view!` preserva atributos de string literal e delega `href`/`src` ao `html!` tipado; nomes
  hifenizados (`data-file-id`, `aria-labelledby`) são aceitos e normalizados.

### Alterado

- Versão alinhada ao workspace `template-auy 0.5.0`; `html-auy 0.4.0` continua a dependência de
  runtime e a AST própria não muda.

## [0.4.0] — 2026-12-22

### Adicionado

- `template_auy::prelude` reexporta `Autocapitalize`, `Autocorrect`, `EnterKeyHint` e `InputMode`
  de `html-auy 0.4.0`; `FieldState` ganha os builders de autenticação do upstream
  (`inputmode`, `enterkeyhint`, `spellcheck`, `autocapitalize`, `autocorrect`, `autofocus`).
- Testes `tests/auth.rs` (login/OTP/passkey, senha sem `value`, atributos globais no `view!`) e
  `status_id` em `tests/page.rs` (ADR 0007).

### Alterado

- Requer `html-auy 0.4.0` (spec `2.3.0`); `Page` emite `id="status"` por padrão e
  `ShellData::status_id(Id)` move o id; `Field::input(..., InputType::Password, ...)` nunca emite
  `value`; `audit` cobra `autofocus_unique`.
- Versão alinhada ao workspace `template-auy 0.4.0`; sem mudança de sintaxe da AST própria.

## [0.3.0] — 2026-12-22

### Alterado

- Versão alinhada ao workspace `template-auy 0.3.0` e à dependência `html-auy 0.3.0`; o contrato
  de upload (`UploadMethod`) e `CacheClass::NoStore` são registrados nas crates públicas e no
  `MODULE.md` (ADR 0006).
- Sem mudança de sintaxe da macro: AST, validadores e golden continuam os mesmos; o código gerado
  acompanha a superfície de `html-auy 0.3.0`.

## [0.2.0] — 2026-12-21

### Adicionado

- `TemplatePage`/`TemplatePageError`: composição de `main` e regiões (`header`, `before_main`,
  `after_main`, `footer`) como `View` com presença type-state, assets por posição `head`/`body_end`
  validados contra `AssetPlan<StrictPlan>`, conflito de região e posse do `h1`; a emissão continua
  exclusivamente em `html_auy::Page` (ADR 0005).
- `View::h1_count`/`has_single_h1()` derivados da AST; sem `h1` no `main`, o `h1` do shell é
  mantido; mais de um `h1` no `main` ou `h1` em região falha com `page.heading`.
- O prelude reexporta `TemplatePage`, `TemplatePageError` e `StrictPlan`.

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
