# Orquestração de scripts e prioridade de assets

> Estado: `AssetKey`, `AssetPlan`, `ResolvedAsset`, `CachePlan`, `VaryKey` e `JsonForScript` são
> contrato existente. Este documento fixa o que a view decide sobre o ciclo de vida e o que
> pertence ao adaptador, ao app ou ao edge.

## 1. Fronteira

```text
AST/componente ──> AssetKey (enum fechado do consumidor)
                ──> AssetResolver (composition root)
                ──> ResolvedAsset { chave, Asset (URL, MIME, SRI, CORS), ordem, prioridade, mídia }
                ──> Page/Shell do html-auy

template-auy:  declara chave, posição no documento e JSON-LD; transporta CachePlan e SeoData
router-auy:    Link header, 103, CSP, cache, Vary, serving
app:           conteúdo de /sw.js, workers, analytics, chat
Caddy/CDN:     compressão, HTTP/3, 103 quando suportado
```

A view nunca escreve URL, `<script>`, `<link>` ou header.

## 2. Decisões e onde são resolvidas

| Decisão | Contrato |
|---|---|
| Qual asset lógico entra | `AssetKey` fechado, declarado na AST |
| Ordem relativa | ordem do manifesto fechado; `AssetPosition` (`head`/`body_end`) é colocação no documento; `AssetOrder` (`First`/`Normal`/`Last`) só via `AssetPolicy` no root |
| Prioridade | `ResolvedAsset.priority`, resolvida no root |
| SRI e CORS | `AssetPolicy`, resolvida no root |
| Classe de cache | `CacheClass`, no `CachePlan` do adaptador |
| Dimensões de `Vary` | `VaryKey` fechado, no `CachePlan` |
| Presença de JSON-LD | `JsonLd` vindo do root |
| Partial e swap | `PartialId` + `Swap` |

### 2.1 Declaração de asset

```text
@asset("app.js", head);
@asset("analytics.js", body_end);
```

- Chave: string literal, validada pela gramática de `AssetKey`.
- Posição: identificador `head` ou `body_end`; string não compila.
- Só na raiz da view: nunca dentro de elemento, bloco, componente ou `Partial`.
- Repetição idêntica deduplica; a mesma chave em posições diferentes falha
  (`asset.duplicate`).
- A declaração não carrega URL, hash, SRI ou prioridade: isso é do manifesto/root.

## 3. O que o template não decide

- Headers HTTP, `Link`, `103`, `Speculation-Rules`, compressão: `router-auy`.
- Conteúdo de service worker, Web Worker ou analytics: app.
- HSTS, TLS, HTTP/3: Caddy.
- Vocabulário Schema.org e `@id`: root `auy`.
- Medição: `log-auy`.

## 4. Prioridade e LCP

| Caso | Regra |
|---|---|
| Imagem LCP | `<img>` com `width`/`height`, `srcset`+`sizes`, `fetchpriority="high"`; nunca `loading="lazy"` |
| Imagem fora da dobra | `loading="lazy"` com dimensões; sem `fetchpriority="low"` combinado |
| Fonte crítica | `Preload::font` (normaliza `type="font/woff2"` e `crossorigin`) |
| JS crítico | `Hint::ModulePreload` |
| CSS crítico | asset `First`, um bundle com `@layer` |
| Terceiro | `preconnect` só se usado antes da primeira requisição |

`fetchpriority` é progressive enhancement: sem ele, vale a heurística do navegador. No máximo
uma ou duas prioridades altas por documento. É regra de autoria: os tipos não impedem
`loading="lazy"` junto de `fetchpriority="high"`.

## 5. Póstumo e progressivo

- O conteúdo que SEO/IA precisa é o markup da primeira resposta; `template.no_client_state`
  proíbe VDOM, hidratação, ilha com estado serializado e expressão avaliada no cliente.
- Interação enriquece por partial (`Swap`) vindo do servidor, não por script que constrói o
  conteúdo.
- Service worker, Web Worker e analytics são assets do app; a view só declara a chave.
- JSON-LD é `JsonLd` no documento; `JsonForScript` é para JSON não-LD, nunca para injetar
  metadado por JS.
- Analytics póstumo não pode injetar JSON-LD ou conteúdo crítico: crawler de IA não executa JS.

## 6. Ressalvas HTTP/Caddy

- `Vary: Accept-Encoding` é default do `CachePlan`: se o Caddy comprime, remova a dimensão com
  `CachePlan::without_vary(VaryKey::AcceptEncoding)` para manter um dono só.
- `103` e `Speculation-Rules` não são decididos pela view; são política opcional do adaptador.
- Speculation Rules inline conflitam com a proibição de script inline; se adotadas, via header.
- O template não promete cache hit: o Caddy não cacheia e o CDN é opcional.

## 7. Invariantes provados

| Garantia | Regra | Teste |
|---|---|---|
| `assets.key_closed` | asset entra por `AssetKey`; chave fora do manifesto falha com `asset.missing` | `tests/assets.rs::missing_key_fails_with_code`, `::plan_is_deterministic_regardless_of_insertion` |
| `assets.site_union` | conjunto global + página é unido sem duplicata | `tests/assets.rs::site_assets_union_is_deduplicated` |
| `content.initial_html` | conteúdo crítico não depende de JS no cliente; sem eval ou sink de HTML | `tests/client.rs::client_has_no_eval_or_html_sink` |
| `assets.position_closed` | `AssetMeta.position` é o enum fechado `head`/`body_end` | `tests/assets.rs::asset_metadata_position_is_closed` |
| `assets.declared` | `@asset` na raiz, chave literal, posição fechada; conflito falha | `tests/assets.rs::view_declares_assets_as_typed_metadata`, `tests/asset_ui.rs` |

Limite de prioridade alta, LCP não `lazy` e worker declarado são regras do app/root: a prioridade
chega resolvida em `ResolvedAsset` e o worker é só uma `AssetKey`. `tests/html_contracts.rs`
prova que os tipos expõem dimensões e `fetchpriority`; não prova que a combinação foi usada bem.

## 8. Não fazer

- Não escrever `<script>` ou `<link>` na view.
- Não criar runtime de hidratação, ilha ou estado no cliente.
- Não colocar analytics, chat ou personalização no template.
- Não duplicar compressão ou `Vary` com o Caddy.
- Não pré-renderizar por `User-Agent` no edge: seria segunda representação.

## 9. Critério de aceitação

Nenhum script ou hint escrito à mão; prioridade resolvida no root; conteúdo na primeira resposta;
worker/SW/analytics como assets do app; nenhuma decisão de header no template. “LCP não lazy” é
regra de autoria revista, não gate automático.
