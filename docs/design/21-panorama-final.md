# 21 — Panorama final de template-auy

> Resumo executivo depois da revisão das especificações 00–20. Não é fonte normativa:
> [`../../MODULE.md`](../../MODULE.md) prevalece e
> [`../implementation/README.md`](../implementation/README.md) é a sequência executável.
> Não há benchmark neste documento.

## 1. A definição mais curta

`template-auy` é um **gate de renderização SSR compilado**: componentes Rust descrevem a página, uma AST selada valida a descrição, o gerador emite HTML canônico, e o resultado chega ao adaptador HTTP com metadados determinísticos de `ETag`, cache, assets, SEO e interação.

A meta não é "escrever HTML com mais facilidade". É transformar produção de HTML em um contrato verificável antes do deploy.

```text
DTOs tipados (já validados pelo consumidor)
        ↓
view! / AST / validadores / codegen
        ↓
HTML canônico + PartialResponse + CachePlan + AssetPlan + SeoData
        ↓
adaptador HTTP / middleware / roteador / CDN
        ↓
navegador
```

A engine para na fronteira da renderização. Ela não decide autoridade, não lê request, não implementa rota e não escreve header final.

## 2. Como deve ser usado

### 2.1 Três formas de autoria

1. **Template individual** — uma view local, com dados tipados, sem registro global.

```rust
let view = view! {
    section {
        h1 { M::Title }
        p { M::Description }
    }
};
```

2. **Componente** — struct/função Rust com props tipadas, usada como qualquer código Rust.

```rust
view! {
    ArticleCard { title: M::Title, summary: M::Summary, href: Href::fixed("/noticias/1") }
}
```

3. **Shell com slots** — composição de página com `Page`, `PortalShell`/`CmsShell`, slots nomeados e pilha ordenada de widgets.

```rust
view! {
    PortalShell(title: seo.title, canonical: seo.canonical, graph: seo.graph) {
        slot(head) { SeoTags::new(&seo) }
        slot(main) { ArticlePage { article } }
    }
}
```

Nomes de arquivo, include por string, array associativo de props e template em runtime não existem.

### 2.2 Camada de integração

O consumidor resolve antes da view:

- identidade, sessão, CSRF, autorização, rate limit;
- DTO/view model;
- locale, tema, preferências de A11y;
- `Operation`, `Path`, `Permission`, `PartialId`;
- `AssetPlan` e contexto de cache fechado.

A view recebe só valores tipados. Depois dela, o adaptador aplica `CachePlan`, `ETag`, `Vary`, CSP e headers finais.

### 2.3 Interatividade

O default é HTML nativo: GET idempotente para busca e POST → 303 → GET para mutação. Quando a página precisa atualizar sem navegar, a engine emite atributos fechados (`data-auy-*`) e um fragmento gerado pela mesma AST. O cliente mínimo só aplica `Swap`, foco e região viva; nunca avalia expressão, escolhe URL ou monta HTML.

### 2.4 Terceiros

Conteúdo hostil entra por `ExternalFrame` com iframe estrito. Quando precisa participar do layout, um renderer registrado no composition root produz `TrustedMarkup` com política nomeada. Não há `Raw`, `|safe` ou confiança por origem.

## 3. Panorama da arquitetura

| Camada | Dono | Produto | Não faz |
|---|---|---|---|
| Autoria | projeto consumidor | componentes/páginas Rust | I/O na view |
| Núcleo | `template-auy-macros-core` | AST, validação, codegen | `proc_macro`, I/O, manifesto |
| Ponte | `template-auy-macros` | `view!` com span | regra de linguagem |
| Contrato | `template-auy` | projeta tipos de `html-auy`; reexport em `prelude`, `no_std + alloc`; CSS no root (ADR 0002) | framework HTTP, posse dos tipos de domínio |
| Release | ferramenta de build | minificação medida, `.br/.gz`, manifesto | minificar por request |
| Consumidor | adaptador HTTP | middleware, rota, headers, CDN | escrever HTML na view |

Crates e direção:

```text
template-auy-macros-core ← template-auy-macros ← template-auy
template-auy → html-auy
template-auy ↛ css-auy (artefatos CSS no root; ADR 0002)
html-auy/css-auy ↛ template-auy
```

## 4. Diferenciais objetivos

Comparação com as referências auditadas. "Objetivo" aqui significa uma propriedade verificável no contrato, não uma promessa de desempenho medida.

| Diferencial | template-auy | Askama | Blade/Maxima | JSX/React | HonoJS | HTMX4 | AlpineJS | Leptos |
|---|---|---|---|---|---|---|---|---|
| Erro de estrutura/tipo em compilação | sim, com AST e span | parcial (struct/template) | não, runtime PHP | sim, TS/JS | sim, TS | não | não | sim |
| Nenhum runtime de template | sim | sim | não | não (VDOM) | sim, mas handler JS | parcial | não | não (WASM/hidratação) |
| Escape por posição e tipo | sim | por tipo/HtmlSafe, limitado | por convenção `{{ }}` | renderer React | valor escapado, `raw()` existe | depende do servidor | `x-html` existe | macro |
| Sem `Raw`/`\|safe` textual | sim | `\|safe` existe | `{!! !!}` existe | `dangerouslySetInnerHTML` | `raw()` existe | `hx-on`/`js:` | `x-html` | escape no macro |
| HTML canônico + `ETag sha256` estável | sim | não embutido | middleware, separado do corpo | não embutido | ETag nativo, mas nonce/raw | não embutido | não | não embutido |
| CSP sem nonce no corpo | sim | não tratado | ADR-022 | depende | nonce por request comum | depende | build CSP | nonce integrado |
| Partial da mesma AST do documento | sim | não | sim, mas runtime | hidratação | sim, handler | sim, `hx-*` | DOM client-side | ilhas |
| Cliente sem `eval`/expressão em atributo | sim | N/A | HTMX fora do núcleo | estado JS | handlers JS | `new Function` em `hx-on`/`js:` | `AsyncFunction` | sinais/WASM |
| A11y por nó semântico tipado | sim | não | por componente | depende de lib | depende | depende | depende | depende |
| SEO `@graph` determinístico na AST | sim | não | service separado | não embutido | não embutido | não embutido | não embutido | não embutido |
| AssetPlan versionado e validado no build | sim | não | runtime/manifesto | bundler | bundler/edge | servidor | bundler | bundler |
| FPC/invalidação por módulo | metadado + consumidor | não | sim, maduro | não embutido | sim | depende | não | não |
| Migração incremental com parity DOM | sim (r-frotas) | já é a engine atual | baseline | não | não | não | não | não |

Leitura da tabela:

- **Askama** é o concorrente mais próximo em compilação Rust, mas para no texto/template; não cobre partial, cache, SEO, assets, CSP e parity.
- **Blade/Maxima** é a referência de contratos observáveis, mas carrega `@php`, `{!! !!}` e erro tardio na view.
- **JSX/React e Leptos** entregam riqueza de cliente ao custo de VDOM/hidratação/bundle.
- **Hono/HTMX/Alpine** entregam interatividade barata, mas com `raw()`, nonce, `new Function` ou avaliação em atributo.
- **template-auy** pega a parte boa de cada um e recusa o que torna o corpo imprevisível.

## 5. Vantagens que só existem em conjunto

Cada item abaixo existe em alguma referência; o diferencial é exigir todos ao mesmo tempo:

1. AST selada → erro em compilação.
2. Escape por tipo → nenhum escape hatch textual.
3. HTML canônico → `ETag` estável.
4. Sem nonce/PII/relogio no corpo → CDN e FPC seguros.
5. Mesma AST para documento e partial → interatividade sem segunda engine.
6. `ServerFn<In, Out>` + operação registrada → cliente envia dados, não código.
7. `AssetPlan` de `html-auy` com `strict` default → build verifica o que o navegador vai carregar.
8. `ExternalFrame` → terceiros integrados sem confiar em markup.
9. `SemanticNode`/`Field`/`FocusRegion` → A11y na fonte.
10. `SeoData`/`@graph` → SEO determinístico.
11. Golden/`trybuild`/`parity.dom` → revisão auditável.
12. Fronteira explícita → middleware e roteador continuam fora do núcleo.

## 6. Onde é melhor encaixada

### Ideal

- projeto Rust SSR novo que precisa alcançar o nível do Maxima sem herdar Blade;
- portal público com FPC, `304`, SEO e a11y exigentes;
- páginas com formulário e resultado na própria página;
- ambiente edge/CDN com CSP rígida e cache compartilhado;
- consumidor que já tem middleware/roteador maduro e quer apenas tornar a produção de HTML rigorosa;
- projeto em migração incremental a partir de Askama com fixtures congeladas (r-frotas).

### Não ideal

- SPA com estado rico no cliente;
- editor visual que muda template sem recompilar;
- HTML de terceiros arbitrário sem iframe;
- times sem disciplina de DTO/contrato;
- produto que só precisa de HTML estático simples.

## 7. Custo e retorno

| Custo | Retorno correspondente |
|---|---|
| DTOs e contratos explícitos | erro antes do deploy, menos lógica opaca na view |
| Registro de `Operation`/`PartialId`/assets | cache e autorização previsíveis |
| Build maior (AST, codegen, golden, `trybuild`) | reprodutibilidade byte a byte |
| Sem markup cru | CSP mais forte, menos XSS por escape hatch |
| Runtime cliente mínimo | interatividade sem VDOM/hidratação |
| Integração inicial com adaptador HTTP | engine permanece pequena e reutilizável |

O custo só compensa quando cache, SEO, segurança e a11y são requisitos de produto. Para uma página estática simples, Askama ou um gerador menor é mais barato.

## 8. Veredito final

`template-auy` deve ser adotado como **camada de renderização**, não como framework.

Sua vantagem objetiva sobre todas as referências é a combinação de:

- compilação AOT como Askama;
- contrato de página como Maxima;
- partial nomeado e swap fechado como HTMX, sem `eval`;
- `ServerFn` tipada como Leptos, sem hidratação obrigatória;
- clareza request/response como Hono, sem `raw()` e nonce no corpo;
- AST canônica e semântica tipada como extensão natural de `html-auy`/`css-auy`.

Na frase mais curta: **é o ponto onde SSR compilado, cache de borda, segurança e acessibilidade deixam de ser decisões separadas e passam a ser o mesmo contrato.**

## Limites

- Nenhum benchmark, build, navegador ou migração foi executado.
- Comparações são propriedades de mecanismos lidos nas referências, não medições de velocidade.
- Este panorama não autoriza mudança no public-v7 nem no r-frotas.
