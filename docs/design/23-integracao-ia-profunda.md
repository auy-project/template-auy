# template-auy — integração profunda com IA

> **Estado:** parcialmente implementado em 2026-12-16. Existem `PartialId` nomeado para
> transcrição, cartão, confirmação, citação e recibo; `ConfirmationId`, `ConfirmationRequest`,
> `ConfirmationResult`, as operações de aceite/recusa, o mapeamento evento→fragmento e o formulário
> nativo com CSRF, todos com teste. Transporte, autorização, fechamento do registro no macro e
> evidência humana continuam fora desta view.
> **Norma:** [`../../MODULE.md`](../../MODULE.md) e `../../../AIOA-thesis/tese/`; em divergência, o
> `MODULE.md` prevalece.
> **Documento de conjunto:** [`../../../FRAMEWORK/docs/design/07-integracao-ia-profunda.md`](../../../FRAMEWORK/docs/design/07-integracao-ia-profunda.md).

## 1. O que este crate possui neste elo

Composição SSR compilada: `view!`, `View`, `Props`, `Partial`, `PartialId`, `Operation`,
`ServerFn<In, Out>`, `Swap`, `CachePlan`, `AssetKey`/`AssetPlan`, `SeoData`, `ExternalFrame`,
`TrustedMarkup`, `JsonForScript` e `TemplateDiag`.

Em IA, o papel é: **a interface do agente é uma `View` como qualquer outra**. Ela compila antes de
rodar, projeta `SemanticNode`, não carrega estado de cliente e não avalia expressão no navegador.

Invariantes do manifesto usadas aqui: `template.no_raw_html`, `template.semantic_base`,
`template.compile_time`, `template.no_client_state`, `template.assets.declared`,
`template.canonical_bytes`, `template.operations.metadata_only` ([`../../MODULE.md:35-53`](../../MODULE.md)).

## 2. Fronteira

**Entra:** composição tipada de marcação, props, filhos, slots nomeados, `Field`/`SemanticNode`,
`Operation`, `PartialId`, `AssetKey`, metadados determinísticos e regeneração canônica de partials.

**Não entra:** `Request`, `Response`, `Session`, `Principal`, `Router`, middleware, prompt, chamada
de modelo, transporte SSE, estado serializado no cliente, HTML cru, `|safe`, template em runtime.

## 3. As quatro peças da view de agente

| Peça | Tipo | Regra |
|---|---|---|
| **Transcrição** | `Partial` com `PartialId::AgentTranscript` | mensagem é texto escapado + `SemanticNode`; markdown só por renderizador registrado |
| **Cartão de ferramenta** | `Partial` com `PartialId::AgentToolCard` | `operation_id`, estado de domínio, resultado como dado; nunca markup do modelo |
| **Confirmação** | `Operation` + `ServerFn<ConfirmationRequest, ConfirmationResult>` | formulário nativo, POST + CSRF, `303`; diff nomeado; agente não aceita |
| **Citação** | `SemanticNode` `nature: link` | `source_ref`; abrir o conteúdo passa por autorização normal |

`PartialId` é registro fechado: um partial sem `id` registrado não compila. `Swap` é fechado: o
cliente aplica apenas operações geradas, nunca `innerHTML` arbitrário.

## 4. Streaming sem runtime de template

O stream AG-UI é do `router-auy`; a view só define os fragmentos nomeados que ele regenera.

- evento de texto → atualização de um partial de transcrição;
- evento de ferramenta → partial de cartão com estado;
- `interrupt.requested` → partial de confirmação, com foco e prazo;
- `run.finished` → partial de recibo.

Cada partial é projeção determinística da mesma AST: mesma entrada, mesmos bytes, mesmo `ETag`.
Nenhum template é interpretado no cliente.

## 5. Regras de autoria

1. Saída de modelo entra como `Text` ou como prop tipada. Nunca como `TrustedMarkup`.
2. Prompt não mora no template nem em prop pública: é artefato versionado no composition root.
3. Nenhuma condição depende de estado de sessão serializado no HTML; o root resolve antes da
   primeira pintura.
4. Erro do agente usa `Field`/região viva única, com `lang`, motivo e próxima ação.
5. `ExternalFrame` para widget de terceiro; `TrustedMarkup` só do renderizador registrado.
6. `AssetKey` declarado; URL, SRI e prioridade são resolvidos no root. Nenhum script inline.
7. Confirmação pendente tem prazo, recusa fácil e retomada idempotente por `confirmation_id`.
8. Nenhuma expressão arbitrária em atributo; nenhum `onclick` gerado por dado.

## 6. Contrato proposto (não normativo hoje)

```text
PartialId::AgentTranscript
PartialId::AgentToolCard
PartialId::AgentConfirmation
PartialId::AgentCitation
Operation::ConfirmAgentEffect
Operation::CancelAgentEffect
ServerFn<ConfirmationRequest, ConfirmationResult>
ConfirmationRequest { confirmation_id: ConfirmationId, decision: Accept | Reject }
```

`ConfirmationId` é opaco e ligado à operação; `Accept` exige humano verificado no adaptador. O
template não decide autorização: ele renderiza a decisão que o caso de uso devolve.

## 7. Ameaças e provas

| Ameaça | Mecanismo | Prova proposta |
|---|---|---|
| Markup do modelo | `Text` only; sem `Raw` | `trybuild` de `String` em posição de markup |
| HTML cru de partial | AST fechada | `template.no_raw_html` |
| Estado no cliente | sem serialização | `boundary_imports` |
| Confirmação falsa | `Operation` + `ServerFn` tipada | form sem CSRF falha; aceite de agente falha |
| Streaming inacessível | região viva no partial | teste de anúncio estável |
| Byte instável | partial determinístico | duas execuções, mesmo golden |
| Asset livre | `AssetKey` fechado | `asset.missing` com opções |

## 8. Gates

Nenhum gate novo. `template.*` existentes cobrem a forma; um gate de agente só entra com sinal,
linha de base, ADR, população e teste de remoção. `evidence.semantic` com amostragem humana continua
necessário quando a superfície de agente for superfície de produto.

## 9. Limites honestos

- A view não transporta, não autentica e não autoriza; isso é `router-auy`/`auth-auy`/destino.
- A view não julga qualidade do modelo nem veracidade da resposta; citação e confirmação reduzem
  dano, não eliminam alucinação.
- Markdown renderizado é decisão de consumidor com allowlist e dono.
- Acessibilidade de streaming é melhor por desenho, não provada por gate.

## 10. Próximo comando

```bash
repo ctx module=template-auy
repo test module=template-auy
repo verify module=template-auy --strict
```

## 11. Revisão de implementação

Implementado neste crate:

- `PartialId::AGENT_TRANSCRIPT`, `AGENT_TOOL_CARD`, `AGENT_CONFIRMATION`, `AGENT_CITATION` e
  `AGENT_RECEIPT`; `AgentFragment`/`AgentStreamEvent` mapeiam cada evento a um único fragmento.
- `ConfirmationId` opaco e validado, `ConfirmationDecision`, `ConfirmationRequest`,
  `ConfirmationOutcome` e `ConfirmationResult`; `ConfirmAgentEffect`/`CancelAgentEffect` são
  operações nomeadas.
- `confirmation_form` emite formulário nativo com `_token`, `confirmation_id` e os dois caminhos
  (`accept`/`reject`), com rótulos escapados.

Ainda não implementado: o `PartialId` do macro continua aceitando um caminho livre (o registro não
é fechado em compilação); `ServerFn` é contrato, sem transporte; aceite humano, assurance e
autorização pertencem ao adaptador/destino; a acessibilidade do streaming e a amostragem com
pessoas continuam evidência humana.
