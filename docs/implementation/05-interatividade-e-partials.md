# F4 — Interatividade SSR e partials

> **Entrada:** F3 verde. **Saída:** formulário nativo, `Operation`, `ServerFn<In, Out>`, `PartialId`,
> `Swap` e runtime cliente mínimo — documento e fragmento pela mesma AST.
> Decisões: D14, D15, D16 em [`../design/02-decisoes.md`](../design/02-decisoes.md).

## Objetivo

Cobrir a metade interativa sem virar framework HTTP e sem segunda engine. O padrão é navegação HTML:
GET idempotente para leitura/busca, POST → `303 See Other` → GET para mutação. Swap é otimização
quando o consumidor registrar o partial; não é default obrigatório.

## Contrato

| Tipo | Papel | Dono |
|---|---|---|
| `Operation` | identificador semântico da ação, em metadado | consumidor registra; AST só referencia |
| `Path` | caminho registrado | consumidor/adaptador |
| `Permission` | requisito de autorização, metadado | middleware decide |
| `Action` | ligação tipada entre form e `Operation` | gerada na view; sem URL livre |
| `ServerFn<In, Out>` | chamada no servidor, validada no adaptador | consumidor implementa; `Out` vira partial/página |
| `PartialId` | nome fechado do fragmento | registrado na AST |
| `Swap` | `{Replace, Prepend, Append, Before, After, Update, Remove}` fechado | gerado na view |
| `Trigger` | `{Submit, Load, Intersection}`; sem `hx-on`/`js:` | gerado na view |
| `CsrfField` | campo gerado pelo consumidor | nunca string solta na AST |

`Request`, `Response`, `Session`, `Principal`, `Router` e `Middleware` não aparecem em nenhuma
assinatura pública. `Operation`/`Permission` são dados; decidir é papel do middleware.

## Arquivos

```text
crates/template-auy/src/interaction.rs    # Operation, Action, ServerFn, Path, Permission
crates/template-auy/src/partial.rs        # PartialId, Swap, Trigger, PartialResponse
crates/template-auy/src/form.rs           # Form, CsrfField, method override tipado
crates/template-auy/tests/partial.rs      # dom_equivalence, focus, aria-live
crates/template-auy/tests/ui/*.rs         # operação desconhecida, swap inválido, request na view
assets/auy-mini.js                        # AssetKey "auy-mini" registrado em P1a; versão vem do manifesto
```

## Fluxo de uma mutação

```mermaid
sequenceDiagram
  participant B as Navegador
  participant A as Adaptador do consumidor
  participant V as view!/AST
  B->>A: POST /action (Operation + CsrfField)
  A->>A: autentica, autoriza, valida In
  A->>V: DTO tipado
  V-->>A: PartialResponse(Markup, Swap, FocusRegion)
  A-->>B: 303 → GET ou fragmento quando registrado
```

Na porta padrão, o adaptador responde `303`; quando o partial foi registrado, pode responder o
fragmento com `Content-Type` definido pelo adaptador. O cliente mínimo intercepta submit, envia
dados, aplica `Swap`, move foco para `FocusRegion` e atualiza região viva. Ele não escolhe URL,
não monta HTML, não avalia expressão e não sanitiza HTML hostil.

## Regras do cliente

- JS é asset externo com hash, `type="module"`/`defer`, CSP sem `unsafe-inline`/`unsafe-eval`.
- Atributos gerados são fechados (`data-auy-*`); nenhum `on*` escapa do gerador.
- Swap usa parse do servidor + `replaceChildren()`/`setHTML()` com Trusted Types quando disponível;
  nunca `innerHTML` direto em dado não confiável.
- Fragmento e documento saem do mesmo `walk()` da AST (`fragment.equivalent`).
- Sem VDOM, hidratação, ilhas com estado serializado ou grafo reativo: "partial nomeado" é o
  vocabulário permitido; "ilha" não entra na API nem na documentação normativa.

## Testes

- `partial.rs::dom_equivalence`: renderizar o mesmo dados como documento e como fragmento produz DOM
  normalizado igual na região selecionada.
- `form.rs`: GET busca, POST mutante com `CsrfField`, `303` por padrão, method override tipado.
- `operation.rs`: `Operation` desconhecido, `Permission` não declarado e `Path` livre falham.
- `server_fn.rs`: `In` inválido não chega à view; `Out` mapeia para `PartialId` ou página.
- `client.rs`: nenhum `eval`, `new Function`, `innerHTML`, `hx-on`, `js:`, `x-html` no asset e nos golden.
- `ui/request_in_view.rs`: `Request`/`Response`/`Principal` em props falha.
- `ui/swap_invalid.rs`: `Swap::Anything` ou string de swap falha.

## Gates

| Gate | Condição de falha | Status | Ativação |
|---|---|---|---|
| `template.fragment.equivalent` | documento e partial divergem ou usam engine diferente | derivado | ativo em F4 |
| `template.operations.metadata_only` | `Operation`/`Permission` usado como autoridade | derivado | ativo em F4 |
| `template.no_client_state` | VDOM/hidratação/estado serializado/`eval` aparece | derivado | ativo em F4 |
| `form.method_closed` | método livre ou mutação sem CSRF | derivado | ativo em F4 |
| `path.registered` / `swap.closed` | caminho ou swap fora do registro | derivado | ativo em F4 |
| `partial.registered` | `PartialId` ausente do registro | derivado | ativo em F4 |
| `client.no_eval` | `eval`/`new Function`/`innerHTML` no cliente | candidato | ativo em F5 com asset versionado |
| `focus.preserved` | foco/região viva ausentes no fragmento | candidato | ativo em F8 com evidência de navegador |
| `cache.partial` | partial POST cacheado publicamente | candidato | ativo em F6 com `CachePlan` |

## Teste de remoção

| Gate | Remoção | Diferença esperada |
|---|---|---|
| `template.fragment.equivalent` | gerar fragmento por segunda macro | `dom_equivalence` falha; dois golden divergem |
| `template.operations.metadata_only` | aceitar `Request` em props | `ui/request_in_view.rs` passa a compilar |
| `form.method_closed` | aceitar method string | CSRF/método fora do registro não são detectados |
| `client.no_eval` | desligar varredura do asset | `eval` entra no JS sem falha |

## DoD

- [ ] Formulário GET/POST, CSRF e `303` por padrão com teste de integração.
- [ ] `ServerFn<In, Out>` com validação de `In` no adaptador e mapeamento de `Out`.
- [ ] `PartialId`/`Swap`/`Trigger` registrados e fechados; partial pela mesma AST.
- [ ] Nenhum `Request`/`Response`/`Session`/`Principal`/`Router` na API pública.
- [ ] Cliente não usa `eval`, não serializa estado e não monta HTML.
- [ ] Gates derivados ativos; candidatos permanecem candidatos até F5/F6 com evidência.

Adições das skills locais ([`10-skills.md`](10-skills.md) §3): região viva pré-existente, cliente
ESM único com reporter de erro, proibição explícita de `innerHTML`, hidratação e estado de módulo.

## Próxima etapa

[`06-assets-e-terceiros.md`](06-assets-e-terceiros.md) — resolver `AssetKey`, isolar terceiros e
unificar o único tipo de markup confiável.
