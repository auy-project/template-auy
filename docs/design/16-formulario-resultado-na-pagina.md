# 16 — Rascunho conceitual: formulário com resultado na própria página

> Cenário: uma página com formulário; o resultado deve aparecer nela. Primeiro sem JavaScript;
> depois com a menor extensão possível para verbos, autenticação e ações.

## 1. HTML puro é o default

O navegador já sabe fazer isso. Não precisamos de runtime para "traduzir dados".

```rust
// Ilustrativo: API ainda não implementada.
view! {
    Page {
        h1 { M::SearchTitle }
        Form::open(Operation::Search, Method::Get) {
            Field::new("q", Label::msg(M::Query))
            Button::submit(M::Search)
        }
        Match::result(&results) {
            Ok(list) => Partial::render(PartialId::SearchResults, list),
            Err(err) => ErrorSummary::new(err),
        }
    }
}
```

O código gerado é equivalente a:

```html
<main id="main">
  <h1>Busca</h1>
  <form action="/search" method="get">
    <label for="q">Termo</label>
    <input id="q" name="q" type="search" autocomplete="off">
    <button type="submit">Buscar</button>
  </form>
  <section id="partial-search-results" aria-live="polite">
    <!-- resultados ou resumo de erro, renderizados no servidor -->
  </section>
</main>
```

Fluxo:

1. o usuário envia o formulário;
2. o servidor valida a query contra um DTO;
3. a operação é executada no domínio;
4. a **mesma AST** renderiza a página completa com o resultado;
5. o navegador faz navegação normal; foco e histórico continuam corretos;
6. GET é cacheável com query allowlisted; `ETag sha256` muda só quando o corpo muda.

Para mutações, o padrão é POST → 303 → GET. Sem JavaScript, o resultado aparece na página
de destino. Isto é muito mais barato e mais seguro que um swap.

## 2. Quando o resultado precisa "sem sair da página"

Se a experiência exigir manter o contexto visual, entra o partial. Ainda sem escrever JS:

```rust
Form::open(Operation::Search, Method::Get)
    .target(ElementId::SearchResults)
    .swap(Swap::Replace)
    .trigger(Trigger::Submit)
```

A macro emite atributos fechados que o runtime mínimo entende:

```html
<form action="/search" method="get"
      data-auy-action="search"
      data-auy-target="partial-search-results"
      data-auy-swap="replace">
```

O servidor responde um fragmento canônico com o mesmo conteúdo que a página completa usaria:

```json
{
  "partial": "search.results",
  "html": "<ul>...</ul>",
  "etag": "sha256:...",
  "focus": "first-result",
  "status": "ok"
}
```

Regras:

- partial é gerado pela mesma AST do documento; nunca por outra engine;
- `data-auy-*` é contrato fechado, não atributo livre;
- o runtime aplica `Swap::Replace` em `ElementId` registrado;
- foco vai para o primeiro resultado; região viva anuncia a mudança;
- nenhum HTML do cliente é confiável; nenhuma expressão é avaliada.

## 3. Verbos e URL

A URL não é escolhida pelo template; ela vem do registro de operações:

```rust
Operation::Search       → Method::Get,    Path::Fixed("/search")
Operation::CreateItem   → Method::Post,   Path::Fixed("/items")
Operation::ReplaceItem  → Method::Put,    Path::Parsed("/items/{id}")
Operation::DeleteItem   → Method::Delete, Path::Parsed("/items/{id}")
```

- `Path::Fixed` é literal validado em compilação.
- `Path::Parsed` aceita apenas parâmetros tipados (`Id`, `Slug`, `Locale`).
- Nenhum `href`/`action` montado por concatenação de string no template.
- POST/PUT/PATCH/DELETE exigem CSRF e autorização por requisição.
- GET é idempotente e entra na chave de cache somente por filtros allowlisted.

Quando o navegador não suporta PUT/DELETE em `<form>` — hoje, na prática, ele não suporta —
a engine usa `Form::method_override(Method::Put)` com um campo oculto tipado processado no
servidor. O cliente nunca escolhe o método por string.

## 4. Autenticação e autorização

O template não autentica. Ele só declara a operação:

```rust
Form::open(Operation::DeleteItem)
    .requires(Permission::ItemsDelete)
```

Antes da operação:

1. middleware identifica o usuário;
2. adaptador verifica CSRF, Origem/`Sec-Fetch-Site` e sessão;
3. permissão é checada por requisição;
4. o domínio executa e devolve resultado tipado;
5. o erro é estruturado, sem ecoar segredo.

Páginas autenticadas não entram em FPC público. Podem ter cache privado de curto TTL, mas
nunca nonce por request no HTML cacheável, nunca token CSRF em GET público.

## 5. Onde entra JavaScript

JavaScript entra como **asset externo com hash**, não como inline:

```html
<script type="module" src="/assets/auy-client.a1b2c3.js"></script>
```

Ele faz apenas o que o navegador não faz:

| Faz | Não faz |
|---|---|
| interceptar submits com `data-auy-action` | avaliar expressão em atributo |
| `fetch` para `Path` registrado | escolher URL livre |
| aplicar `Swap` fechado | montar HTML por template string |
| mover foco e atualizar região viva | sanitizar HTML hostil |
| usar `setHTML()`/Trusted Types quando disponível | escrever `innerHTML` direto |

CSP permanece `script-src 'self'`; `require-trusted-types-for 'script'` entra primeiro em
`Content-Security-Policy-Report-Only` e depois em enforcement quando os sinks estiverem
migrados. Nenhum `unsafe-inline`, `unsafe-eval`, nonce por request ou `hx-on`.

## 6. Exemplo completo em três camadas

```text
view! (código)  →  Form::open(Operation::CreateItem)
servidor        →  valida DTO + CSRF + permissão + domínio
resposta        →  303 para /items/{id}  (sem JS)
                   ou PartialResponse  (com runtime mínimo)
```

O resultado final é o mesmo HTML canônico nos dois caminhos. Essa é a propriedade que
importa: o partial não é uma visão paralela do documento; é uma projeção dele.

## 7. Gates

- `form.method_closed`: método fora de `Method` falha em compilação.
- `path.registered`: URL fora do registro falha em compilação.
- `partial.equivalent`: HTML do partial é subconjunto do documento equivalente.
- `csrf.present`: POST/PUT/PATCH/DELETE sem CSRF falha.
- `permission.declared`: operação protegida sem permissão falha.
- `client.no_eval`: nenhum `eval`, `new Function`, `hx-on` ou `js:` no runtime.
- `focus.preserved`: swap sem destino de foco/região viva falha.
- `cache.partial`: GET parcial sem `ETag`/`Cache-Control` coerente falha.

## Limites

- Código Rust e atributos `data-auy-*` são ilustrativos; a API ainda não existe.
- Nenhum runtime, fetch ou navegador foi executado neste rascunho.
- GET com resultado na própria página ainda depende de decisão de UX: navegação completa é o
  default; partial é otimização opcional e medida.
