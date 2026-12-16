# 15 — Revisão do plano após a análise de interatividade

> Esta revisão responde: "o que muda no plano e o que as quatro engines trazem de reflexão?"
> Ela não substitui os documentos anteriores; reordena prioridades e torna explícita uma
> costura que antes estava implícita.

## 1. Veredito da mudança

O objetivo não muda: SSR gate compilado, HTML canônico, `ETag`, CSP estático, configuração
flexível com modo rigoroso e porta isolada para terceiros.

O que muda é o **escopo do que precisa ser contrato antes do protótipo**: interatividade não
pode ficar para depois. Formulários, partials e requisições fazem parte do caminho normal de
uma página real, não de um anexo opcional.

```text
Antes: parser → AST → HTML → cache/SEO/assets
Agora: parser → AST → {documento | partial | action} → HTML canônico → cache/SEO/assets
```

## 2. O que entra no núcleo

| Item | Antes | Agora |
|---|---|---|
| `kind` da AST | literal, elemento, expr, bloco, componente, fragmento | acrescenta `operation` e `asset`, com `PartialId`, `Action`, `Target`, `Swap` e `Trigger` em campos fechados |
| saídas do walker | código, diagnóstico, golden | código, diagnóstico, golden e plano de interação como projeção do mesmo `walk()`, não quarta verdade |
| erro compilável | estrutura, escape, asset | também operação desconhecida, partial não registrado, swap inválido |
| runtime cliente | implícito ou terceiro | asset fechado, versionado, com CSP/Trusted Types |
| cache | HTML e assets | HTML, partial GET e plano de interação |
| teste | golden/trybuild | golden/trybuild + equivalência de partial + foco/região viva |

A AST continua imutável e versionada. A nova família de nós não abre comportamento livre:
`Operation`, `PartialId`, `Target`, `Swap` e `Trigger` são conjuntos fechados do consumidor.

## 3. O que as quatro engines trazem de reflexão

### HonoJS

- **Útil:** callback `fetch(Request, env) -> Response` como fronteira explícita; validação antes do caso de uso; `ETag` sobre corpo pronto; `html` com escape por valor.
- **Rejeitado:** `raw()` e nonce por request no HTML cacheável. O primeiro contradiz D5/D12; o segundo destrói `ETag`.
- **Reflexão:** servidor deve ser a autoridade da resposta; headers são contrato, não efeito colateral.

### HTMX4

- **Útil:** fragmentos nomeados, `hx-target`/`hx-swap`, headers `HX-*`, atualizações fora de banda (`hx-swap-oob`).
- **Rejeitado:** `hx-on`, `js:` filters, `allowEval`, HTML vindo de `localStorage`.
- **Reflexão:** HTML-over-the-wire é viável e barato, mas o contrato de troca precisa ser fechado e gerado pela engine.

### AlpineJS

- **Útil:** clareza de que DOM é estado e precisa de cleanup; diretivas bem delimitadas.
- **Rejeitado:** `new AsyncFunction` a partir de atributo, `with(scope)`, `x-html`, `MutationObserver` global, avaliação arbitrária.
- **Reflexão:** se o cliente precisar de estado, ele precisa de tipo e dono — não de expressão em string.

### Leptos

- **Útil:** `ServerFn<In, Out>` tipada, ilhas explícitas, escape resolvido na compilação, `Owner` para cleanup.
- **Rejeitado:** hidratação global obrigatória, WASM/bundle como default, grafo reativo no cliente para conteúdo que poderia ser SSR.
- **Reflexão:** compilar view não exige hidratar tudo; o servidor continua dono da verdade e o cliente só aplica patches nomeados.

## 4. Novo desenho de pipeline

```mermaid
flowchart LR
  A[view!/AST] --> B{Intenção}
  B -->|documento| C[HTML canônico]
  B -->|partial| D[Fragmento canônico + PartialId]
  B -->|ação| E[ServerFn tipada + Operation]
  C --> F[ETag/FPC/CSP]
  D --> F
  E --> F
  F --> G[Release/edge]
```

A mesma AST gera documento e partial. Isso evita a divergência clássica de ter um template para
SSR e outro para atualização parcial.

## 5. Costuras

As costuras passam a ser quatro, com dono e gatilho:

| Costura | Dono | Gatilho |
|---|---|---|
| relógio/id | composition root | golden determinístico |
| integração intermodular | contrato publicado | serviço externo |
| assets/policy | composition root | preset/tema/Suporte/tenant |
| interação cliente-servidor | consumidor, registro fechado | formulário/partial real |

A quarta só entra com ADR no primeiro uso, como manda a tese. Ela é a mais importante
acréscimo deste plano.

## 6. Ordem revisada do protótipo

1. `view!` mínima → AST → golden/`trybuild` com span.
2. `Page`/`Shell` determinístico → `ETag sha256` → `304`.
3. `AssetPlan::strict()` + `ExternalFrame` básico.
4. Formulário `POST` com CSRF → `303` → página privada correta.
5. `PartialId` + `Swap::Replace` → fragmento canônico → cliente mínimo com Trusted Types.
6. `ServerFn<In, Out>` → erro estruturado → ação autorizada no servidor.
7. Só depois: flexibilidade `policy/dynamic`, Tailwind, SEO `@graph`, minificação medida.

Interatividade sobe para antes de flexibilidade e minificação porque é onde mora o risco de
segurança real. Minificar ou flexibilizar antes disso otimiza o caminho errado.

## 7. Gates adicionais

| Gate | Falha |
|---|---|
| `partial.registered` | `PartialId` ausente do registro |
| `swap.closed` | operação de troca fora do enum |
| `operation.authorized` | ação sem permissão declarada |
| `client.no_eval` | `new Function`/`eval`/expressão arbitrária no runtime gerado |
| `fragment.equivalent` | partial diverge do mesmo nó renderizado no documento |
| `focus.preserved` | atualização sem foco/região viva declarados |
| `cache.partial` | partial GET sem `ETag`/`Cache-Control` coerentes |

## 8. Consequência para o objetivo maior

O template-auy passa a resolver não só "gerar HTML rápido e cacheável", mas "gerar HTML que
continua seguro quando o usuário interage". Isso é condição para um projeto novo alcançar o
Maxima: o portal real tem formulários, busca, listagens e widgets; sem essa costura, a engine
seria boa apenas para páginas estáticas.

## Limites

- Nenhum protótipo foi escrito; ordem de implementação é recomendação, não execução.
- Partials e `ServerFn` ainda não foram medidos em navegador.
- ADR da quarta costura é obrigatória no primeiro uso real.
