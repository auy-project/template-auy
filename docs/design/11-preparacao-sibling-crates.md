# 11 — Preparação dos crates irmãos

> **Status:** inventário histórico verificado em 2026-12-15; decisão vigente em
> [`../adr/0002-css-fora-da-superficie.md`](../adr/0002-css-fora-da-superficie.md): a template não
> depende de `css-auy` e usa apenas `html_auy::Class`/`ClassList`. O único crate irmão usado na
> projeção é `html-auy`. A ordem executável está em
> [`../implementation/11-sequencia-implementacao.md`](../implementation/11-sequencia-implementacao.md).

## 1. Princípio

`template-auy` não reimplementa `Asset`, `Assets`, `Markup`, `Page`, `Field`, `Href`, `Img`, `Track`
ou `Class`. Se uma forma nova for necessária, a decisão e o teste começam no crate dono; a template
só ganha uma projeção na AST. `CssIdent`/`TwClass`/`LayerOrder` pertencem ao `css-auy` e não são
reexportados como contrato da template (ADR 0002).

A escada de rigor permanece:

```text
strict (default)  →  policy (validado, com dono)  →  dynamic (só no composition root, com ADR)
```

`strict` é obrigatório em HTML público/cacheável. Nenhuma forma flexível introduz nonce, sessão,
relógio, id aleatório ou `HashMap` na decisão de bytes.

## 2. Matriz de disponibilidade

Estado observado no código e nos contratos dos irmãos; “abrir” significa mudar o crate irmão, não a
template.

| ID | Contrato | Estado hoje | Ação necessária | Bloqueia |
|---|---|---|---|---|
| H1 | `AssetKind` | **parcial**: `Style` e `Script` existem | manter; `Font`/`Preload`/`Image`/`Media` só com caso real e golden | F5, se aparecer |
| H2 | `Asset` estático | **pronto**: `&'static str` validado; externo exige SRI + CORS | não genericar em v1; apenas documentar a fronteira | F2/F5 |
| H3 | `AssetPolicy` | **pronto (P1a)**: campos fechados `sri`, `crossorigin`, `priority`, `media`, `order`, nome, dono e leitores tipados | manter; nova espécie só com ADR | F5 |
| H4 | `Assets` dedupe/ordem | **pronto**: `insert`/`extend` preservam ordem e ignoram repetição | verificar golden compartilhado com o manifesto | F2/F5 |
| H5 | `AssetPlan` | **pronto (P1a)**: `insert_strict`, `insert_policy`, `insert_dynamic`, `merge`, `resolve`; `strict()` só em `StrictPlan` | manter; promover o gate em F5 | F5 |
| H6 | `FetchPriority`, `Loading` | **prontos** como valores tipados | documentar projeção em `Img`/`Picture`; LCP nunca com `loading="lazy"` | F3/F5 |
| H7 | `ExternalFrame` | **pronto (P1b)**: iframe estrito com `title`, altura, `sandbox` mínimo e `referrerpolicy=no-referrer` | manter; `Sandbox` recusa `allow-scripts` + `allow-same-origin` | F5 |
| H8 | `TrustedMarkup` | **pronto (P1b)**: tipo opaco único, produzido só por `RenderRegistry`; `RenderPolicy` tem nome, dono, versão de allowlist e gatilho | manter; ADR 0019 é a fronteira de ameaça | F5 |
| C1 | `Asset::style` | **pronto em `html-auy`**; exemplos de `css-auy` corrigidos para `html_auy::Asset::style`; sem reexport nem dependência normal nova | verificar golden compartilhado com o manifesto | F2/F5 |
| C2 | Hash de CSS | **documentado**, não derivado | derivar `sha384` no build/F7 sobre bytes canônicos; nunca escrever digest na folha | F7 |
| C3 | `LayerOrder` | **pronto e verificado**: `a11y` depois das camadas estéticas; `without_a11y()` não existe | manter golden de ordem | F3 |
| C4 | `tw_policy` | **ausente**; `tw!` existe | só abrir se houver allowlist real; F3 usa `TwClass`, não política nova | F3/F5 |
| C5 | Manifesto compartilhado | **ausente** | definir em F7 com ordem, hash e SRI idênticos em dois builds | F7 |

## 3. Ponte já registrada

- [`html-auy/docs/design/20-fronteira-de-aplicacao.md`](https://github.com/auy-project/html-auy/blob/main/docs/design/20-fronteira-de-aplicacao.md)
  §7 — links, campos, mídia, documento e Tiptap.
- [`css-auy/docs/design/10-integracoes.md`](https://github.com/auy-project/css-auy/blob/main/docs/design/10-integracoes.md)
  §6.1 — CSS crítico, folha `a11y`, SRI de CSS e CSP.
  [`html-auy/MODULE.md`](https://github.com/auy-project/html-auy/blob/main/MODULE.md) e
  [`css-auy/MODULE.md`](https://github.com/auy-project/css-auy/blob/main/crates/css-auy/MODULE.md) — “Como mudar”: o tipo novo entra no
  crate dono, não na template.

## 4. Ordem de execução

1. **P0 — documental:** confirmar a ponte acima (já executado).
2. **P1a — assets (concluído):** H3 + H5 + C1 + C3 antes de F2/F5.
3. **P1b — terceiros (concluído):** H7 + H8 antes de F5; ADR de ameaça no mesmo diff.
4. **P1c — condicionais (sem gatilho):** C2/C4/C5 só com gatilho observado; C2 e C5 entram em F7.
5. Só depois das etapas necessárias, a template passa a projetar os tipos e a declarar `AssetKey`.

## Limites

- `dynamic` continua exceção e nunca aparece em `view!`.
- Flexibilidade não prova correção de domínio nem segurança de terceiro; humanos e gates do
  consumidor continuam responsáveis.
- Nenhuma API da template foi criada para compensar tipo ausente nos irmãos.
