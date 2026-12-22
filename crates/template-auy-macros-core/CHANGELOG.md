# Changelog

Formato baseado em [Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/); versões seguem SemVer.

## [0.5.0] — 2026-12-22

### Adicionado

- O codegen detecta atributos de string literal e os emite como literal para o `html!`, mantendo
  a validação tipada de `href`/`src` em compilação.
- O parser aceita nomes de atributo hifenizados (`data-file-id`, `aria-labelledby`) e os
  normaliza para sublinhado; a leitura do nome foi extraída para `attr_name.rs`.

### Alterado

- Versão alinhada ao workspace `template-auy 0.5.0`; AST `template-ast/1` e validadores mantêm o
  contrato existente.

## [0.4.0] — 2026-12-22

### Alterado

- Versão alinhada ao workspace `template-auy 0.4.0`; sem mudança de parser, AST, validadores ou
  codegen. O codegen continua emitindo `html!`/`Markup` e herda os atributos globais da spec de
  `html-auy 0.4.0` quando usados no `view!` (ADR 0007).

## [0.3.0] — 2026-12-22

### Alterado

- Versão alinhada ao workspace `template-auy 0.3.0` e à dependência `html-auy 0.3.0`; o contrato
  de upload (`UploadMethod`) e `CacheClass::NoStore` são registrados nas crates públicas e no
  `MODULE.md` (ADR 0006).
- Sem mudança de sintaxe da macro: AST, validadores e golden continuam os mesmos; o código gerado
  acompanha a superfície de `html-auy 0.3.0`.

## [0.2.0] — 2026-12-21

### Adicionado

- O codegen passa a emitir `h1_count` no `View` produzido pela macro, contando os elementos `h1`
  literais da AST para a composição de página (`TemplatePage`).
- Testes de codegen separados em `src/codegen/tests.rs`.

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
