# ADR 0008 — Reexport de `html-auy`, prelude completo e atributos literais em `view!`

- **Status:** aceito
- **Dono:** st-all-one
- **Data:** 2026-12-22

## Contexto

A demonstração com `router-auy`/`storage-auy` encontrou três atritos de autoria no `view!`:

1. `template-auy` dependia de `html-auy`, mas o consumidor precisava declarar `html-auy` à parte e
   importar `ShellData`, `Regions`, `Id`, `LUrl`, `Src`, `WidthPx`, `Decoding` e `Integrity` fora do
   prelude.
2. `href="/"` dentro de `view!` chegava ao `html!` como expressão (`("/")`) em vez de literal;
   compilava só com `Href`/`LUrl` construído manualmente, embora o `html!` já valide `href`/`src`
   literais em compilação.
3. `data-file-id` era tokenizado como `data`, `-`, `file`… e falhava com “Atributo sem valor”; só
   `data_file_id` funcionava.

## Decisão

- `template-auy` reexporta `html_auy` na raiz (`template_auy::html_auy`) e o prelude reúne os tipos
  reais de página (`ShellData`, `Regions`, `Id`, `LUrl`, `Src`, `WidthPx`, `Decoding`,
  `Integrity`) além do vocabulário já existente.
- O codegen preserva atributo de string literal isolado como literal ao emitir `html!`; `href`/`src`
  passam pelo validador tipado do `html-auy` (`javascript:`, `data:`, `//host`, `..` falham em
  compilação) e os demais atributos usam o caminho estático canônico. Nenhum escape hatch novo.
- O parser de `view!` compõe nomes de atributo com hífen (`data-file-id`, `aria-labelledby`) e os
  normaliza do mesmo modo que sublinhado (`data_file_id`), mantendo a allowlist da spec.

## Alternativas

1. Exigir `html-auy` direto e alinhar versões no consumidor: rejeitada como único caminho; perpetua
   a duplicação de import e a colisão de versões em desenvolvimento local.
2. Adicionar uma variante de AST para literal arbitrário: rejeitada; amplia o contrato de
   `template-ast/1` e o golden sem ganho, pois o codegen já distingue um literal de string.
3. Apenas melhorar o diagnóstico de `data-*` hifenizado: rejeitada; a escrita natural em HTML
   continua custando trabalho manual e o parser já tem o token span para compor o nome.

## Consequências

O consumidor escreve páginas com `use template_auy::prelude::*` e encontra `html_auy` pelo
reexport; URLs literais seguras compilam e as inseguras produzem `compile_error!` no span do
literal; `data-*`/`aria-*` hifenizados e com sublinhado produzem o mesmo atributo. `cargo test`
cobre o positivo em `tests/view.rs` e o negativo em `tests/view_ui.rs`; o golden da AST não muda.
O consumidor que declara `html-auy` direto deve alinhar a versão para não duplicar tipos.

## Revisão

Reabrir se o `html-auy` mudar a gramática de `href`/`src` literal, se o prelude precisar de outro
tipo de página ou se o macro exigir atributos cujo nome não seja representável por
`ident(-ident)*`.
