# ADR — Demandas do Maxima v7 para um novo projeto SSR

| Campo | Valor |
|---|---|
| **Status** | Aceita como direção de produto (2026-12-15) |
| **Data** | 2026-12-15 |
| **Referência observada** | `../../maxima/v7/public-v7/` |
| **Relacionadas** | `08-demanda-maxima-v7.md`, `06-entrega-otimizada.md`, `07-assets-runtime.md`, decisões D8–D10 |

## Contexto

O Maxima v7 é um portal governamental Laravel/PHP com contratos de SSR, cache, SEO e
acessibilidade já provados em produção. `template-auy` está em planejamento e não deve ser
apresentado como substituto do public-v7 neste momento: a demanda é entender o que um novo
projeto precisa entregar para alcançar esse nível.

A auditoria em `../ref/MAXIMA-AUDIT.md` mediu 555 templates Blade, 587 arquivos PHP com
`view(`/`->render(`, 2.607 `@if`, 732 `@foreach`, 561 blocos `@php`, 45 linhas com `{!!`, e
componentes muito reutilizados (`x-ui::icon` 756, `x-cms::form-group` 688). Isso elimina a
opção de reescrita manual "big bang" e de tradução automática de `@php`/`{!! !!}`.

## Decisão

1. **Escopo:** o Maxima é referência de demanda, não alvo de substituição. Nenhuma linha do
   public-v7 é alterada por esta ADR.
2. **Meta:** um novo projeto escrito com `template-auy` deve reproduzir os contratos
   observáveis do Maxima: SSR tipado, composição por shells/slots, HTML determinístico por
   request, `ETag sha256` + `304`, FPC com invalidação por módulo, SEO `@graph`, assets
   versionados same-origin, zero CDN, CSP sem inline e CSRF fora de HTML cacheável.
3. **Render:** não existe parser de Blade em Rust, fonte de template em runtime nem
   `render(template, context)` no cliente. O novo projeto é escrito diretamente em componentes
   Rust tipados; a "dinamicidade" é a variação de dados por request.
4. **Composição:** template individual, componentes com props tipadas e shells com slots
   nomeados. Nenhum include por string, herança por arquivo ou registro dinâmico de helpers.
5. **Markup confiável:** `{!! !!}` não é traduzido automaticamente. Renderizadores registrados
   produzem um tipo explícito de markup confiável; conteúdo de terceiros permanece dado hostil.
6. **Entrega:** HTML canônico é a verdade. Minificação é opcional, estável e medida; compressão
   no build é o padrão; ofuscação de HTML foi removida do escopo.
7. **Assets:** chaves fechadas são resolvidas no composition root do servidor/edge antes do
   HTML final. O navegador não escolhe URL nem injeta markup; `Vary` permanece restrito.
8. **Configuração:** preset, locale, A11y, tema, widgets e assets são dados tipados resolvidos
   antes da primeira pintura. Configuração escolhe valores, nunca estrutura de código.

## Alternativas rejeitadas

- **Substituir o public-v7 agora** — fora do momento do projeto; o Maxima é referência de nível,
  não backlog de migração.
- **Parser de Blade em Rust + tradução de `@php`/`{!! !!}`** — importa o passivo que a tese
  AIOA e a família auy eliminam: lógica opaca na view e markup cru por valor.
- **Ofuscação de HTML** — degrada acessibilidade e cache sem entregar sigilo de código
  entregue ao cliente; engenharia desnecessária hoje.
- **Minificação em runtime / resolução de assets no cliente** — quebra `ETag` determinístico,
  CSP e cache de borda; o ADR-022 do Maxima já documenta o fracasso histórico.

## Consequências

**Positivas**

- O projeto ganha um alvo verificável: os contratos do Maxima, não uma sintaxe imaginária.
- A viabilidade pode ser provada por golden, `trybuild`, axe/sniff e `304` estável.
- Não há risco de conflitar com a operação atual do public-v7.

**Custos / negativas**

- O novo projeto precisa implementar contratos já maduros (SEO, FPC, assets, A11y) antes de
  ser considerado equivalente ao Maxima.
- A API Rust ainda depende de protótipo e da decisão de integração do novo projeto.

## Gatilho de reavaliação

Reabrir esta ADR quando existir um projeto consumidor real com um caso de uso onde os contratos
acima não bastem, ou quando o Maxima mudar de forma verificável seus contratos de cache/SEO.
Não reabrir apenas para "modernizar" a sintaxe.

## Emenda 2026-12-15 — flexibilidade e terceiros

- A costura de assets não é obrigatoriamente `AssetKey` fechado único: `AssetPlan` pode ser
  construído no composition root com contexto rico, mas precisa expor `strict()` verificável e
  o modo rigoroso permanece default para HTML público/cacheável (D11).
- HTML de terceiros ganha uma porta explícita: `ExternalHtml` + política de renderização.
  A recomendação padrão é `<iframe>` estrito; markup direto exige renderer registrado,
  `TrustedMarkup` e auditoria (D12).

## Emenda 2026-12-15 — flexibilidade controlada adicional

Assets não são o único ponto de atrito: classes/Tailwind, conteúdo de terceiros e CSS do
consumidor também precisam da escada `strict → policy → dynamic`. O documento
[`13-flexibilidade-controlada.md`](13-flexibilidade-controlada.md) registra a matriz por
domínio e as tarefas F1–F6. Determinismo, a11y, escape por contexto e autoridade não são
flexibilizados.

## Emenda 2026-12-15 — interatividade

O novo projeto precisa tratar interatividade como operação tipada e partial nomeado, não como
runtime de template. Ver `14-interatividade-ssr.md` e D14. A referência auditada está em
`../ref/interactivity/`.

## Emenda 2026-12-15 — prioridade da interatividade

A interatividade sobe no plano: partials, formulários e `ServerFn` entram antes de
flexibilidade `policy/dynamic` e minificação medida. Ver `15-revisao-plano-interatividade.md`
e D15.
