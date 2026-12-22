# 14 — Interatividade SSR-segura

> Rascunho de contrato. Páginas reais terão formulários, requisições e atualizações parciais.
> A pergunta não é "permitir ou não interatividade", e sim **quem constrói o HTML**, **quem
> autoriza a mutação** e **que bytes podem ser cacheados**.

## 1. Princípio

Toda interatividade passa por uma de três portas nomeadas:

```text
form POST     → operação tipada → redirecionamento/resposta completa
action GET    → PartialId fechado → fragmento canônico → swap explícito
server event  → ServerFn<In, Out> tipada → PartialId → patch explícito
```

Nenhuma porta aceita:

- HTML arbitrário do cliente;
- expressão JavaScript em atributo;
- URL livre escolhida pelo navegador;
- `innerHTML`/`outerHTML` direto em dado não confiável;
- estado de sessão dentro de HTML público/cacheável;
- nonce por request no documento cacheável.

Onde o conteúdo é hostil, vale D12: `ExternalFrame` com iframe estrito por padrão.

## 2. Formulários: porta primária

O caminho normal é HTML nativo:

| Elemento | Contrato |
|---|---|
| `<form method="POST">` | operação nomeada no registro fechado; CSRF no corpo; página vira privada |
| `<form method="GET">` | busca/filtro idempotente; query allowlisted; chave de FPC inclui apenas filtros declarados |
| `Field`/`FieldState` | label, help, erro, `aria-*` e `autocomplete` derivados; `FieldState` também tipa `inputmode`, `enterkeyhint`, `spellcheck`, `autocapitalize`, `autocorrect` e `autofocus`, nunca à mão |
| `ShellData::status_id` | move o `id` da região viva persistente (`status` por padrão), sem colidir `id="status"` |
| validação | nativa primeiro; erro do servidor volta com `aria-invalid` e resumo de erro |
| submit | desabilitar apenas depois de submit válido para evitar duplo POST |

O resultado de um POST não é fragmento por padrão: é `303 See Other` para uma página
cacheável, preservando o padrão POST/Redirect/GET e o botão "voltar".

## 3. Ações e partials

Uma ação é uma operação tipada:

```rust
Action::new(
    Operation::AddToCart,
    Method::Post,
    Partial::CartSummary,
    Target::Element(ElementId::Cart),
    Swap::Replace,
)
```

O cliente recebe atributos fechados gerados pela macro, não strings livres:

| Conceito | Tipo gerado | Rejeitado |
|---|---|---|
| verbo | `Method::{Get, Post, Put, Patch, Delete}` registrado | método por string |
| operação | enum de `Operation` do consumidor | URL arbitrária |
| destino | `PartialId` + `ElementId` | seletor CSS livre |
| troca | `Swap::Replace\|BeforeEnd\|AfterBegin\|Delete` | código de swap customizado |
| gatilho | `Trigger::Load\|Submit\|Change\|Intersection` | expressão arbitrária |
| dados | `FormData` tipada ou `ServerFn<In>` | `js:`/`hx-vals="js:"` |

O servidor devolve um `Artifact` de partial: `Rendered` com `Markup`, `CachePlan`, `FocusRegion` e
`PartialId`. Serializar isso em JSON é decisão do framework/adaptador; a template não produz wire
JSON nem escolhe envelope.

O fragmento é renderizado pela mesma AST do documento completo. Nenhuma segunda engine
de template aparece no caminho da resposta parcial.

## 4. ServerFn tipada

`ServerFn<In, Out>` é a ponte entre interação e domínio:

```rust
async fn add_to_cart(input: AddToCart) -> Result<CartSummary, DomainError>;
```

- `In`/`Out` são tipos públicos do contrato, serializáveis de forma canônica.
- A função roda no servidor; o cliente envia dados, não código.
- Autoridade é do adaptador/destino, nunca do atributo HTML.
- Erro é estruturado: `code`, `message`, `reproduce`, `hint?`, `retryable?`.
- O retorno precisa mapear para um `PartialId` registrado; resposta sem partial é erro.

Essa é a versão mais segura do modelo Hono/Leptos: contrato de chamada explícito e
server-side, sem avaliar expressões recebidas do navegador.

## 5. Cliente mínimo, não ausente

A engine não é "zero JavaScript" por dogma. Ela permite um runtime pequeno e fechado,
entregue como asset com hash:

| Responsabilidade | Cliente |
|---|---|
| interceptar submit/click declarados | sim, por atributos gerados |
| enviar FormData para `ServerFn` | sim |
| aplicar `Swap` em elemento destino | sim, por tipos fechados |
| atualizar foco e anunciar região viva | sim |
| avaliar expressão recebida | não |
| construir HTML a partir de template string | não |
| sanitizar HTML hostil | não no runtime da engine; iframe/servidor |
| swap | `parseHTML()` + `replaceChildren()` com Trusted Types quando disponíveis |

O runtime segue CSP `script-src 'self'` e Trusted Types quando disponível. Nenhum
`innerHTML`, `setHTML()` com sanitizador ad hoc ou fallback que avalie código: a única porta é
o nó já produzido no servidor via `parseHTML()` e `replaceChildren()`.

## 6. Segurança

| Ameaça | Defesa |
|---|---|
| XSS por fragmento | fragmento produzido pela mesma AST; nenhum `Raw`; Trusted Types no swap |
| CSRF | token no formulário; GET não muta; origem verificada no adaptador |
| abuso de action | registro fechado de operações; permissão por requisição |
| abertura de sessão em público | POST/private fora do HTML cacheável; `Vary` restrito |
| DOM clobbering | nomes gerados, sem `id` livre do cliente; target tipado |
| erro vazando PII | erro estruturado sem valor sensível; log separado |
| terceiro hostil | D12: iframe estrito; nunca markup confiável por origem |
| `hx-on`/`js:`/avaliação em atributo | rejeitado: vira `new Function` no cliente, CSP quebrada |

## 7. Cache e performance

- Partial GET é cacheável como qualquer GET público: chave por `PartialId + contexto fechado`.
- Partial POST não é cacheado publicamente; pode ter cache privado de curto TTL se o domínio permitir.
- Cabeçalhos: `ETag sha256`, `Cache-Control` por tipo de partial, `Vary: Accept-Encoding`.
- streaming é opcional apenas quando medido; o contrato de partial já resolve a maior parte
  do ganho sem perda de determinismo: sem hidratação, sem VDOM, sem re-render-cliente.
  Hono usa `raw()` e nonce por request; ambos são **rejeitados** aqui porque quebram D5 e
  `ETag` estável.
- foco/região viva são emitidos no fragmento, não calculados por library de UI.

## 8. Prós e contras

### Prós
- HTML permanece artefato; interatividade não vira runtime de template.
- Erro de operação, target e tipo aparece em compilação.
- Cache e `ETag` continuam válidos porque o fragmento é determinístico.
- Acessibilidade nasce do formulário e da região viva, não de biblioteca.

### Contras
- Menos liberdade que Alpine/HTMX puros: não há expressão arbitrária em atributo.
- Exige registrar operações e partials no código; configuração vira contrato.
- Um runtime pequeno ainda precisa ser versionado, auditado e medido.
- Animações complexas e estado rico no cliente ficam fora da porta padrão; precisam de ADR.

## 9. O que observar nas engines analisadas

As trilhas em [`../ref/interactivity/`](../ref/README.md) respondem, com código pinado, como
HonoJS, HTMX4, AlpineJS e Leptos resolvem construção de HTML, swap de partes, server functions,
reatividade e segurança. A tradução final está em
[`15-revisao-plano-interatividade.md`](15-revisao-plano-interatividade.md).

### Emenda — recorte das quatro engines

- **HonoJS/HTMX4**: copiar contrato de swap fechado, fragmentos nomeados e headers tipados;
  rejeitar `raw()`, nonce por request, `hx-on` e filtros `js:`
  ([`../ref/interactivity/hono-htmx-tradeoffs.md`](../ref/interactivity/hono-htmx-tradeoffs.md)).
- **AlpineJS**: rejeitar expressão arbitrária em atributo, `new AsyncFunction`, DOM mutável por
  padrão e `x-html`; o build CSP é uma melhoria, não uma autorização
  ([`../ref/interactivity/alpine-leptos-tradeoffs.md`](../ref/interactivity/alpine-leptos-tradeoffs.md)).
- **Leptos**: copiar `ServerFn<In, Out>` tipada e partials explícitos gerados pela mesma AST;
  rejeitar hidratação obrigatória, ilhas com estado serializado e grafo reativo no cliente como
  default ([`../ref/interactivity/alpine-leptos-tradeoffs.md`](../ref/interactivity/alpine-leptos-tradeoffs.md)).

A porta padrão continua sendo formulário HTML + operação tipada + fragmento canônico.

## Limites

- Nenhuma API foi implementada.
- Formatos de `PartialResponse`, atributos gerados e contrato de `ServerFn` são propostas.
- Nenhuma medição de LCP/INP foi executada; ganhos são propriedades de desenho.
