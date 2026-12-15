# 17 — Fronteira com middleware e roteamento

> Ressalva de escopo: `template-auy` lida com **template de alta segurança, otimização e
> modernidade**, com acessibilidade de ponta e otimização para edge/CDN. Ele **não implementa
> middleware nem roteamento**; apenas expõe contratos que facilitam o uso correto deles.

## 1. O que a engine é e o que não é

| Responsabilidade | Dono | Papel de `template-auy` |
|---|---|---|
| autenticar, autorizar, CSRF, rate limit, sessão | consumidor / framework | fornecer metadados de operação; não decidir permissão |
| casar método e URL com handler | roteador do consumidor | fornecer `Operation`/`Path` tipados; não registrar rota |
| validar corpo/query externo | adaptador do consumidor | fornecer `ServerFn<In, Out>`; não validar request cru |
| renderizar documento/parcial | `template-auy` | fazer isso, com AST selada e saída canônica |
| `ETag`, `Cache-Control`, `Vary`, CSP | adaptador HTTP do consumidor | entregar bytes determinísticos e planos de cache |
| observabilidade/auditoria | consumidor | nomear operação e erro estruturado; não emitir log/PII |

A frase normativa: **middleware decide, AST renderiza, adaptador de resposta publica**.

```text
Request → middleware/roteador do consumidor → dados tipados → view!/AST → bytes canônicos → headers/CDN
```

## 2. O que a engine expõe para facilitar middleware

### Metadado de operação

```rust
Operation::DeleteItem.metadata():
    method: Method::Delete,
    path: Path::Parsed("/items/{id}"),
    permission: Permission::ItemsDelete,
    csrf: Required,
    cache: Private,
    partial: PartialId::ItemRow,
```

Isto é **dado**, não autoridade. O middleware do consumidor lê e aplica. A engine não chama
middleware, não conhece `Principal`, não lê sessão e não decide permissão.

### `ServerFn<In, Out>`

- `In` é o tipo validado pelo adaptador; a engine só o recebe pronto.
- `Out` precisa mapear para um `PartialId` registrado ou para uma página.
- Erro é estruturado: `code`, `message`, `reproduce`, `hint?`, `retryable?`.
- Nenhuma `Request`/`Response` cru entra na AST.

### Plano de cache

A AST produz, junto com os bytes:

```json
{
  "canonical_sha256": "...",
  "cache_class": "public|private|partial_get|mutation",
  "vary": ["Accept-Encoding"],
  "partial_id": "search.results",
  "asset_plan_sha256": "..."
}
```

O adaptador decide os headers finais. A engine fornece um plano determinístico, sem nonce,
sessão, relógio ou id aleatório.

### Erro compatível com middleware

Todo erro da engine segue o envelope AIOA. Isso permite que middleware traduza falha em 400,
403, 422 ou 500 sem inspecionar string de erro.

## 3. Onde a engine não entra

- Não há `Router`, `Route`, `Middleware` ou `Handler` na API pública.
- Não há `Request`, `Response`, `Cookie`, `HeaderMap`, `Session` ou `Principal` na AST.
- Não há `Auth` embutido, nem tabela de permissão, nem política de rate limit.
- Não há detecção de `<form method=post>` por regex no HTML para decidir cache; isso vem do
  metadado de `Operation`.
- Não há escrita de log, telemetria com PII ou auditoria persistente.

Se algum desses tipos aparecer em `template-auy-macros-core`, é erro de fronteira.

## 4. Convenção para o consumidor

O consumidor pode implementar, fora da engine:

```rust
// Conceitual; código do consumidor, não da engine.
route(Operation::CreateItem)
    .middleware(RequireCsrf)
    .middleware(RequireAuth)
    .middleware(Authorize)
    .handler(|input: CreateItemInput| domain::create(input))
    .render(|result| view! { ItemPage { result } });
```

A engine participa apenas em `.render(...)` e no contrato de `Operation`. A ordem dos
middlewares é responsabilidade do consumidor, preferencialmente seguindo a tese AIOA:

```text
autenticação → CSRF/origem → validação → autorização → domínio → render → cache/headers
```

## 5. Por que essa fronteira é boa para edge/CDN

- A resposta é decidida antes da renderização: dados, locale, tema, assets e permissão já
  estão resolvidos.
- O HTML não contém estado de sessão, nonce, relógio ou id gerado.
- `ETag sha256` é estável; `Vary` é restrito a `Accept-Encoding`.
- CDN e service worker podem cachear sem conhecer a engine.
- Um 304 não depende de middleware ter reescrito o corpo.

A otimização de borda é propriedade do **contrato de bytes**, não do roteador.

## 6. Riscos de fronteira

| Risco | Correção |
|---|---|
| middleware escrever HTML | proibido; middleware produz dados/erro |
| AST receber `Request` | proibido; AST recebe DTO/view model |
| autorização ficar só na view | proibido; autorização é pré-render, no adaptador |
| roteador derivar cache por regex no HTML | proibido; usar metadado de `Operation` |
| engine crescer para framework HTTP | rejeitado; nova decisão necessária |

## 7. Relação com decisões anteriores

- AIOA: contrato nomeia a operação; adaptador valida; destino autoriza.
- html-auy/css-auy: o crate não é camada HTTP.
- D14: interatividade por operação tipada e partial nomeado.
- D15: interatividade como costura de primeira classe, mas ainda dentro da engine.
- 14-interatividade-ssr.md: runtime cliente mínimo; nenhuma expressão arbitrária.

## Limites

- Nenhum middleware, roteador, adaptador HTTP ou política de autorização foi implementado.
- Metadados de `Operation`, `Path` e plano de cache são ilustrativos até o protótipo.
- Este documento restringe escopo; não autoriza transformar a engine em framework web.
