# Alpine e Leptos: interatividade comparada e recorte para template-auy

## Fontes

- `_ref/AlpineJS`, commit `5e024b4aa33a39cbbc3cafbf5d52cf2e3be2d040`: `packages/alpinejs/src/evaluator.js`, `packages/alpinejs/src/reactivity.js`, `packages/alpinejs/src/mutation.js`, `packages/alpinejs/src/directives.js`, `packages/alpinejs/src/directives/x-data.js`, `x-on.js`, `x-text.js`, `x-html.js`, `x-show.js`, `packages/csp/src/index.js`, `packages/csp/src/parser.js`, `packages/csp/src/directives/x-html.js`.
- `_ref/Leptos`, commit `d559fe37e6d66e9b7827191eb2cab04466654531`: `leptos/src/lib.rs`, `leptos/src/mount.rs`, `leptos/src/suspense_component.rs`, `leptos/src/nonce.rs`, `leptos_macro/src/view/mod.rs`, `leptos_macro/src/component.rs`, `reactive_graph/src/signal.rs`, `reactive_graph/src/effect/effect.rs`, `server_fn/src/lib.rs`, `server_fn/src/codec/mod.rs`, `server_fn/src/client.rs`, `server_fn_macro/src/lib.rs`, `leptos_server/src/resource.rs`, `tachys/src/view/mod.rs`, `tachys/src/view/strings.rs`, `tachys/src/ssr/mod.rs`, `tachys/src/html/islands.rs`, `tachys/src/renderer/dom.rs`.
- Não verificado: testes, benchmarks, integrações HTTP concretas de Leptos, plugins de Alpine e execução em navegador. Os dossiês por sistema (`alpine.md`, `leptos.md`) contêm os trechos literais que fundamentam cada linha da tabela.

## 1. Quadro comparativo

| Eixo | Alpine | Leptos |
|---|---|---|
| **Modelo reativo** | `reactive()` injetável (padrão `@vue/reactivity`) sobre objeto avaliado de `x-data`, com efeitos por elemento e cleanup em `_x_effects` (`_ref/AlpineJS/packages/alpinejs/src/reactivity.js:31-66`; `_ref/AlpineJS/packages/alpinejs/src/directives/x-data.js:53-66`) | grafo de sinais/efeitos/memos em Rust com `Owner` como dono do ciclo de vida; efeitos não devem sincronizar estado interno (`_ref/Leptos/reactive_graph/src/signal.rs:27-38`; `_ref/Leptos/reactive_graph/src/effect/effect.rs:19-34`) |
| **Onde o HTML nasce** | No servidor/arquivo como entrada; mutações em `textContent`/`innerHTML`/`style` no cliente por diretiva (`_ref/AlpineJS/packages/alpinejs/src/directives/x-html.js:10-16`) | Em `RenderHtml::to_html` e variantes de stream, tipadas e com marcadores; no cliente, `<template>` + hidratação (`_ref/Leptos/tachys/src/view/mod.rs:241-254`; `_ref/Leptos/tachys/src/view/mod.rs:196-207`) |
| **Runtime cliente** | Obrigatório: `new AsyncFunction` com `with(scope)`, pilha de proxies, `MutationObserver` em todo o `document` (`_ref/AlpineJS/packages/alpinejs/src/evaluator.js:92-108`; `_ref/AlpineJS/packages/alpinejs/src/mutation.js:49-57`) | WASM opcional no modo MPA; quando presente, grafo reativo, `Cursor`/`PositionState`, `add_event_listener` e scripts de hidratação/ilha (`_ref/Leptos/leptos/src/mount.rs:21-49`; `_ref/Leptos/leptos/src/hydration/island_script.js:64-74`) |
| **CSP** | Build padrão viola `unsafe-eval`; build CSP troca o avaliador por AST restrito, proíbe `iframe`/`script` e desliga `x-html` (`_ref/AlpineJS/packages/csp/src/index.js:1-8`; `_ref/AlpineJS/packages/csp/src/directives/x-html.js:4-6`) | Escape em compile time e em `RenderHtml`; scripts de streaming aceitam nonce gerado no servidor (`_ref/Leptos/leptos_macro/src/view/mod.rs:398-417`; `_ref/Leptos/leptos/src/nonce.rs:5-11`) |
| **Progressão** | HTML já é útil antes do JS, mas toda interatividade depende do runtime; não há contrato de ida ao servidor (`x-fetch` não existe na árvore lida) | SPA/MPA/progressivo com o mesmo código; `<a>`/`<form>` funcionam antes do WASM; ilhas são explícitas (`_ref/Leptos/leptos/src/lib.rs:3-13`; `_ref/Leptos/tachys/src/html/islands.rs:9-17`) |
| **Custo** | Baixo peso de conceito, alto custo de segurança: avaliação arbitrária, observador global, erros em runtime (`_ref/AlpineJS/packages/alpinejs/src/utils/error.js:19-27`) | Alto custo de compilação e de bundle WASM; `ServerFn` serializa com codecs, `StreamBuilder`/`Suspense` adicionam marcadores e scripts (`_ref/Leptos/server_fn/src/codec/mod.rs:1-15`; `_ref/Leptos/tachys/src/ssr/mod.rs:259-273`) |

Leitura da tabela: os dois sistemas resolvem o mesmo problema com fronteiras diferentes. Alpine coloca a autoridade na expressão do atributo e usa o DOM como registro de estado; Leptos coloca a autoridade no tipo da view e no `ServerFn`, e usa o DOM como projeção de um grafo reativo.

## 2. Oito recomendações para template-auy

### R1 — Copiar o contrato de `ServerFn` tipado, não o `fetch` solto

Adotar, para cada operação de servidor, uma declaração com `PATH` único, cliente/servidor/protocolo explícitos, `Output` e `Error` tipados, `run_body` compilado condicionalmente e codec de request/response (`_ref/Leptos/server_fn/src/lib.rs:222-234`; `_ref/Leptos/server_fn_macro/src/lib.rs:691-708`). O pipeline de sete etapas de `_ref/Leptos/server_fn/src/codec/mod.rs:1-9` é o contrato a reproduzir: serializar → enviar → desserializar → executar → serializar → responder → desserializar. **Copiar.**

### R2 — Preservar a fronteira de autoridade do servidor

Leptos alerta que server function é endpoint público e que o autor deve sanitizar o que retorna (`_ref/Leptos/server_fn/src/lib.rs:66-69`). Em template-auy, a fronteira AIOA já é o servidor: nenhum dado sigiloso pode entrar no HTML e nenhuma mutação pode ser decidida no cliente. **Copiar** a explicitação do erro (`ServerFnErrorErr::Request`/`Serialization`/`Deserialization`, `_ref/Leptos/server_fn/src/error.rs:38-56`) como partes do contrato AIOA.

### R3 — Copiar ilhas e partials explícitos, não hidratação global

`<leptos-island data-component="..." data-props="...">` delimita exatamente o que recebe comportamento (`_ref/Leptos/tachys/src/html/islands.rs:9-17`, `:48-61`) e o script só hidrata os nós encontrados (`_ref/Leptos/leptos/src/hydration/island_script.js:49-63`). Para template-auy, o equivalente é uma região marcada no HTML compilado, com contrato de dados fechado e ETag próprio; o resto do documento permanece artefato. **Copiar** o mecanismo explícito; **rejeitar** `hydrate_body` como caminho padrão (`_ref/Leptos/leptos/src/mount.rs:21-30`).

### R4 — Rejeitar avaliação arbitrária de expressão em atributo

`new AsyncFunction(... 'with (scope) { ... }')` torna cada atributo um programa com acesso ao escopo, e o memo por string não é validação (`_ref/AlpineJS/packages/alpinejs/src/evaluator.js:92-108`, `:72-77`). Mesmo o build CSP é uma lista de negações — `constructor`, `setHTML`, `appendChild` — e não uma prova de segurança (`_ref/AlpineJS/packages/csp/src/parser.js:20-31`). template-auy deve aceitar apenas expressões da sua própria AST, convertidas em tokens Rust no build. **Rejeitar.**

### R5 — Rejeitar DOM mutável por padrão e `innerHTML` como atualização

`x-html` destrói filhos, atribui `innerHTML` e reinicializa a subárvore; `x-show` escreve `style.display`; `x-text` escreve `textContent`, todas dentro de `mutateDom` (`_ref/AlpineJS/packages/alpinejs/src/directives/x-html.js:10-16`; `_ref/AlpineJS/packages/alpinejs/src/directives/x-show.js:11-24`). O `MutationObserver` global reage a mudanças em qualquer nó do documento (`_ref/AlpineJS/packages/alpinejs/src/mutation.js:49-57`). template-auy deve tratar HTML como artefato imutável: troca de região por substituição validada, com ETag estável, não por escrita incremental. **Rejeitar.**

### R6 — Copiar escape resolvido antes do runtime

Leptos escapa literais no macro e valores dinâmicos em `RenderHtml` (`_ref/Leptos/leptos_macro/src/view/mod.rs:398-417`; `_ref/Leptos/tachys/src/view/strings.rs:64-77`). Isso casa com a filosofia auy: escape é decisão de compilação/geração, não callback registrado em runtime. **Copiar**, com a ressalva de que o nonce de `script` inline (`_ref/Leptos/leptos/src/nonce.rs:5-11`) só é necessário se template-auy admitir script inline — o que a política de CSP sem inline do projeto recomenda **rejeitar**, usando streaming sem `<script>` de substituição (`_ref/Leptos/tachys/src/ssr/mod.rs:299-313`).

### R7 — Rejeitar hidratação obrigatória; adotar streaming com marcadores apenas onde necessário

Em Leptos, `hydrate::<true>` espera HTML prévio e marcadores de posição (`_ref/Leptos/leptos/src/mount.rs:86-94`; `_ref/Leptos/tachys/src/view/strings.rs:64-76`). Para template-auy, a página deve ser completa e navegável sem WASM/JS; a atualização acontece por troca de partial/ilha. O que vale copiar é o formato de chunk — `Sync`/`Async`/`OutOfOrder` (`_ref/Leptos/tachys/src/ssr/mod.rs:259-273`) — e o fallback com marcadores (`_ref/Leptos/leptos/src/suspense_component.rs:486-502`), desde que sem script inline.

### R8 — Copiar a disciplina de erro e de propriedade, não o modelo de grafo no cliente

Efeitos de Leptos param quando o `Owner` é disposado e a documentação desaconselha escrever sinais dentro deles (`_ref/Leptos/reactive_graph/src/effect/effect.rs:19-34`); Alpine liga efeitos e listeners ao elemento e os libera no cleanup (`_ref/AlpineJS/packages/alpinejs/src/reactivity.js:55-66`; `_ref/AlpineJS/packages/alpinejs/src/directives/x-on.js:17-21`). A lição para template-auy é: toda interatividade tem dono explícito e duração delimitada. **Copiar** essa disciplina de ciclo de vida e a tipagem de erro; **rejeitar** a necessidade de um grafo reativo no cliente — o estado permanece no servidor e a atualização é um partial explícito.

## Limites

- Não verificado: custos numéricos, tamanho de bundle, medições de CSP ou comportamento real em navegador; a tabela compara mecanismos lidos no código-fonte, não benchmarks.
- Não verificado: detalhes da arquitetura AIOA além da filosofia resumida no escopo da tarefa; nenhum outro arquivo do projeto foi usado como fonte normativa.
- Não verificado: se as APIs de `ServerFn` ou de ilhas mudam nas integrações HTTP concretas de Leptos (`integrations/` não foi lido), nem se os plugins de Alpine oferecem requisições fora do core (plugin `persist`/`history` não lidos).
- Não verificado: aplicação prática das recomendações em `src/` de template-auy — este documento é um recorte de referência, não uma implementação.
