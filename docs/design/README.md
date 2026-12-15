# Índice de decisões — template-auy
> Ordem de leitura. A documentação vem antes do código; mudança de contrato documentada
> aqui e ligada ao diff.
1. [`00-principios.md`](00-principios.md) — o que a engine é, o que não é, e os limites com
   `html-auy` e `css-auy`.
2. [`01-arquitetura.md`](01-arquitetura.md) — pipeline, crispatas e dono de cada fase.
3. [`02-decisoes.md`](02-decisoes.md) — registro D1… com alternativas e gatilho de revisão.
4. `03-fronteira-de-escape.md` — o que pode virar HTML e quem autoriza.
5. `04-compilacao-e-diagnostico.md` — span, erro estruturado e `trybuild`.
6. [`05-integracao-auy.md`](05-integracao-auy.md) — composição com `html!`, `StyleSheet` e `Page`.
7. [`06-entrega-otimizada.md`](06-entrega-otimizada.md) — minificação, ofuscação, compressão, manifesto e cache de release.
8. [`07-assets-runtime.md`](07-assets-runtime.md) — resolução de assets versionados em runtime, SRI e prioridade de rede.
9. [`08-demanda-maxima-v7.md`](08-demanda-maxima-v7.md) — requisitos observados no Maxima v7 para um novo projeto viável.
10. [`09-adr-demanda-maxima.md`](09-adr-demanda-maxima.md) — ADR: Maxima como referência de demanda, não alvo de substituição.
11. [`10-desenho-ssr-compilado.md`](10-desenho-ssr-compilado.md) — desenho adotado, prós/contras e ganhos de SSR.
12. [`11-preparacao-sibling-crates.md`](11-preparacao-sibling-crates.md) — tarefas prévias em html-auy/css-auy para AssetPlan e terceiros.
13. [`12-conteudo-terceiros.md`](12-conteudo-terceiros.md) — porta isolada para HTML de terceiros; iframe estrito por padrão.
14. [`13-flexibilidade-controlada.md`](13-flexibilidade-controlada.md) — rigor na saída, flexibilidade controlada na origem.
15. [`14-interatividade-ssr.md`](14-interatividade-ssr.md) — formulários, actions, partials e runtime cliente mínimo.
16. [`15-revisao-plano-interatividade.md`](15-revisao-plano-interatividade.md) — o que muda no plano quando interatividade vira costura de primeira classe.
17. [`16-formulario-resultado-na-pagina.md`](16-formulario-resultado-na-pagina.md) — rascunho conceitual: formulário, resultado na página, verbos e JS mínimo.
18. [`17-fronteira-middleware-roteamento.md`](17-fronteira-middleware-roteamento.md) — limite de escopo: a engine facilita middleware/roteamento, não os implementa.
19. [`18-comparativo-custo-beneficio.md`](18-comparativo-custo-beneficio.md) — quadro comparativo, encaixe em projeto real, custo e ganho.
20. [`19-demandas-r-frotas-vs-askama.md`](19-demandas-r-frotas-vs-askama.md) — demanda real do r-frotas e o que seria preciso para superar Askama.
21. [`20-especificacao-consolidada.md`](20-especificacao-consolidada.md) — requisitos normativos únicos, incluindo demanda r-frotas.
22. [`21-panorama-final.md`](21-panorama-final.md) — panorama final, uso e diferenciais objetivos sobre as referências.

Referência: [`../ref/CORPUS.md`](../ref/CORPUS.md) e os rascunhos por família em `../ref/`.
