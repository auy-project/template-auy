# Changelog

Formato baseado em [Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/); versões seguem SemVer.

## [0.5.0] — 2026-12-22

### Alterado

- Versão alinhada ao workspace `template-auy 0.5.0` e à dependência
  `template-auy-macros-core 0.5.0`; a ponte proc-macro continua sem regra de linguagem própria.

## [0.4.0] — 2026-12-22

### Alterado

- Dependência `html-auy 0.4.0` (spec `2.3.0`): o `view!` passa a aceitar os atributos globais
  `autocapitalize`, `autocorrect` e `autofocus` através de `GLOBALS` da spec, sem lista própria
  no `template-auy-macros`. Golden de AST e diagnósticos permanecem determinísticos (ADR 0007).
- Versão alinhada ao workspace `template-auy 0.4.0`.

## [0.3.0] — 2026-12-22

### Alterado

- Versão alinhada ao workspace `template-auy 0.3.0` e à dependência `html-auy 0.3.0`; o contrato
  de upload (`UploadMethod`) e `CacheClass::NoStore` são registrados nas crates públicas e no
  `MODULE.md` (ADR 0006).
- Sem mudança de sintaxe da macro: AST, validadores e golden continuam os mesmos; o código gerado
  acompanha a superfície de `html-auy 0.3.0`.

## [0.2.0] — 2026-12-21

### Alterado

- A expansão de `view!` passa a preencher `View::h1_count` (via `template-auy-macros-core`), usado
  por `TemplatePage` para validar a posse do `h1` sem perder a contagem literal da AST.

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
