# F2 — Codegen e saída canônica

> **Entrada:** F1 verde. **Saída:** `view!` gera expressões `html_auy::Markup`; bytes canônicos com
> golden e `ETag sha256` estável. Decisões: D2, D7, D8 em [`../design/02-decisoes.md`](../design/02-decisoes.md).

## Objetivo

Fechar o caminho "mesma AST → mesmos bytes". O gerador é o terceiro `Projector` de F0; ele não
valida regra, apenas emite tokens Rust para a API pública de `html-auy`.

## Contrato do gerador

```text
AST template-ast/1
    → tokens Rust (quote!)
    → rustc checa tipos
    → html_auy::Markup
    → CachePlan / AssetPlan / SeoData (metadados)
```

O gerador usa apenas `proc_macro2::TokenStream` e `quote`. Não há `format!` de HTML, `write!` para
`String`, `Display` de markup, buffer próprio nem segundo emissor. `template-auy` reexporta tipos de
`html-auy` somente em `prelude`; o dono continua sendo o crate de origem.

## Arquivos

```text
crates/template-auy-macros-core/src/codegen.rs      # CodegenProjector
crates/template-auy-macros-core/src/order.rs        # ordem canônica de attrs/classes/assets/slots
crates/template-auy/src/prelude.rs                  # reexports nomeados
crates/template-auy/src/metadata.rs                 # CachePlan, SeoData, PartialResponse
crates/template-auy/tests/canonical.rs              # bytes e ETag
crates/template-auy/tests/snapshots/*.golden        # AST + código normalizado + bytes
```

## Ordem canônica

1. Atributos: ordem da spec de `html-auy`, não ordem de escrita no template.
2. Classes: ordem estável de `CssIdent`/`TwClass`, deduplicadas pelo tipo.
3. Assets: ordem do `AssetPlan::strict()`, deduplicada por `AssetKey`.
4. Slots: ordem de declaração do shell; slot vazio não emite wrapper.
5. `@for`: ordem do iterador; nenhuma ordenação implícita.
6. Nomes sintéticos de variáveis: contador de traversada da AST, nunca `HashMap`.
7. Hash/hex: minúsculo; `ETag = sha256(bytes)` sem sal, relógio ou nonce.

Whitespace é função pura da AST, resolvida em F0 (`literal` preserva `<pre>`/`<textarea>`; espaços
entre elementos são descartados). Nenhuma decisão de formatação acontece durante escrita ou
renderização; o golden de whitespace acompanha o golden de bytes.

## Mapeamento por posição

| Posição AST | Expressão gerada | Observação |
|---|---|---|
| `literal` | `Text::literal(...)` | sem escape de conteúdo arbitrário |
| `expr` texto | `Text::msg(m)` / `Text::new(&s)` / `node.into()` | tipo escolhe escape |
| `expr` atributo | `AttrVal::from(typed)` | `String` não compila |
| `expr` URL | `Href::internal(LUrl)` / `Href::external(...)` | rota registrada no consumidor |
| `expr` classe | `Class::of(&[...])` | `css-auy` é a fonte |
| `element` | `html! { ... }` | vocabulário de `html-auy` |
| `component` | chamada Rust com props tipadas | filhos passados como `Markup` |
| `slot` | construtor de slot do shell | vazio vira `Option::None`, sem wrapper |
| `operation` | metadado em `Operation` | não gera `<form>` sozinho |
| `asset` | `AssetKey` no `AssetPlan` | URL resolvida em F5 |

## Golden de três saídas

Cada caso de teste guarda três artefatos versionados:

```text
golden/<caso>.ast        # AST normalizada (F0)
golden/<caso>.rs         # código gerado normalizado, sem spans absolutos
golden/<caso>.html       # bytes emitidos, byte-for-byte
golden/<caso>.meta       # golden.meta/1: origem, comando de regen, hash
```

Regeneração é explícita (`INSTA_UPDATE=always cargo test ...` ou comando equivalente do gerador de
golden). Nunca automática. Falha de golden mostra diff **e** comando de regeneração.

## Testes

- 15 fragmentos cobrindo elementos, void, atributos calculados/enumerados, `@if`/`@for`/`@match`,
  componente com e sem filhos, slot vazio e cheio, `SemanticNode`, `Field`, `JsonForScript`.
- `JsonForScript<T>` segue a saída resolvida em [`10-skills.md`](10-skills.md) §2:
  `data-auy-*` tipado ou asset `.json` versionado, nunca script executável na view.
- Teste de byte: renderizar duas vezes dá o mesmo `Vec<u8>` / `String`.
- Teste de ETag: o mesmo contexto fechado produz o mesmo `sha256`; mudar um valor muda o hash.
- Teste de ordem: escrever atributos em ordem diferente produz os mesmos bytes.
- Teste de negativo: trocar `BTreeMap` por `HashMap` em `order.rs` falha lint e golden.
- Teste de ponte: nenhum `fmt::Write` público, nenhum `Into<String>` para `Markup`, nenhum `raw!`.

## Gates

| Gate | Condição de falha | Status | Ativação |
|---|---|---|---|
| `template.canonical_bytes` | bytes ou ETag mudam entre execuções | derivado | ativo em F2 |
| `codegen.golden` | código gerado normalizado diverge do golden | derivado | ativo em F2 |
| `order.deterministic` | ordem depende de escrita, `HashMap`, locale ou relógio | derivado | ativo em F2 |
| `emitter.single` | segundo emissor de HTML/CSS aparece na API | derivado | ativo em F2 |
| `cache.canonical` | nonce/PII/relogio entra no corpo público | candidato | ativo em F6 com evidência de cache |
| `response.canonical` | golden de resposta muda com minificação por request | candidato | ativo em F7, se perfil existir |

## Teste de remoção

| Gate | Remoção | Diferença esperada |
|---|---|---|
| `codegen.golden` | apagar um `.rs` de golden | diff de código gerado não é detectado |
| `order.deterministic` | ordenar atributos por ordem de escrita | teste de ordem falha; ETag muda |
| `emitter.single` | expor `write_html(&mut String)` | `trybuild` de segundo emissor falha |
| `template.canonical_bytes` | desligar teste de byte duplo | instabilidade de ETag passa despercebida |

## DoD

- [ ] `cargo test -p template-auy-macros-core` e `-p template-auy` verdes duas vezes.
- [ ] Golden de AST, código normalizado e bytes estável em duas execuções.
- [ ] ETag idêntico para mesmo contexto; nenhum nonce, relógio, id, PII ou caminho absoluto no corpo.
- [ ] Nenhum `fmt::Write`, `String` HTML, `write!`, `format!` de marcação ou `Raw` na biblioteca.
- [ ] `cache.canonical` permanece candidato até F6; `response.canonical` até F7.
- [ ] `clippy --all-targets --all-features -- -D warnings` verde.

Adições das skills locais ([`10-skills.md`](10-skills.md) §3): golden `children_one`/`children_many`,
nenhum metadado de dev no `.rs`/`.html` normalizado e caso negativo por regra de ordem canônica.

## Próxima etapa

[`04-composicao-ssr.md`](04-composicao-ssr.md) — completar a expressividade de página com
componentes, slots, semântica e configuração por valores.
