# 13 — Flexibilidade controlada: rigor na saída, flexibilidade na origem

> Resposta à pergunta: sim, há aspectos em que o rigor de `html-auy`/`css-auy` pode impedir o
> template de operar em plenitude. A solução não é enfraquecer a garantia; é mudar **onde** ela
> é aplicada. A regra vale para SSR moderno, segurança e performance.

## 1. Diagnóstico

O rigor das crates irmãs é correto para proteger o artefato: `Raw`/`|safe` não existem, nomes
dinâmicos de elemento/atributo não existem, CSS arbitrário não entra na folha tipada, `a11y`
não pode ser desligada. Mas três zonas ficam artificialmente estreitas quando o assunto é um
SSR gate:

| Zona | Onde o rigor aperta | Por que pode impedir | O que muda |
|---|---|---|---|
| Assets | `Asset` com href estático e tipos fechados | Maxima resolve preset/tema/Suporte/locale no servidor | `AssetPlan` com escada `strict → policy → dynamic` |
| Classes/Tailwind | `class` literal e `tw!` só com `&'static str` | classes derivadas de dados, temas e features são comuns | `tw_policy!`/`ClassPlan` validados contra allowlist gerada |
| Conteúdo | `Msg`/`Text` e nenhum markup cru | texto rico e widgets de terceiros são reais | `ExternalHtml` + iframe estrito; `TrustedMarkup` por renderer |
| CSS por página | folha tipada canônica, sem raw no núcleo | exótico do consumidor precisa existir | `app.css` auditado + manifesto comum; sem virar tipo |
| A11y | baseline obrigatória | não é impedimento — é piso | permanece intocável |
| Determinismo | nenhum `HashMap`, `mtime`, nonce | também não é impedimento — é contrato de cache | permanece intocável |

O princípio é o mesmo de [`css-auy/docs/design/07-flexibilidade-e-rigor.md:8-11`](https://github.com/auy-project/css-auy/blob/main/docs/design/07-flexibilidade-e-rigor.md#L8-L11): um
vocabulário fechado responde "quais propriedades existem?"; uma invariante responde "quais
combinações são válidas?". Preferimos invariantes e políticas verificadas a listas que
crescem para sempre.

## 2. Escada de rigor

```text
strict   → default; href literal, allowlist gerada, ordem canônica, SRI verificável
policy   → dado do consumidor, mas validado por política nomeada e dono
dynamic  → só no composition root; ADR; nunca em view!; degradado para strict antes do HTML
```

Regras:

1. `strict` é sempre o default e a forma recomendada.
2. `policy` só existe se a política tiver nome, dono, allowlist, erro estruturado e teste.
3. `dynamic` não é escape hatch: é uma costura auditada, com gatilho observado e ADR.
4. Toda forma flexível precisa provar que reduz a um plano estrito antes da emissão.
5. Nenhuma forma flexível pode introduzir nonce, sessão, relógio, id aleatório ou `HashMap`
   na decisão de bytes.
6. A garantia pode mudar de camada (macro → builder → auditoria → sniff), mas nunca
   desaparece.

## 3. Aplicação por domínio

### Assets

- `strict`: `Asset::style("/assets/app.css")` com href literal.
- `policy`: `AssetPlan::insert_policy(chave, asset, AssetPolicy::new(nome, dono)…)`, resolvido no composition root;
- `dynamic`: composição a partir de config tipada (`theme`, `preset`, `tenant`), sempre reduzida por
  `resolve()` a um plano estrito antes da emissão; `strict()` só existe no plano `StrictPlan`.
- Proibido: URL derivada de dado de request, CDN flutuante (`latest`), `mtime` como versão.

### Classes e Tailwind

- `strict`: `class="a b"` canonicalizado e `tw!("...")` literal.
- `policy`: `tw_policy!` valida contra allowlist gerada a partir do `tw.css` compilado.
- `dynamic`: `ClassPlan` construído no composition root a partir de preset/feature; sempre
  ordenado, deduplicado e auditado.
- Proibido: classe arbitrária vinda de request sem allowlist, JIT no cliente, mudança de
  cascata por ordem de string.

### Conteúdo e terceiros

- `strict`: `Msg`/`Text`, `SemanticNode`, `ExternalFrame` com iframe estrito.
- `policy`: renderer registrado produz `TrustedMarkup` com allowlist e dono.
- `dynamic`: nunca no template; apenas no adaptador do consumidor.
- Proibido: `Raw`, `|safe`, `From<String>` para markup, confiança por origem.

### CSS por página

- `strict`: `StyleSheet` tipada com baseline `a11y`.
- `policy`: `app.css` do consumidor, auditado por `audit::file`, em camada declarada.
- `dynamic`: nenhum; CSS não é decidido por request.
- Proibido: `!important`, raw nas camadas `tokens`/`a11y`, dupla fonte de tokens.

## 4. Segurança e performance SSR

A flexibilidade controlada melhora SSR quando:

- mantém `Cache-Control`, `ETag` e `Vary` determinísticos;
- mantém CSP estático, sem nonce e sem inline;
- usa `strict` para HTML público/cacheável e permite `policy` só onde o contexto é fechado;
- publica hashes/SRI a partir de bytes locais conhecidos;
- usa `sniff`/axe para o que depende de pintura, sem subir regra visual para tipo;
- falha cedo: erro de política é `code/message/reproduce/hint`, nunca warning.

O que não pode ser flexibilizado: escape por contexto, ordem canônica, determinismo, baseline
`a11y`, ausência de runtime de template e fronteira de autoridade.

## 5. Relação com html-auy e css-auy

- [`html-auy/docs/design/13-decisoes.md:410-450`](https://github.com/auy-project/html-auy/blob/main/docs/design/13-decisoes.md#L410-L450) D33/D34 já provou que flexibilidade de HTML válido e controle de assets/root não
  exigem `Raw`: basta mover a garantia para spec, builder e auditoria.
- [`css-auy/docs/design/decisoes.md:439-467`](https://github.com/auy-project/css-auy/blob/main/docs/design/decisoes.md#L439-L467) D39 já provou que álgebra de valores e validação no emissor substituem uma lista
- template-auy herda esse padrão e o estende a `AssetPlan`, `ClassPlan`, `ExternalHtml` e
  `SeoData`.

## 6. Tarefas adicionais

| ID | Tarefa | Dono |
|---|---|---|
| F1 | `ClassPlan` no composition root com `strict()` e allowlist gerada | consumidor + `html-auy` |
| F2 | `tw_policy!` com allowlist derivada do CSS compilado | `css-auy` feature `tailwind` |
| F3 | `AssetPolicy` e `AssetPlan::strict()` | `html-auy` (já em H3/H5) |
| F4 | `ExternalFrame` e `TrustedMarkup` registrado | `html-auy` + ADR de ameaça |
| F5 | manifesto único de assets/classes/CSS com hashes | `template-auy-release` |
| F6 | golden de flexibilidade: strict, policy e dynamic reduzindo a strict | `template-auy-macros-core` |

## Limites

- Nenhuma API foi implementada; este é contrato de planejamento.
- `dynamic` é sempre exceção; o modo rigoroso permanece recomendado e obrigatório em HTML
  público/cacheável.
- Flexibilidade não prova correção de domínio nem segurança de terceiro; humanos e gates
  continuam responsáveis.
