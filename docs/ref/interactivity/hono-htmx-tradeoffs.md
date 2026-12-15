# Tradeoffs Hono × HTMX4 para template-auy

## Fontes

- `_ref/HonoJS` @ `aa9467bcdbb4fc82e2b94c12d6d7cf2692c432d6` — `src/` (escape, streaming, middlewares, validação).
- `_ref/HTMX4` @ `51c3e67bcedc5568b2a968b079888f13aedf4eb7` — `src/htmx.js` e `www/content/` (documentação anexa, apenas para intenção declarada).
- Contraparte analisada em `docs/ref/interactivity/hono-htmx.md`; este arquivo é o recorte decisório, não repetição de dossiê.

## Tabela comparativa

| Dimensão | HonoJS (servidor/edge) | HTMX4 (cliente) |
|---|---|---|
| **Onde HTML é construído** | No servidor: `html` interpolação com escape por valor, ou JSX com doctype injetado via `raw` e `renderToReadableStream` quando `stream` ligado (`_ref/HonoJS/src/helper/html/index.ts:12-59`; `_ref/HonoJS/src/middleware/jsx-renderer/index.ts:58-77`). | Não constrói HTML novo: recebe uma string do servidor e a transforma em `DocumentFragment` (`makeFragment`), distinguindo documento, `<body>` e parcial (`_ref/HTMX4/src/htmx.js:608-641`). |
| **Transporte** | `fetch(Request, env, ctx)` → `Response`; `c.html` define `text/html; charset=UTF-8`, `c.body` aceita stream (`_ref/HonoJS/src/hono-base.ts:415-421`; `_ref/HonoJS/src/context.ts:818-829`). | XHR disparado por `hx-get/post/put/delete/patch`, com `hx-trigger` explícito ou inferido (`_ref/HTMX4/src/htmx.js:354`; `_ref/HTMX4/src/htmx.js:2723-2744`; `_ref/HTMX4/src/htmx.js:2381-2399`). |
| **Autoridade** | Dono do conteúdo e dos headers de resposta; `validator` registra dados validados no request antes de `next()` (`_ref/HonoJS/src/validator/validator.ts:170-183`). | Dono da *operação de troca*: `hx-target`/`hx-swap` no cliente, mas `HX-Retarget`/`HX-Reswap`/`HX-Reselect` permitem ao servidor reconfigurar a troca (`_ref/HTMX4/src/htmx.js:4912-4919`; `_ref/HTMX4/src/htmx.js:4973-4982`). |
| **Escape / CSP** | Escape obrigatório em `escapeToBuffer` (`" ' & < >`); `raw()` marca conteúdo confiável; `secureHeaders` gera CSP tipada e `NONCE` reutilizável via contexto (`_ref/HonoJS/src/utils/html.ts:98-135`; `_ref/HonoJS/src/utils/html.ts:40-46`; `_ref/HonoJS/src/middleware/secure-headers/secure-headers.ts:133-147`). | `allowEval` desliga `hx-on:`, filtros, `js:` de `hx-vals`/`hx-headers` — é a única chave CSP do cliente; `allowScriptTags` e `selfRequestsOnly` complementam (`_ref/HTMX4/src/htmx.js:154`; `_ref/HTMX4/www/content/docs.md:1670-1681`). |
| **Validação** | Middleware `csrf` (origem/`sec-fetch-site`) e `validator` (tipo do valor + `Response` como resposta de erro); CORS separado (`_ref/HonoJS/src/middleware/csrf/index.ts:138-150`; `_ref/HonoJS/src/validator/validator.ts:170-183`; `_ref/HonoJS/src/middleware/cors/index.ts:100-163`). | `verifyPath` compara origem e delega decisão ao evento `htmx:validateUrl`; CSRF é transportado, não decidido, via `hx-headers` (`_ref/HTMX4/src/htmx.js:4166-4177`; `_ref/HTMX4/www/content/docs.md:1720-1738`). |
| **Cache** | `etag` gera digest do corpo já pronto e devolve `304` com headers de revalidação; `cache` deriva chave de URL, método e `Vary` (`_ref/HonoJS/src/middleware/etag/index.ts:100-133`; `_ref/HonoJS/src/middleware/cache/index.ts:15-23`). | `historyCacheSize` guarda HTML no cliente (`default 10`), o que exige `HX-History-Restore-Request` para miss (`_ref/HTMX4/src/htmx.js:89`; `_ref/HTMX4/src/htmx.js:3363-3372`). |

## Recomendações para template-auy

1. **Copiar: contrato de swap fechado.** Manter um enum explícito de operações (`innerHTML`, `outerHTML`, `beforeend` etc. como conceito, não como string livre vinda do cliente) e rejeitar modificadores desconhecidos — o HTMX faz exatamente isso ao parsear `hx-swap` e chamar `logError` para lixo (`_ref/HTMX4/src/htmx.js:3829-3864`). Em Rust isso vira enum serializado, nunca `String` aceita de qualquer fonte.

2. **Copiar: fragmentos nomeados.** O parcial `template[hx type=partial]` com `hx-target`/`hx-swap` próprios e o mecanismo `hx-swap-oob` permitem que uma única resposta atualize múltiplos destinos sem JSON de estado (`_ref/HTMX4/src/htmx.js:1852-1913`). `template-auy` já tem SemanticNode e artefato HTML como saída: nomear fragmentos no gate é mais barato que inventar um protocolo JSON paralelo.

3. **Copiar: headers tipados de requisição/resposta.** O conjunto `HX-Request`, `HX-Trigger`, `HX-Target`, `HX-Current-URL` e os de resposta (`HX-Retarget`, `HX-Reswap`, `HX-Trigger-After-Swap`) é um contrato pequeno e inspecionável (`_ref/HTMX4/src/htmx.js:3750-3767`; `_ref/HTMX4/www/content/reference.md:114-124`). Traduzir para `struct` Rust com validação na fronteira; evitar cabeçalho interpretado como CSS/JS arbitrário sem validação de sintaxe.

4. **Copiar: escape por valor + `raw` explícito.** O par `escapeToBuffer`/`raw` separa dado de HTML autoritativo sem runtime (`_ref/HonoJS/src/utils/html.ts:40-46`; `_ref/HonoJS/src/utils/html.ts:98-135`). Corresponde à fronteira de autoridade do projeto: escapar por padrão e só marcar como HTML seguro o que passou pelo gate.

5. **Copiar: CSP por nonce com escopo por requisição.** `NONCE` gera valor por contexto e o middleware o aplica aos headers antes de `next()` (`_ref/HonoJS/src/middleware/secure-headers/secure-headers.ts:133-147`; `_ref/HonoJS/src/middleware/secure-headers/secure-headers.ts:224-233`). Como `template-auy` exige CSP sem inline, copiar o *modelo* (nonce por resposta, não global) e aplicar aos scripts externos permitidos, sem reintroduzir inline.

6. **Rejeitar: `hx-on` arbitrário.** O valor vira `new Function('event', code)` (`_ref/HTMX4/src/htmx.js:2945-2965`), o que é inline JavaScript controlado pelo HTML — incompatível com CSP sem inline e com determinismo do artefato. Se algum comportamento for necessário, deve vir de um controlador externo e versionado, não de atributo escrito no template.

7. **Rejeitar: filtros `js:`/`javascript:` em `hx-vals`, `hx-headers`, `hx-request` e filtros de trigger.** Todos esses caminhos usam `Function(...)` e só são contornáveis com `allowEval=false` (`_ref/HTMX4/src/htmx.js:3985-4006`; `_ref/HTMX4/src/htmx.js:2226-2232`; `_ref/HTMX4/www/content/docs.md:1674-1681`). Aceitar dados por `js:` reintroduz eval e abre XSS a partir de conteúdo gerado (`_ref/HTMX4/www/content/attributes/hx-vals.md:65-70`). Em `template-auy`, valores de request devem ser dados JSON validados no servidor.

8. **Rejeitar: HTML cru por valor e carga de estado implícita no cliente.** `raw()` do Hono e o cache de histórico do HTMX são poderosos, mas transformam confiança em propriedade global: basta um valor marcado errado ou um HTML velho no `localStorage` para burlar o determinismo (`_ref/HonoJS/src/utils/html.ts:40-46`; `_ref/HTMX4/src/htmx.js:89`; `_ref/HTMX4/src/htmx.js:3363-3382`). Manter conteúdo confiável como tipo explícito no AST e revalidar respostas restauradas; ETag determinístico do servidor continua sendo a única fonte de verdade (`_ref/HonoJS/src/middleware/etag/index.ts:100-133`).

## Limites

- `não verificado`: execução real de scripts inseridos por `normalizeScriptTags`, política efetiva de CSP em produção e adapters de deploy do Hono.
- `não verificado`: `dist/htmx.min.js` (bundle não lido linha a linha); a implementação auditada é `src/htmx.js`.
- As recomendações são juízos de arquitetura para `template-auy`, não propriedades observáveis dos sistemas; cada uma está ancorada em uma citação verificável, mas a decisão em si é derivada.
