# F1 — Parser, gramática e diagnóstico com span

> **Entrada:** F0 verde. **Saída:** `view!` capaz de converter tokens em `template-ast/1`, com erro
> estruturado e span do autor. Decisões: D3, D4, D6 em [`../design/02-decisoes.md`](../design/02-decisoes.md).

## Objetivo

Tornar a sintaxe auditável. A macro não contém regra de linguagem: ela traduz `TokenStream` para a
AST validada por F0 e converte `SpanCoord` em `proc_macro2::Span`. Se o parser inventar regra, o
golden de F0 deixa de ser a fonte única.

## Gramática congelada

```text
view! {
    elemento { filhos }
    elemento vazio attr=(expr);
    atributo = (expr)            # valor calculado, delimitado por parênteses
    atributo = "literal"         # só para enum declarado na spec
    texto: Msg::X | Text::new(..) | SemanticNode
    @if cond { … } @else if … { … } @else { … }
    @for item in items { … }
    @match valor { Pattern => { … }, _ => { … } }
    Componente { prop: valor, prop2 } { filhos }
    slot(nome) { filhos }
    Partial(PartialId::X, Swap::Replace) { filhos }
}
```

Regras de fechamento:
- Elemento e bloco usam `{ ... }`; elemento void termina em `;`.
- Parênteses em `attr=(expr)` delimitam expressão no `TokenStream`; não são estilo.
- `@if`/`@for`/`@match` só produzem `Node`; nenhum deles introduz efeito.
- Props de componente só existem em `props(nome: expr, …)`; abreviação e spread `..props` não existem.
- `proc_macro2` numera colunas em base 0; o núcleo converte para `SpanCoord` base 1 antes de validar.
- Comentários `//` e `/* */` são aceitos e descartados no parse; whitespace segue a regra pura de F0
  (`literal` preserva `<pre>`/`<textarea>`; espaços entre elementos são descartados).
- Nome de elemento, atributo, slot, operação e chave de asset é sempre literal.

## Arquivos

```text
crates/template-auy-macros-core/src/parse.rs        # parser puro, sem proc_macro
crates/template-auy-macros/src/lib.rs               # #[proc_macro] view, conversão de span
crates/template-auy-macros/tests/ui/*.rs            # um arquivo por código de erro
crates/template-auy-macros/tests/ui/*.stderr        # congelado por trybuild
crates/template-auy/tests/syntax_golden.rs          # AST + código normalizado
```

## Pipeline

```mermaid
flowchart LR
  T["TokenStream de view!"] --> P["parse.rs → SpanCoord"]
  P --> V["validadores F0"]
  V -->|erro| D["TemplateDiag → proc_macro2::Span → compile_error!"]
  V -->|ok| A["AST template-ast/1"]
  A --> G["F2: gerador Rust"]
```

A ponte `view!` expõe apenas `parse → validate → diag|codegen`. Qualquer lógica de escape, nome,
atributo ou ordem que aparecer em `macros/src/lib.rs` é regressão de fronteira.

## Erros e casos `trybuild`

| Código | Entrada inválida | Mensagem mínima |
|---|---|---|
| `template.parse` | `div { p { }` sem fechamento | aponta o `{` aberto e o token esperado |
| `element.unknown` | `widget { }` | "elemento desconhecido `widget`" |
| `attribute.unknown` | `a hreff=(Href::internal(p))` | "atributo desconhecido `hreff` em `a`" |
| `children.invalid` | `img { p { } }` | "elemento void não aceita filhos" |
| `escape.text.invalid` | `p { String::new() }` | "texto exige Msg/Text/SemanticNode" |
| `escape.url.invalid` | `a href="/x"` | "URL literal livre; use Href" |
| `escape.class.invalid` | `div class="foo bar"` | "classe exige CssIdent/TwClass" |
| `effect.present` | `@if SystemTime::now() { … }` | "relógio não é permitido na view" |
| `api.removed` | `Raw::new("...")` | "`Raw` foi removido" |
| `ast.version` | replay `template-ast/2` | "versão de AST desconhecida" |

Um arquivo `trybuild` por código. Mensagem congela no `.stderr`; mudança de texto exige ADR ligada
ao diff e atualização do golden no mesmo commit.

## Acumulação e span

- Erros são acumulados em ordem de traversada da AST (F0), nunca em ordem de fila de diagnóstico.
- `parse` e `ast.version` são fatais; os demais podem acumular até o limite de 8 por template.
- `SpanCoord` do nó é convertido uma vez na ponte; o mesmo `Span` aparece em `message` e no
  `compile_error!`.
- `reproduce` é sempre um comando executável: `cargo test -p template-auy-macros --test ui -- <caso>`.
- Nenhuma dica repete valor sensível do autor; a mensagem cita o tipo e a posição, não o conteúdo.

## Expressividade e exclusão

O parser aceita as formas da tabela de [`../../MODULE.md`](../../MODULE.md). Rejeita com span:
- `include!`, `extends`, `import` por string e caminho de arquivo;
- nome de elemento/atributo interpolado;
- spread de atributos e props;
- `on*`, `javascript:`, `srcdoc`, `<script>` inline, `style=` inline;
- `Raw`, `|safe`, `PreEscaped`, `From<String>` para markup;
- `await`, I/O, relógio, id aleatório, ambiente, leitura de request no corpo.

Cada rejeição vira caso `trybuild`. "Não compila" é contrato, não erro de implementação.

## Testes

- 20 snippets positivos cobrindo todas as formas de autoria e seus aninhamentos.
- Um `trybuild` por código da tabela acima.
- Teste de acumulação: dois erros independentes mantêm ordem fixa.
- Teste de span: coluna e linha apontam para o token que causou o erro, não para o fim da macro.
- Golden: AST normalizada de cada snippet positivo; duas execuções idênticas.
- Fuzz: `TokenStream` mutado não gera pânico (`parser.no_panic` promovido a ativo aqui).

## Gates

| Gate | Condição de falha | Status | Ativação |
|---|---|---|---|
| `template.parse` | gramática fora do conjunto congelado | derivado | ativo em F1 |
| `diag.structured` | erro sem código/reproduce/span | derivado | ativo desde F0 |
| `diag.span` | span aponta para token diferente do erro | derivado | ativo em F1 |
| `diag.accumulated` | ordem dos erros muda entre execuções | derivado | ativo em F1 |
| `parser.no_panic` | fuzz encontra pânico | candidato → ativo | promovido nesta fase com 10k casos e zero pânico |
| `syntax.rejected` | `Raw`/`include`/`on*`/nome interpolado compila | derivado | ativo em F1 |

## Teste de remoção

| Gate | Remoção | Diferença esperada |
|---|---|---|
| `diag.span` | devolver `Span::call_site()` para todo erro | `trybuild` perde apontamento; diff visível |
| `diag.accumulated` | ordenar erros por `HashMap` | golden de ordem muda entre execuções |
| `parser.no_panic` | desligar fuzz e injetar tokens truncados | pânico não detectado |
| `syntax.rejected` | aceitar `on*` como atributo comum | caso `api_removed.rs` passa a compilar |

## DoD

- [ ] `cargo test -p template-auy-macros` verde duas vezes com `trybuild` congelado.
- [ ] `cargo test -p template-auy-macros-core` continua verde; nenhuma regra migrada para a ponte.
- [ ] Um `trybuild` por código sintático da tabela; os demais códigos entram com F4/F5/F6, mantendo
      o mesmo envelope `{code, message, reproduce, hint?, retryable?}`.
- [ ] `parser.no_panic` promovido a `ativo` com evidência de fuzz anexada.
- [ ] Nenhum `#[allow]` novo sem `reason`; `clippy -D warnings` verde.

Adições das skills locais ([`10-skills.md`](10-skills.md) §3): triagem transform-first contra
`.ast`/`.rs`/`.stderr`, rejeição de `bool`/número em texto, `trybuild` de spread de props e
`proptest` com semente persistida.

## Próxima etapa

[`03-codegen-e-canonical.md`](03-codegen-e-canonical.md) — gerar expressões `html_auy::Markup` e
congelar bytes canônicos com golden e ETag.
