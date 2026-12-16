# 18 — Comparativo, custo e benefício em projeto real

> Este documento resume onde `template-auy` se encaixa, o que ganha e o que custa em relação
> às referências lidas. Não é benchmark; é decisão de arquitetura ancorada no código e nos
> contratos já documentados. O quadro canônico de diferenciais está em
> [`21-panorama-final.md`](21-panorama-final.md) §4; este é contexto histórico de custo/benefício.

## 1. Quadro comparativo

| Sistema | Como gera HTML | Interatividade | Segurança | Cache/edge | Prós | Contras para um projeto novo |
|---|---|---|---|---|---|---|
| **Blade/Maxima** | runtime PHP, components e partials | `@if`, `@foreach`, `@php`, HTMX-like fora do núcleo | escape `{{ }}`, `{!! !!}` auditado por convenção; middleware fora | FPC forte, ETag, CSP sem inline; bom | ecossistema maduro, produtividade, já provado em produção | lógica na view, erro tarde, corpo dependente de tudo que middleware injeta, 555 templates e 561 `@php` |
| **Askama** | compila template Rust → tokens → `Display` | basicamente ausente; dados no template | escape por tipo/`HtmlSafe`; sem runtime | bom AOT, mas herança/include por arquivo | erro em compilação, integração Rust natural | herança/include e escaper por sufixo; não cobre partials, SEO e assets do Maxima |
| **JSX/React** | VDOM, `jsx()` + hidratação | estado no cliente, eventos | depende de React/CSP; escape no renderer | SSR possível, mas hidratação e bundle | excelente UX rica e ecossistema | runtime, VDOM, hidratação, bundle, INP e complexidade; contrário ao artefato auy |
| **HonoJS** | `html`/JSX no servidor/edge | handlers, streaming, SSE | escape por valor, middleware de CSRF/CSP; `raw()` e nonce por request | ETag/cache nativos, edge-first | simples, rápido, bom contrato de request/response | `raw()` e nonce quebram ETag estável; JS no servidor, não Rust |
| **HTMX4** | HTML parcial vindo do servidor | `hx-*`, swap no cliente | `allowEval`, CSRF por header; `hx-on`/`js:` usam `new Function` | depende do servidor; fragmentos cacheáveis quando bem gerados | pouca JS, bom modelo de partials | autoridade de troca no cliente; expressões arbitrárias; sem garantia de compilação |
| **AlpineJS** | HTML no servidor + mutação no cliente | `x-data`, `x-on`, proxy | CSP build restrito; padrão usa `AsyncFunction`, `x-html` | não melhora cache por si | leve e produtivo para ilhas | avaliação em atributo, DOM mutável, cleanup manual, risco CSP |
| **Leptos** | view compilada → HTML/WASM | sinais, `ServerFn`, ilhas, hidratação | escape no macro, nonce integrado; tipado | SSR/streaming com marcadores | `ServerFn` tipada e ilhas explícitas | hidratação/WASM por padrão, bundle, modelo reativo no cliente |
| **template-auy (proposta)** | AST selada → tokens Rust → HTML canônico | formulário, `Action`, `PartialId`, `ServerFn` | sem `Raw`, CSP estático, Trusted Types no swap, autoridade no servidor | ETag deterministicamente estável, FPC/edge/CDN sem nonce | erro em compilação, bytes previsíveis, SEO/A11y por contrato, flexibilidade controlada | API nova, custo de DTOs e registro de operações, sem ecossistema ainda |

Leitura da tabela: a proposta pega de Askama a compilação, de HTMX o partial nomeado, de Leptos o `ServerFn`, de Hono a clareza da fronteira request/response, e rejeita o que torna o corpo imprevisível (`raw()`, nonce, `eval`, hidratação global).

## 2. Onde a engine se encaixa melhor

O encaixe ideal é uma **camada de renderização SSR dentro de um projeto novo**, entre o domínio e o adaptador HTTP:

```text
domínio/casos de uso (tipados)
        ↓ DTO/view model
    view!/AST  ← template-auy
        ↓ HTML canônico + PartialResponse + plano de cache
adaptador HTTP / middleware / roteador do consumidor
        ↓
CDN / edge / navegador
```

Ela não substitui framework, router, middleware, CMS, service de SEO ou serviço de mídia. Ela torna a **produção do HTML** rigorosa o suficiente para que todas essas camadas possam confiar nos bytes.

### Adequado

- páginas públicas com FPC, `304`, SEO e a11y exigentes;
- portais com formulários e buscas onde resultado deve aparecer na página;
- projetos Rust que querem SSR sem VDOM/hidratação;
- ambientes edge/CDN com CSP rígida e cache compartilhado;
- produtos onde erro em compilação vale mais que liberdade em runtime.

### Não adequado

- SPA com estado complexo no cliente;
- editor visual que precisa mudar template sem recompilar;
- HTML de terceiros arbitrário sem possibilidade de iframe;
- projetos que precisam de hot reload de markup em produção;
- Equipes sem disciplina de DTO/contrato — a rigidez vira atrito.

## 3. Custo

| Custo | Natureza | Mitigação |
|---|---|---|
| DTOs e view models explícitos | desenho e código | registrar uma vez por operação; reutilizar em partial e documento |
| Registro de `Operation`/`PartialId`/`Swap` | configuração como contrato | gerador/spec versionada; erro com opções válidas |
| Curva de sintaxe Rust | pessoas | começar com 1 shell + 5 componentes |
| Build maior (AST, codegen, golden, trybuild) | CI | núcleo separado da proc-macro; paralelizar crates |
| Sem escape hatch de markup cru | produto | iframe estrito e `TrustedMarkup` registrado (D12) |
| Runtime cliente mínimo ainda existe | bundle | asset único com hash; sem eval; medir antes de ampliar |
| Primeira integração com middleware/roteador | infraestrutura | usar os metadados de `Operation` e plano de cache; nada de framework embutido |

O custo é real: a engine troca flexibilidade imediata por previsibilidade. Ela só compensa quando cache, SEO, segurança e a11y são requisitos fortes.

## 4. Ganho

| Ganho | Onde aparece |
|---|---|
| erro antes do deploy | elemento, atributo, tipo, partial e operação |
| `ETag` estável | corpo canônico; sem nonce/sessão/relógio |
| FPC e CDN confiáveis | chave por contexto fechado; invalidação por módulo |
| CSP mais forte | sem inline, sem eval, Trusted Types no swap |
| SEO determinístico | `@graph`, canonical/hreflang na mesma AST |
| A11y por contrato | `SemanticNode`, `Field`, foco e região viva no partial |
| INP menor | nenhum VDOM; cliente só aplica patches nomeados |
| auditoria mais fácil | erro estruturado e golden, sem lógica escondida em `@php` |

O ganho central não é "escrever menos HTML". É **diminuir o número de decisões implícitas** que afetam segurança, cache e acessibilidade.

## 5. Veredito

Para um projeto novo que queira alcançar o nível do Maxima sem herdar o passivo do Blade, `template-auy` deve ser adotado como **camada de renderização**, não como framework.

Comece pequeno:

1. `view!` + AST + golden/`trybuild`;
2. `Page` + `ETag` + `304`;
3. formulário + partial nomeado;
4. `ServerFn` + autorização no adaptador;
5. assets e SEO;
6. minificação só depois de medição.

Se o projeto não tiver requisito forte de cache/edge/a11y/segurança, o custo pode não valer a pena. Se tiver, a engine paga o custo ao eliminar uma classe inteira de erros que hoje são descobertos em produção.

## Limites

- Nenhum benchmark de compilação, render, TTFB, INP ou tamanho de bundle foi executado.
- A tabela compara mecanismos lidos no código e contratos de planejamento, não medidas.
- Este documento não autoriza mudança no public-v7.
