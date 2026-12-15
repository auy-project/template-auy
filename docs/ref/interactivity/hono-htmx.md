# Hono e HTMX4: interatividade por fragmentos sobre um servidor Web Standards

## Fontes

- `_ref/HonoJS` @ `aa9467bcdbb4fc82e2b94c12d6d7cf2692c432d6` (priorizei `src/`; `dist`/bundles não lidos).
- `_ref/HTMX4` @ `51c3e67bcedc5568b2a968b079888f13aedf4eb7` (priorizei `src/htmx.js`; `dist/htmx.min.js` só confirmado como artefato gerado, não lido linha a linha).
- `www/` de HTMX4 (documentação no mesmo clone) usada apenas para intenção/segurança declarada, nunca como prova de implementação.

## Fronteira de autoridade: dois lados, nenhum runtime compartilhado

Hono é um framework servidor construído sobre Web Standards que roda "em qualquer runtime JavaScript: Cloudflare Workers, Fastly Compute, Deno, Bun, Vercel, AWS Lambda, Lambda@Edge e Node.js" (`_ref/HonoJS/README.md:21`). O ponto de entrada é uma função `fetch(request, env, executionCtx)` que delega a um despachante interno (`_ref/HonoJS/src/hono-base.ts:404-421`). Ou seja, a borda recebe um `Request` e devolve um `Response`; não há estado de template no cliente por conta do Hono.

HTMX4 é o lado cliente: ele lê atributos `hx-*`, emite requisições e troca pedaços do DOM com o HTML que o servidor devolve. A autoridade sobre o HTML final é do servidor — o cliente apenas escolhe *onde* e *como* inserir a resposta (`_ref/HTMX4/src/htmx.js:3818-3868`, `_ref/HTMX4/src/htmx.js:4855-4919`). É uma fronteira explícita: o servidor produz o artefato HTML; o navegador aplica uma operação de troca fechada sobre ele.

## Onde o HTML é construído (Hono)

Há duas vias de construção no Hono, ambas no servidor:

1. **`html` helper** — template tag que percorre os valores interpolados e escapa strings, aceita números, ignora `null`/`boolean`, e trata objetos marcados como já escapados (`_ref/HonoJS/src/helper/html/index.ts:12-59`). O escape é implementado em `escapeToBuffer`, que substitui `"`, `'`, `&`, `<`, `>` (`_ref/HonoJS/src/utils/html.ts:98-135`). A função `raw` é o escape hatch: ela marca a string com `isEscaped = true` para que o renderer a emita sem escapar (`_ref/HonoJS/src/utils/html.ts:40-46`) — é exatamente a fronteira de confiança que `template-auy` já chama de conteúdo autoritativo.

Trecho literal (17 linhas de `_ref/HonoJS/src/helper/html/index.ts:27-43`):

```typescript
      if (typeof child === 'string') {
        escapeToBuffer(child, buffer)
      } else if (typeof child === 'number') {
        ;(buffer[0] as string) += child
      } else if (typeof child === 'boolean' || child === null || child === undefined) {
        continue
      } else if (typeof child === 'object' && (child as HtmlEscaped).isEscaped) {
        if ((child as HtmlEscapedString).callbacks) {
          buffer.unshift('', child)
        } else {
          const tmp = child.toString()
          if (tmp instanceof Promise) {
            buffer.unshift('', tmp)
          } else {
            buffer[0] += tmp
          }
        }
```

2. **JSX + `jsxRenderer`** — o middleware registra um renderer que monta `<!DOCTYPE html>` com `raw`, envolve as crianças no `RequestContext.Provider` e decide entre `c.body(renderToReadableStream(body))` (quando `options.stream`) e `c.html(body)` (`_ref/HonoJS/src/middleware/jsx-renderer/index.ts:58-77`). O escape de atributos e filhos JSX usa o mesmo `escapeToBuffer`, com um ramo explícito para valores já marcados `isEscaped` (`_ref/HonoJS/src/jsx/base.ts:205-262`).

**Streaming:** `renderToReadableStream` resolve callbacks na fase `BeforeStream`, enfileira o HTML inicial e, para cada callback adiado, resolve e enfileira mais bytes — com `onError` por promessa e suporte a `Suspense` (`_ref/HonoJS/src/jsx/streaming.ts:157-204`). Existe também streaming de propósito geral (`stream`) e SSE (`streamSSE`), que fixa `Content-Type: text/event-stream`, `Cache-Control: no-cache` e `Transfer-Encoding: chunked` (`_ref/HonoJS/src/helper/streaming/sse.ts:73-101`). Para `template-auy`, isto é um modelo de *como* emitir cedo e completar depois sem runtime no cliente; o projeto já possui gate SSR determinístico, então o que se copia é o contrato de fases, não o mecanismo de callbacks JS.

## Como a interação chega ao servidor e volta ao DOM (HTMX4)

**Ida.** `processVerbs` percorre a lista `VERBS = ['get', 'post', 'put', 'delete', 'patch']`; para cada atributo `hx-<verbo>` presente, guarda caminho e verbo no dados internos do nó e registra um handler por trigger que chama `issueAjaxRequest` (`_ref/HTMX4/src/htmx.js:2723-2744`, `_ref/HTMX4/src/htmx.js:354`). `getTriggerSpecs` usa `hx-trigger` quando explícito (com cache de parse) e, na ausência, infere por tag: `submit` para `form`, `change` para inputs, `click` no caso geral (`_ref/HTMX4/src/htmx.js:2381-2399`). Filtros de trigger entre `[...]` são compilados com `Function(conditionalSource)()` e passam por `maybeEval` (`_ref/HTMX4/src/htmx.js:2226-2232`).

**Headers de requisição.** `getHeaders` constrói o conjunto `HX-Request`, `HX-Trigger`, `HX-Trigger-Name`, `HX-Target`, `HX-Current-URL` e depois mescla `hx-headers` (`_ref/HTMX4/src/htmx.js:3750-3767`). `hx-vals` e `hx-headers` aceitam JSON por padrão, mas os prefixos `javascript:`/`js:` trocam `parseJSON` por `Function('return (' + str + ')')` (`_ref/HTMX4/src/htmx.js:3971-4013`). `hx-request` configura `timeout`, `credentials` e `noHeaders` via `getValuesForElement(elt, 'hx-request')` (`_ref/HTMX4/src/htmx.js:4510-4533`).

Trecho literal (18 linhas de `_ref/HTMX4/src/htmx.js:3750-3767`):

```javascript
  function getHeaders(elt, target, prompt) {
    /** @type HtmxHeaderSpecification */
    const headers = {
      'HX-Request': 'true',
      'HX-Trigger': getRawAttribute(elt, 'id'),
      'HX-Trigger-Name': getRawAttribute(elt, 'name'),
      'HX-Target': getAttributeValue(target, 'id'),
      'HX-Current-URL': location.href
    }
    getValuesForElement(elt, 'hx-headers', false, headers)
    if (prompt !== undefined) {
      headers['HX-Prompt'] = prompt
    }
    if (getInternalData(elt).boosted) {
      headers['HX-Boosted'] = 'true'
    }
    return headers
  }
```

**Volta.** `handleAjaxResponse` lê headers de resposta: `HX-Trigger`, `HX-Location`, `HX-Refresh`, `HX-Redirect`, `HX-Retarget`, `HX-Reswap`, `HX-Reselect`, `HX-Trigger-After-Swap` e `HX-Trigger-After-Settle` (`_ref/HTMX4/src/htmx.js:4855-4919`). `HX-Retarget` e `HX-Reswap` são a forma como o servidor *reconfigura* a troca — autoridade compartilhada, mas ainda expressa por um conjunto fechado de headers. `hx-swap` é parseado em `getSwapSpecification`: o primeiro token é o estilo (`innerHTML` por padrão) e os demais são modificadores `swap:`, `settle:`, `transition:`, `ignoreTitle:`, `scroll:`, `show:`, `focus-scroll:`; modificador desconhecido gera `logError` (`_ref/HTMX4/src/htmx.js:3818-3868`).

**Parsing do fragmento.** `makeFragment` reescreve `<hx-*>` para `<template hx>`, remove `<head>`, e distingue três formas: documento completo (parseia e toma `doc.body`), `<body>` (parseia sem wrapper) e fragmento parcial (embrulha em `<template>` para maximizar flexibilidade de parsing) — depois normaliza tags `<script>` (`_ref/HTMX4/src/htmx.js:608-641`). A troca `innerHTML` insere os novos nós antes do primeiro filho e remove os antigos (`_ref/HTMX4/src/htmx.js:1774-1785`). Há ainda folhas de troca nomeadas: `template[hx]` com `type="partial"` e elementos `hx-swap-oob` (`_ref/HTMX4/src/htmx.js:1852-1913`).

## Escape, CSP, validação e erro

**HTMX.** `hx-on:*` compila o valor do atributo com `new Function('event', code)` dentro de `maybeEval` (`_ref/HTMX4/src/htmx.js:2945-2965`). `allowEval` começa `true` (`_ref/HTMX4/src/htmx.js:154`), e a documentação do clone lista o que ele desliga: filtros de evento, `hx-on:`, `hx-vals` com `js:` e `hx-headers` com `js:` (`_ref/HTMX4/www/content/docs.md:1670-1681`). A mesma doc recomenda `selfRequestsOnly` e CSP em camadas (`_ref/HTMX4/www/content/docs.md:1670-1715`). Implementação: `verifyPath` compara origens e emite `htmx:validateUrl` para decisão do app (`_ref/HTMX4/src/htmx.js:4166-4177`). CSRF é responsabilidade do backend; o HTMX só transporta o tokenvia `hx-headers` (`_ref/HTMX4/www/content/docs.md:1720-1738`). Erros de sintaxe viram eventos (`htmx:syntax:error`, `htmx:evalDisallowedError`) em vez de exceções fatais (`_ref/HTMX4/src/htmx.js:2226-2235`, `_ref/HTMX4/src/htmx.js:4022-4029`).

**Hono.** O middleware `csrf` nega método não seguro quando `content-type` é de formulário/texto e nem `sec-fetch-site` nem `origin` são permitidos, lançando `HTTPException(403)` (`_ref/HonoJS/src/middleware/csrf/index.ts:138-150`). CORS é middleware separado, com `origin` padrão `*`, preflight `OPTIONS` → `204` e `Vary: Origin` quando a origem é explícita (`_ref/HonoJS/src/middleware/cors/index.ts:100-163`). O `secureHeaders` monta `Content-Security-Policy` a partir de opções tipadas e expõe `NONCE` que gera 16 bytes aleatórios em base64 e os guarda no contexto para reuso na página (`_ref/HonoJS/src/middleware/secure-headers/secure-headers.ts:133-147`, `_ref/HonoJS/src/middleware/secure-headers/secure-headers.ts:18-44`). O `validator` roda a função de validação sobre o alvo da requisição; se ela devolver `Response`, esse é o resultado, senão o valor validado é registrado em `c.req` antes de `next()` — é a fronteira de tipos entre entrada não confiável e handler (`_ref/HonoJS/src/validator/validator.ts:170-183`).

## O que é compilado, runtime e cacheável

- **Runtime Hono:** tudo em `src/` é TS executado na borda; não há etapa de compilação de template no clone, e a função `fetch` é o contrato (`_ref/HonoJS/src/hono-base.ts:415-421`).
- **Runtime HTMX:** `src/htmx.js` é JavaScript de cliente; `dist/htmx.min.js` é o bundle distribuído (confirmado como arquivo, não auditedo linha a linha).
- **Cacheável no Hono:** `etag` gera digest do corpo já produzido e converte em `304` preservando apenas headers de revalidação (`_ref/HonoJS/src/middleware/etag/index.ts:100-133`); `cache` existe como middleware de armazenamento com chave derivada de URL/método/`Vary` (`_ref/HonoJS/src/middleware/cache/index.ts:15-23`). HTMX complementa com cache de histórico no cliente (`historyCacheSize`, `_ref/HTMX4/src/htmx.js:89`).

## Limites

- `não verificado`: `_ref/HTMX4/dist/htmx.min.js` (artefato minificado; a análise usa `src/htmx.js`).
- `não verificado`: comportamento real de `Document.parseHTMLUnsafe` em navegadores específicos e a execução de `<script>` inseridos por `normalizeScriptTags`.
- `não verificado`: adapters concretos de deploy do Hono (`adapters/` no repositório upstream); a afirmação de multi-runtime vem apenas do README.
- Afirmações de intenção de segurança em HTMX vêm de `www/` (documentação no clone), não de testes de penetração; a implementação correspondente é citada onde existe.
- Questões respondidas: (1) interação via `hx-*` → `fetch` Hono → fragmento → swap; (2) HTML construído no servidor (Hono), autoridade de inserção no cliente (HTMX) com override por headers; (3) escape no servidor, `allowEval`/CSP/CSRF no cliente, validação no servidor; (4) runtime em ambos, ETag/cache no servidor; (5) recomendações em `hono-htmx-tradeoffs.md`.
