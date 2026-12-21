# 05 — Integração com a família auy

> Direção aprovada no planejamento. A engine produz expressões para os artefatos existentes; não cria um segundo
> vocabulário HTML nem uma segunda folha CSS.

## Direção das dependências

```text
template-auy ──▶ html-auy   (normal)
template-auy ──✗──▶ css-auy  (sem integração opcional ativa; ADR 0002)
html-auy ──✗──▶ template-auy
css-auy ──✗──▶ template-auy
```

## Contrato de saída

A macro gera uma expressão que devolve `Markup`/`View` de `html-auy`. Ela não produz uma
`String` e não conhece o documento completo: `Page` continua responsável por `<html>`, `<head>`,
`<body>`, skip link, região viva e `<main>`.

```rust
// forma alvo; gramática congelada em ../implementation/02-parser-e-diagnostico.md
let view = view! {
    article {
        h1 { M::Title }
        p { M::Body }
    }
};
```

O código gerado usa apenas a API pública de `html-auy`: valores tipados, `html!` e
componentes. Nenhum atributo `on*`, `<script>` inline, `<style>` ou `srcdoc` é emitido; `<link>` e
`<script>` externos tipados via `AssetPlan`/`Page` são o caminho permitido.

## CSS

- Classes na view são `html_auy::Class`/`ClassList` (tokens fechados); `css-auy` não é dependência
  da template. O composition root resolve folhas, tokens e SRI como artefatos separados.
- A macro não interpreta declarações CSS e não emite `<style>`.
- A camada `a11y` da folha tipada continua responsabilidade do `css-auy`/consumidor; a template
  não a desliga.

## Semântica e meios de uso

Ao encontrar conteúdo com significado, o gerador prefere `SemanticNode` a texto cru. A
projeção-base continua `semantic`; visual, voz, CLI e resumo derivam dela. A macro não cria
uma projeção `a11y` paralela e não transforma estado em cor ou ícone.

## Fronteira do consumidor

| Responsabilidade | Dono |
|---|---|
| I/O, rotas, sessão, headers | consumidor |
| relógio, id e aleatoriedade | composition root do consumidor |
| locale e preferências | composition root, antes da primeira pintura |
| contraste, foco, reflow, animação | gates do navegador (`sniff`, axe, e2e) |
| validade do documento | `audit` de `html-auy` na feature do consumidor |

## Pergunta de exclusão

Uma macro que só aceita valores tipados exclui quem precisa de markup dinâmico vindo de
terceiros. A resposta está no contrato: esse conteúdo não entra na engine; entra como dado
hostil no consumidor, com tipo próprio e auditoria. Nenhuma opção "confiar neste texto" é
adicionada para acomodar o caso.

## Risco de fronteira

Se `template-auy` começar a reexportar tipos de `html-auy` ou `css-auy` como seus, a família
perde um dono por contrato. Reexportar é permitido apenas em `prelude`, com os tipos ainda
pertencentes ao crate de origem.
