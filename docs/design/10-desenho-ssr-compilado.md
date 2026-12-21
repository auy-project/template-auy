# 10 — Desenho adotado: SSR gate compilado

> Este documento consolida o desenho respondido após a leitura do MAIA, html-auy, css-auy,
> do corpus de engines e da demanda do Maxima v7. Não é implementação; é o contrato que o
> primeiro protótipo precisa satisfazer.

## 1. Veredito

O sistema mais adequado é um **SSR gate compilado**: componentes e páginas Rust entram como
código, uma AST fechada é validada, o gerador emite expressões `html-auy`, e o resultado é
HTML determinístico com contratos explícitos de `ETag`, FPC, SEO, assets e minificação.

Não é substituto do public-v7. É a base para um projeto novo que alcance o nível do Maxima.

```mermaid
flowchart LR
  A[Componentes e páginas Rust] --> B[AST template-ast/1]
  B --> C[Validação pura]
  C --> D[Gerador de código Rust]
  D --> E[HTML canônico determinístico]
  E --> F[Release: minificação estável + br/gzip + manifesto]
  E --> G[SSR runtime: ETag/FPC/CSP/SEO/assets]
  F --> G
```

## 2. Quatro camadas

| Camada | Dono | Papel | O que não faz |
|---|---|---|---|
| Autoria | projeto consumidor | escreve componentes/páginas com props tipadas | não injeta `@php`, include por string, VDOM |
| Núcleo compilado | `template-auy-macros-core` | parser → AST → validadores → codegen | não faz I/O, não lê manifesto |
| Ponte de compilação | `template-auy-macros` | liga tokens `proc_macro` à AST e devolve span | não contém regra de linguagem |
| Entrega/SSR | consumidor + `template-auy-release` | `ETag`, FPC, CSP, SEO, assets, compressão | não minifica por request, não escolhe URL livre no navegador |

O limite entre camadas é o que permite testar regras sem toolchain de macro e publicar bytes
sem depender de runtime de template.

## 3. Prós

1. **Erro antes do deploy** — estrutura, tipo, escape, slot e chave de asset decidíveis falham em `cargo check`.
2. **Cache previsível** — mesma entrada, mesmos bytes; `ETag sha256` e `304` deixam de ser acidentais.
3. **Reutilização sem runtime** — componentes são funções/structs Rust, não arquivos carregados por nome.
4. **SEO/A11y por contrato** — `SeoData`, `@graph` ordenado e `SemanticNode` nascem da mesma AST.
5. **Compatível com CDN/edge** — sem nonce por request, sessão, relógio ou id aleatório no HTML público.
6. **Migração mental curta** — a sintaxe permanece parecida com marcação, mas o modelo é compilado.
7. **Integrável por serviço SSR** — um projeto novo pode adotá-lo sem mexer no public-v7.

## 4. Contras

1. **Rigor de autoria** — não existe `@php`, array associativo livre ou `{!! !!}` irrestrito.
2. **DTOs obrigatórios** — controllers precisam entregar dados tipados; isso é trabalho de desenho.
3. **Costura de assets** — resolver antes do HTML preserva cache, mas pode ser rígido demais; ver decisão D11.
4. **Ecossistema jovem** — editor, hot reload e biblioteca de componentes ainda não existem.
5. **Custo de build** — AST, gerador, golden e `trybuild` aumentam o tempo de compilação.
6. **Conteúdo hostil** — HTML de terceiros não entra como markup confiável; ver decisão D12.

## 5. Ganhos no resultado final de SSR

| Dimensão | Ganho |
|---|---|
| TTFB | FPC determinística, invalidação por módulo, `304` estável |
| Transferência | `.br`/`.gz` no build; minificação estável opcional |
| Banda/CDN | asset imutável por hash, `Vary` restrito, nenhum nonce compartilhado |
| INP | zero runtime de template e pouca hidratação |
| CLS | dimensões de imagem, slots estáveis, nenhum wrapper vazio |
| SEO | canonical/hreflang e `@graph` determinísticos |
| A11y | semântica na fonte, não projeção paralela |
| Operação | golden, span, erro estruturado e reprodutibilidade |

O ganho central não é "HTML menor": é **HTML previsível**. Previsibilidade sustenta cache,
borda, indexação e auditoria.

## 6. Alternativas rejeitadas

| Alternativa | Motivo |
|---|---|
| Blade/AST interpretada | erro tarde, lógica na view, corpo variável |
| JSX/VDOM | árvore mutável, hidratação e runtime, contrários ao SSR da família |
| Askama puro | herança/include e escaper por sufixo não cobrem o contrato do Maxima |
| Jinja/Tera/MiniJinja | erro/escape descobertos em runtime |
| Ofuscação HTML | degrada semântica e cache sem benefício real |

## 7. Exceções deliberadas

Duas tensões precisam de tratamento explícito:

1. **AssetKey pode ser rigoroso demais** — a resposta é criar uma via flexível com versão
   rigorosa sempre disponível e obrigatória onde o corpo é cacheável (D11).
2. **HTML de terceiros precisa existir** — a resposta é uma porta isolada, com iframe estrito
   como recomendação padrão e markup cru apenas como exceção auditada (D12).

## Limites

- Nenhum benchmark foi executado; ganhos são propriedades de desenho inferidas do contrato.
- A API Rust permanece ilustrativa até o primeiro protótipo.
- Este documento não autoriza mudança no public-v7.
