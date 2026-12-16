# F5 — Assets resolvidos e conteúdo de terceiros

> **Entrada:** F4 verde. **Saída:** `AssetPlan::strict()` com resolver no composition root,
> `ExternalFrame` por padrão e um único tipo de markup confiável produzido por renderer registrado.
> Decisões: D10, D11, D12, D19 em [`../design/02-decisoes.md`](../design/02-decisoes.md).
> Os tipos `AssetPlan`, `ExternalFrame`, `TrustedMarkup` e `RenderPolicy` vêm de P1 nos crates irmãos;
> a template apenas os reexporta em `prelude` e os projeta na AST.

## Objetivo

Permitir o que portais reais precisam — locale, tema, tenant, prioridade de rede, widgets e SRI —
sem colocar URL, hash, nonce ou HTML hostil na AST. Flexibilidade na origem, rigor na saída.

## Contrato de assets

```text
AST: AssetKey("app.entry"), AssetPosition(head|body|defer)
        ↓ composition root (fora da macro)
AssetResolver: manifesto fechado → URL versionada, ordem, integrity, crossorigin, FetchPriority, Loading
        ↓
AssetPlan::strict() → html_auy::Assets → <link>/<script> tipados
```

- AST nunca contém URL, caminho, hash, `latest`, CDN flutuante ou dado de request.
- Chave desconhecida falha `asset.missing` com `code`, `reproduce` e chaves válidas.
- URL fora do manifesto falha `asset.live`; 404 silencioso não existe.
- `strict` é default e obrigatório em HTML público/cacheável; `policy` exige nome/dono/allowlist;
  `dynamic` só no root e reduz a `strict` antes da emissão.
- Contexto de resolução é fechado: sem sessão, PII, nonce, relógio ou id aleatório.
- Ordem é estável, deduplicada por `AssetKey`; `crossorigin` acompanha SRI; LCP nunca recebe
  `loading=lazy`.

### JavaScript por página e herança global

A AST declara `ScriptRef(AssetKey, Load, Position)`; `Load` é fechado (`Module`/`Defer`) e `Position`
é `head`/`body_end`. Fragmento não emite script de documento. Para várias ou todas as páginas,
`SiteAssets::page(extra)` faz união determinística de globais + chaves da página, deduplicada por
`AssetKey` e ordenada pelo manifesto; remover asset comum exige política nomeada e ADR. Dados para o
cliente vão em `data-auy-*` tipados, endpoint JSON externo ou `JsonForScript<T>` como dado gerado —
nunca em `<script>` executável escrito na view. A saída padrão está resolvida em
[`10-skills.md`](10-skills.md) §2.

## Contrato de terceiros

`ExternalFrame` é a porta padrão:

- `<iframe>` com `sandbox` mínimo, `title` obrigatório, `referrerpolicy=no-referrer`;
- altura reservada para evitar CLS; origem separada quando possível;
- nunca `allow-scripts` junto de `allow-same-origin`;
- iframe não participa de `SemanticNode`, golden de conteúdo público nem SRI do documento.

Quando integração precisa participar do layout, existe **um** tipo opaco de markup confiável:

```rust
pub struct TrustedMarkup(/* privado */);
pub struct RenderPolicy { name, owner, allowlist_version, ... }

// só no composition root
let markup = registry.render(ExternalHtml::new(input), Policy::WidgetX)?;
```

- Construtor é privado; `From<String>`, `Raw`, `|safe`, `PreEscaped` não existem.
- `RenderPolicy` tem nome, dono, allowlist versionada e gatilho de reavaliação.
- ADR de ameaça é anexada ao diff que registra o renderer.
- `SanitizedHtml` e `TrustedMarkup` não são dois produtores: o tipo é um só, com produtor auditado.

## CSP

CSP é estática: allowlist de origem ou hash de script externo. Não existe nonce por requisição no
HTML cacheável, porque nonce quebra `sha256`/ETag, `304`, FPC e golden. Exceção só em resposta
privada não-cacheável, com ADR, população nomeada e confinamento ao adaptador.

## Arquivos

```text
crates/template-auy/src/asset.rs          # AssetKey, AssetPlan, strict/policy/dynamic
crates/template-auy/src/third_party.rs    # ExternalFrame, ExternalHtml, RenderPolicy, TrustedMarkup
crates/template-auy/tests/assets.rs       # order_and_missing_key, sri, prioridade
crates/template-auy/tests/third_party.rs  # sandbox, tipo único, ausência de From<String>
crates/template-auy/tests/ui/*.rs         # URL livre, latest, Raw, srcdoc, on*
config/assets.example.toml               # manifesto de exemplo, sem timestamp nem path absoluto
```

## Testes

- `assets.rs::order_and_missing_key`: ordem estável, dedupe, erro com chaves válidas.
- `assets.rs::sri_and_priority`: `integrity` + `crossorigin` juntos; LCP sem `loading=lazy`.
- `assets.rs::closed_context`: dois contextos fechados iguais produzem o mesmo `AssetPlan`.
- `third_party.rs`: iframe tem sandbox/title/referrerpolicy; markup direto exige renderer registrado.
- `third_party.rs::single_trusted_type`: nenhum `From<String>` e nenhum segundo tipo público.
- `ui/asset_live.rs`: URL literal ou `latest` falha com span.
- `ui/third_party_raw.rs`: `srcdoc`, `on*` e `Raw` falham.
- `client.rs`: varredura do JS externo proíbe `eval`, `new Function` e `innerHTML` direto.

## Gates

| Gate | Condição de falha | Status | Ativação |
|---|---|---|---|
| `template.assets.declared` | URL/hash na AST ou chave desconhecida sem erro | derivado | ativo em F5 |
| `asset.missing` / `asset.live` | `AssetKey` ausente ou URL fora do manifesto | derivado | ativo em F5 |
| `template.third_party.isolated` | terceiro entra sem iframe estrito ou política registrada | derivado | ativo em F5 |
| `template.no_raw_html` | segundo produtor de markup confiável aparece | derivado | ativo em F5 |
| `client.no_eval` | JS externo usa `eval`/`new Function`/`innerHTML` direto | candidato → ativo | promovido nesta fase com asset versionado |
| `sri.external` | asset externo sem `integrity`/`crossorigin` quando exigido | candidato | ativo em F6 com adaptador |

## Teste de remoção

| Gate | Remoção | Diferença esperada |
|---|---|---|
| `template.assets.declared` | aceitar URL literal na AST | `ui/asset_live.rs` passa a compilar; ETag muda por deployment |
| `asset.missing` | resolver chave ausente para string vazia | 404 silencioso volta; teste perde o erro acionável |
| `template.third_party.isolated` | permitir `allow-scripts` + `allow-same-origin` | teste de sandbox falha |
| `client.no_eval` | desligar varredura do asset | `eval` entra no cliente sem detecção |

## DoD

- [ ] `AssetPlan::strict()` resolve chaves contra manifesto fechado, com ordem e SRI estáveis.
- [ ] `policy`/`dynamic` reduzem a plano estrito antes da emissão; nenhum nonce/sessão/relogio na decisão.
- [ ] Terceiro entra por `ExternalFrame` por padrão; renderer registrado produz o único tipo confiável.
- [ ] ADR de ameaça anexada ao diff que registra qualquer renderer.
- [ ] CSP estática sem nonce em HTML cacheável; nenhum `<script>` inline.
- [ ] `client.no_eval` promovido a ativo com evidência do asset versionado.

Adições das skills locais ([`10-skills.md`](10-skills.md) §3.1): prioridade, dimensões, SRI e CSS
crítico pertencem a `html-auy`/`css-auy`; a template só declara `AssetKey` e aplica a política de CSP.

## Próxima etapa

[`07-adaptador-e-entrega.md`](07-adaptador-e-entrega.md) — transformar metadados em headers no
adaptador, mantendo `CachePlan`, `ETag` e CSP fora da view.
