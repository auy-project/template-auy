# 11 — Tarefas prévias em html-auy e css-auy

> Diamante de dependência: `template-auy` não deve reimplementar `Asset`, `Assets`, `Src`,
> `Markup` ou `Page`. Antes do protótipo da macro, as duas crates irmãs precisam expor uma
> superfície que permita `AssetPlan` flexível sem abrir URL livre no template.

## Princípio

Toda extensão vem em **escada de rigor**:

```text
strict (default)  →  policy (validado)  →  dynamic (experimental, auditado)
```

- `strict`: href estático, política fechada, ordem determinística, SRI opcional mas verificável.
- `policy`: valores vindos de dados, mas validados por política nomeada e dono.
- `dynamic`: só no composition root; nunca em `view!`; precisa de ADR e gate.

Se só existir a forma flexível, ela vira o caminho normal e o contrato de cache morre.

## Tarefas em html-auy

| ID | Tarefa | Critério de aceite |
|---|---|---|
| H1 | Separar `AssetKind` em `Style`, `Script`, `Font`, `Preload`, `Image`, `Media` | `Page` continua emitindo ordem canônica; nenhum elemento novo em `html!` |
| H2 | Tornar `Asset` genérico em `Href` validado, mantendo `Asset::style(&'static str)` como constructor estrito | `Asset::from_policy(...)` só com `AssetPolicy`; nenhum `From<&str>` público |
| H3 | Expor `AssetPolicy` com campos fechados: `same_origin`, `immutable`, `sri`, `crossorigin`, `referrerpolicy`, `priority`, `media`, `order` | toda política tem dono e `Hash` determinístico; nenhum `bool` solto |
| H4 | Elevar dedupe e ordenação de `Assets` a contrato documentado | dois planos com o mesmo conjunto produzem a mesma ordem; teste de golden |
| H5 | Criar `AssetPlan` builder: `insert_strict`, `insert_policy`, `merge`, `resolve` | `strict()` falha se qualquer entrada for `policy/dynamic`; `trybuild` cobre |
| H6 | Permitir `data-*` de prioridade apenas por tipos `FetchPriority`/`Loading`, nunca string | LCP não recebe `loading="lazy"`; body determinístico |
| H7 | Expor `ExternalFrame` como primitivo de iframe estrito | sandbox mínimo, `referrerpolicy`, `title` obrigatório, sem `allow-scripts` com `allow-same-origin` simultâneo |
| H8 | Documentar que `TrustedMarkup` não é escape hatch, mas produto de renderer registrado | nenhum `From<String>`; auditoria e política nomeadas |

Arquivos de partida: `../html-auy/crates/html-auy/src/shell.rs`, `../html-auy/docs/design/07-js-e-assets.md`, `../html-auy/docs/design/09-desempenho-e-cache.md`.

## Tarefas em css-auy

| ID | Tarefa | Critério de aceite |
|---|---|---|
| C1 | Publicar `Asset::style` tipado reexportando o contrato de `html-auy`, sem dependência normal nova | feature `document` continua opcional e unidirecional |
| C2 | Formalizar política de hash de saída: nome do arquivo muda com conteúdo, sem hash-scoping de classe em v1 | `AssetPolicy.immutable = true` quando hash de conteúdo presente |
| C3 | Declarar ordem de camadas também no manifesto de assets | `tokens < reset < base < components < state < utilities < tailwind < a11y < print` |
| C4 | Expor `tw_policy()` com allowlist versionada, sem registrar classes em runtime | `tailwind` continua feature explícita; classes fora da allowlist falham |
| C5 | Golden compartilhado `assets.manifest.json` entre CSS, Tailwind e html-auy | ordem, hashes e SRI idênticos em dois builds |

Arquivos de partida: `../css-auy/docs/design/10-integracoes.md`, `../css-auy/docs/design/04-determinismo.md`, `../css-auy/docs/design/06-tailwind.md`.

## Tarefas de integração

| ID | Tarefa | Critério |
|---|---|---|
| I1 | Definir contrato de `AssetPlan` entre composition root e `view!` | macro só recebe chaves/plano; nenhuma URL crua |
| I2 | Definir chave de cache derivada do plano | valores fechados; sem sessão/PII/relogio |
| I3 | Definir manifesto de release com ordem, hash e SRI | `repo gen --check` comparável byte a byte |
| I4 | ADR nova quando aparecer quarta costura | dono, gatilho observado e alternativa real |

## Ordem recomendada

1. H1–H4 + C1–C3: contrato base determinístico.
2. H5 + I1–I3: `AssetPlan` e manifesto.
3. H6 + C4: prioridade e Tailwind sob política.
4. H7 + H8 + D12: porta de terceiros e markup confiável.

Só depois disso começa o protótipo de `view!`. Fazer o contrato de assets antes da macro evita
reintroduzir `Raw` por pressão de integração.

## Limites

- Nenhuma crate irmã foi alterada; este é plano de preparação.
- A API ilustrativa pode mudar no protótipo; o que não muda é a escada de rigor.
