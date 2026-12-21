# F0 — Núcleo: AST fechada e validadores puros

> **Entrada:** F-1 verde. **Saída:** `template-ast/1` testável sem `proc_macro`, sem I/O e sem
> dependência de `html-auy`. Decisões: D2, D5, D6, D7 em [`../design/02-decisoes.md`](../design/02-decisoes.md).

## Objetivo

Colocar a regra em dado antes de colocá-la em macro. O núcleo é a única fonte de verdade para
"o que é um template válido"; parser, diagnóstico e codegen o consomem sem reconstruir a regra.

## Arquivos

```text
crates/template-auy-macros-core/src/
  lib.rs            # doc de topo, reexports, #![no_std]
  ast.rs            # Node, SpanCoord, Version
  diag.rs           # TemplateDiag e código fechado
  validate.rs       # passe fixo de validadores
  project.rs        # projetores exhaustivos (golden, diagnóstico, codegen)
  schema.rs         # conjunto fechado de kind/atributo/posição
crates/template-auy-macros-core/tests/
  ast_golden.rs     # snapshot byte-for-byte da AST normalizada
  exhaustive.rs     # kind novo sem projetor falha
  validator_order.rs
  escape_matrix.rs   # matriz Position × ExprTy, positivo e negativo
  effect.rs          # relógio, ambiente, id, caminho e aleatoriedade
```

Dependências permitidas no núcleo: `alloc`, `proc-macro2`, `quote`. `syn` não entra: o fluxo é
marcação, não sintaxe Rust completa. Nenhuma dependência de `html-auy` aqui — o núcleo fala em
nomes e posições, o codegen traduz para o artefato.

## AST `template-ast/1`

Nós imutáveis, construtores fechados:

| `kind` | Campos | Regra |
|---|---|---|
| `literal` | `text: &'static str` | texto estático; nenhuma interpolação dentro |
| `element` | `name: Name`, `attrs: Vec<Attr>`, `children: Vec<Node>` | nome literal conhecido da spec |
| `attr` | `name: AttrName`, `value: AttrValue`, `span: SpanCoord` | valor tipado ou enum literal |
| `expr` | `ty: ExprTy`, `pos: Position`, `span: SpanCoord` | `Msg`/`Text`/`SemanticNode`/`Href`/`Alt`/`Class` (ExprTy::CssIdent interno) |
| `block` | `kind: BlockKind`, `bindings: Vec<Binding>`, `body: Vec<Node>`, `span` | `@if`/`@else`/`@for`/`@match` |
| `component` | `path: ComponentPath`, `shape: ComponentShape`, `props: Vec<Prop>`, `children: Vec<Node>`, `span` | chamada Rust, sem registro dinâmico |
| `slot` | `name: SlotName`, `children: Vec<Node>`, `span` | slot nomeado; vazio não emite wrapper |
| `fragment` | `children: Vec<Node>` | sequência sem wrapper |
| `operation` | `id: OperationId`, `method: Method`, `partial: Option<PartialId>`, `span` | metadado, nunca autoridade |
| `asset` | `key: AssetKey`, `pos: AssetPosition`, `span` | chave lógica; sem URL |

`ExprTy` e `Position` são enums fechados. `Position ∈ {text, attr, url, class, child, json}`.
Nenhum campo `String` livre entra na AST: `String` só aparece dentro de nodes serializados em golden,
nunca como tipo de interpolação.
Whitespace é função pura da AST: `literal` preserva espaços significativos em `<pre>`/`<textarea>`;
espaços entre elementos são descartados antes do codegen. O golden de whitespace e o caso negativo
vivem em `ast_golden.rs`.

Versionamento: `Version::V1`. Um replay com versão diferente falha `ast.version` antes de qualquer
outro validador.

## Validadores em ordem fixa

1. `schema.valid` — todo `kind` pertence ao conjunto fechado.
2. `schema.version` — `template-ast/1` reconhecido.
3. `element.known` — nome existe na spec de `html-auy` (tabela injetada pelo codegen, não lida em runtime).
4. `attribute.known` — atributo existe e combina com o elemento; `on*`/`srcdoc` falham.
5. `children.valid` — conteúdo-modelo do elemento; void sem filhos; `Page` fora da view falha.
6. `context.escape` — `expr.ty` é compatível com `expr.pos`.
7. `effect.absent` — nenhum nó `block` contém chamada de I/O, relógio, id, caminho ou aleatoriedade.
8. `determinism.injected` — nenhum projetor ordena por `HashMap`; ordem é a da AST.
9. `ast.exhaustive` — todo `kind` tem projetor em `diag`, `golden` e `codegen`.

Falhas acumulam em ordem de traversada, nunca em ordem de descoberta de `HashMap`.
`template.parse` e `ast.version` são fatais: os demais validadores não rodam depois deles.

## Diagnóstico

```rust
pub struct TemplateDiag {
    pub code: DiagCode,              // conjunto fechado
    pub message: &'static str,       // sem valor sensível ecoado
    pub span: Option<SpanCoord>,     // obrigatório quando o erro vem de nó
    pub reproduce: &'static str,     // comando que existe
    pub hint: Option<&'static str>,
    pub retryable: bool,
}
```

Códigos fechados (idênticos a [`../design/04-compilacao-e-diagnostico.md`](../design/04-compilacao-e-diagnostico.md),
mais os novos de interatividade): `template.parse`, `element.unknown`, `attribute.unknown`,
`children.invalid`, `escape.text.invalid`, `escape.url.invalid`, `escape.class.invalid`,
`effect.present`, `ast.version`, `ast.exhaustive`, `api.removed`, `asset.missing`,
`partial.unregistered`, `operation.unknown`, `swap.invalid`, `permission.undeclared`,
`client.eval`, `focus.missing`.

`SpanCoord` é `(linha, coluna)` lógica. A ponte F1 converte para `proc_macro2::Span`; o núcleo nunca
importa `proc_macro`.

## Um passe, três saídas

`project.rs` expõe `walk(&Node, &mut impl Projector)`. `Projector` é selado e implementado por
`GoldenProjector`, `DiagProjector` e, em F2, `CodegenProjector`. Nenhuma saída reimplementa
regra: todas chamam o mesmo `walk`.

## Expressividade garantida pelo núcleo

A AST precisa representar, sem novo `kind`, as formas de autoria do [`../../MODULE.md`](../../MODULE.md):
elemento com atributo calculado e enumerado, `@if`/`@else`/`@for`/`@match`, componente com props e
com filhos, slot, `Field`/`SemanticNode`, `Operation`, `PartialId` e `AssetKey`. Se alguma forma
exigir campo novo, a pergunta de suficiência de [`../ref/91-nucleo-minimo.md`](../ref/91-nucleo-minimo.md)
é reaberta e o contrato muda antes do código.

## Testes

- `ast_golden.rs`: 10 ASTs normalizadas, byte-for-byte, com `golden.meta/1`.
- `exhaustive.rs`: adicionar um `kind` de teste sem projetor falha `ast.exhaustive`.
- `validator_order.rs`: dois erros independentes aparecem na ordem fixa; `ast.version` impede os demais.
- `escape_matrix.rs`: cada `Position × ExprTy` válido/inválido tem caso positivo e negativo.
- `effect.rs`: `SystemTime::now`, `std::env::var` e `rand` em bloco falham `effect.present`.
- fuzz: `TokenStream` não estruturado não gera pânico no projetor.

## Gates

| Gate | Condição de falha | Status | Ativação |
|---|---|---|---|
| `schema.valid` / `schema.version` | nó ou versão desconhecida | derivado | ativo em F0 |
| `ast.exhaustive` | `kind` sem projetor nas três saídas | derivado | ativo em F0 |
| `context.escape` | tipo incompatível com posição | derivado | ativo em F0 |
| `effect.absent` | efeito no template | derivado | ativo em F0 |
| `determinism.injected` | ordenação por contêiner não determinístico | derivado | ativo em F0 |
| `diag.structured` | erro sem `code`/`reproduce` ou span ausente em nó | derivado | ativo em F0 |
| `parser.no_panic` | pânico em fuzz do projetor | candidato | promovido em F1 com evidência |

## Teste de remoção

| Gate | Remoção | Diferença esperada |
|---|---|---|
| `ast.exhaustive` | deletar um braço de `match` em `DiagProjector` | compilação falha; golden muda |
| `context.escape` | aceitar `String` em `Position::Text` | `escape_matrix.rs` perde o caso negativo |
| `effect.absent` | permitir `SystemTime::now` em bloco | `effect.rs` deixa de detectar relógio |
| `diag.structured` | devolver `String` em vez de `TemplateDiag` | `trybuild` perde `code`/`reproduce` |

## DoD

- [ ] `template-auy-macros-core` compila com `#![no_std]` + `alloc`, sem `proc_macro`, sem I/O.
- [ ] `cargo test -p template-auy-macros-core` verde duas vezes; golden estável.
- [ ] Os 12 testes de suficiência de `91` têm caso automatizado ou referência explícita a fase posterior.
- [ ] Nenhum campo/novo `kind` entrou sem pergunta de suficiência e teste negativo.
- [ ] Matriz de gates atualizada: derivados ativados, `parser.no_panic` mantido como candidato.

Adições das skills locais ([`10-skills.md`](10-skills.md) §3): fases tipadas
`RawTokens → ParsedAst → ValidatedAst`; codegen só consome AST validada.

## Próxima etapa

[`02-parser-e-diagnostico.md`](02-parser-e-diagnostico.md) — transformar tokens em `template-ast/1`
com span do autor.
