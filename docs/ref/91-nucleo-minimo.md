# 91 — Núcleo mínimo verificado

> Este arquivo fecha o dossiê: responde "do que precisamos", não "como os outros fazem".
> As lacunas abaixo foram revisadas contra as trilhas; item 4 permanece dependente de
> protótipo e não foi fechado por inferência.

## Lacunas do dossiê — revisão

1. **Fechada:** as recomendações passaram pelas quatro regras duras da família auy (sem
   runtime, sem `String` crua, sem escape hatch, sem efeito no template); a exceção de raw
   HTML em `js-compiled/tradeoffs.md` foi rejeitada na síntese.
2. **Fechada:** afirmações de mecanismo usam citação ao código pinado, conferida por
   `verify_dossier.py`; opinião de subagente não virou decisão sem essa checagem.
3. **Fechada:** tabelas distinguem mecanismo observado de consequência para Rust; a
   consequência é inferência de desenho, não medição.
4. **Em aberto:** o recorte mínimo cabe em três crates, mas o custo de monomorphização e o
   orçamento de código gerado só serão conhecidos com o primeiro protótipo.

## Contrato por artefato-alvo

| Artefato | Dados exibidos | Interação real | Exigência de modelo |
|---|---|---|---|
| Página estática | texto e landmarks | leitura por teclado, voz e leitor de tela | `SemanticNode` + `html-auy` |
| Página com lista | itens tipados | navegação e busca no consumidor | iterador de valores tipados |
| Página com formulário | campos e estado | preenchimento, validação, submissão | `Field`/`FieldState` de `html-auy` |
| Folha de estilo | tokens e classes | pintura e preferências | `StyleSheet` de `css-auy` |
| Trecho reutilizável | props tipadas | composição por função/componente | função Rust, não macro de include |

Quase todos os artefatos são projeções de um núcleo: a AST de template e os tipos da família
auy. Nenhum exige interpretador próprio.

## Modelo mais simples que cobre tudo

**Parser → AST fechada → validadores puros → gerador de expressões `html-auy`.**

Rejeitados explicitamente:

- AST interpretada em runtime (Jinja/Tera): erro tarde, escape tarde, dependência extra.
- VDOM/hidratação (JSX/React): modelo de árvore mutável, fora da fronteira.
- Herança e include por arquivo (Askama/Blade/Twig): caminho e autoridade nas mãos do template.
- DOM templating (Thymeleaf): exige parser de HTML e interpretação de atributos em runtime.
- Helpers registrados dinamicamente (Handlebars/Liquid): tabela aberta e erro em runtime.

## Teste de suficiência — 12 perguntas

1. Um texto não tipado compila? (não)
2. Um atributo desconhecido compila? (não)
3. Um URL arbitrário em `href` compila? (não)
4. Uma classe fora do vocabulário compila? (não)
5. Um nome de elemento dinâmico compila? (não)
6. Um uso de relógio, id ou caminho no template compila? (não)
7. O erro aponta o trecho do autor? (sim, por span)
8. Duas execuções geram os mesmos bytes? (sim, sem `HashMap`)
9. A folha `a11y` pode ser desligada pelo template? (não)
10. Um componente do consumidor participa sem arquivo de include? (sim, por função)
11. Um `kind` novo sem projetor passa? (não, `ast.exhaustive`)
12. Existe `render(template, context)` na API? (não)

Qualquer pergunta que exigir campo novo revela lacuna no modelo; corrija o modelo, não a pergunta.

## Orçamento da spec

- `docs/design/`: 6 documentos, cada um com teto de 120 linhas.
- `MODULE.md`: um por crate publicado, com dono, token, contrato e oito perguntas.
- Derivados não armazenam verdade: golden, índice e sidecars são gerados por `repo gen`.
- Uma consulta, N renderizadores: a AST é percorrida uma vez por saída registrada.
- Nenhum campo entra só para agradar uma tela; precisa de pergunta de suficiência e teste.

## Status

Fechado para planejamento. As lacunas acima foram revisadas contra as trilhas e a síntese
em [`92-sintese.md`](92-sintese.md). O que permanece `não verificado` é desempenho real e
comportamento de execução, não descrição de mecanismo.

## Limites

Este documento é uma decisão de planejamento e não cita código de referência; as afirmações
sobre mecanismos de engines ficam nas trilhas do dossiê. Nenhuma recomendação aqui foi
validada por medição de compilação ou por consumidor real.
