# 01 — Arquitetura e pipeline

> Direção aprovada no planejamento. A sequência abaixo é o contrato de trabalho; a implementação deve seguir a
> hierarquia de dependências de `../AIOA-thesis/AGENTS.md`.

## Três crates

```text
template-auy-macros-core   parser, AST selada, validação, codegen; sem proc_macro
        ▲
template-auy-macros        view!; conversão token stream ↔ AST; superfície mínima
        ▲
template-auy               contrato público, valores tipados, reexports; no_std + alloc
```

O núcleo é testável isoladamente e não conhece `proc_macro`. A macro não contém regra de
linguagem: traduz tokens para a AST e devolve diagnóstico com span.

## Pipeline de compilação

```mermaid
flowchart LR
  A[tokens de view!] --> B[parser / lexer]
  B --> C[AST selada]
  C --> D{validadores puros}
  D -->|erro| E[diagnóstico com span]
  D -->|ok| F[gerador de tokens Rust]
  F --> G[expressão html! + valores tipados]
  G --> H[rustc: checagem de tipo e monomorphização]
  H --> I[bytes canônicos no binário do consumidor]
```

## AST: nós fechados

A AST segue a tese de construção como dado (`tese/12-construcao-como-ast.md`). O contrato é
versionado (`template-ast/1`) e os nós são imutáveis depois do parse:

| `kind` | Campos | Papel |
|---|---|---|
| `literal` | `text` | texto estático, sem interpolação |
| `element` | `name`, `attrs`, `children` | elemento HTML conhecido pela spec do `html-auy` |
| `expr` | `ty`, `span` | interpolação de valor tipado |
| `block` | `stmts`, `tail` | bloco Rust com restrições de efeito |
| `component` | `path`, `props` | chamada a componente do consumidor |
| `fragment` | `children` | sequência sem elemento wrapper |

Um `kind` novo exige projetor em todos os consumidores da AST; senão `ast.exhaustive` falha.
O schema é versionado: `ast.version` falha antes de qualquer reuso desconhecido.

## Validadores (ordem fixa)

1. `schema.valid` — todos os nós pertencem ao conjunto fechado.
2. `element.known` — elemento existe na spec de `html-auy`.
3. `attribute.known` — atributo é conhecido e combina com o elemento.
4. `context.escape` —expressão  escolhido por posição (texto, atributo, URL, classe) e tipo.
5. `effect.absent` — sem I/O, relógio, id aleatório ou caminho no corpo do template.
6. `children.valid` — conteúdo-modelo por elemento.
7. `determinism.injected` — nenhuma ordenação dependente de `HashMap` no gerador.

Falhas se acumulam em ordem fixa; nenhuma é advisória. O erro devolvido ao chamador segue
`{code, message, reproduce, hint?, retryable?}` e carrega o span do nó.

## Um walker, três saídas

O mesmo passe sobre a AST produz:

- tokens Rust (gerador principal);
- diagnóstico (quando o modo de checagem é solicitado);
- golden de compilação (`trybuild` + snapshot do código gerado normalizado).

Nenhuma saída reconstrói a regra; cada uma chama o mesmo `walk()`.

## Contrato de interpolação

| Posição | Tipo aceito | Mecanismo |
|---|---|---|
| texto | `Msg`, `Text`, `SemanticNode` | `html-auy` escolhe escape |
| atributo | `Href`, `Src`, `Alt`, `Class`, `AttrVal` | tipo carrega regra de escape |
| URL | `LUrl`/`Href` validado | rota literal é validada na macro |
| classe | `CssIdent`/`TwClass` | `css-auy` fechado; string crua não compila |
| markup | tipo explícito de componente | nenhum `Raw`/`|safe`/equivalente |

## Flexibilidade controlada

A AST não é um vocabulário fechado para sempre: ela usa a mesma escada das crates irmãs —
`strict` (default), `policy` (validado no composition root) e `dynamic` (experimental, com ADR).
O que muda é a **origem** do valor; o que não muda é a saída canônica, o escape por contexto
e o determinismo. Ver `13-flexibilidade-controlada.md`.

## Decisões ainda abertas

- Forma concreta da sintaxe (`view!` com tags HTML-like ou construtor com menos açúcar).
- Como componentes do consumidor são descobertos sem registro dinâmico.
- Orçamento de código gerado e limites de monomorphização.

Cada item vira uma decisão em [`02-decisoes.md`](02-decisoes.md) antes da implementação.
