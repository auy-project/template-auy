# F6 — Adaptador e entrega

> **Entrada:** F5 verde. **Saída:** metadados (`CachePlan`, `AssetPlan`, `SeoData`,
> `PartialResponse`) aplicados pelo adaptador HTTP; `template-auy` continua sem `Request`/`Response`.
> Decisões: D16 em [`../design/02-decisoes.md`](../design/02-decisoes.md).

## Objetivo

Traduzir o artefato para a rede sem transformar a engine em framework. A view produz bytes canônicos
e metadados; o adaptador escreve status, `Content-Type`, `Cache-Control`, `ETag`, `Vary` e CSP.
Nenhum handler decide.header por texto livre e nenhum `HtmlResponse` público aparece na API do crate.

## Contrato de metadados

```rust
pub struct CachePlan {
    pub class: CacheClass,          // Public | Private | PartialGet | Mutation | NoStore
    pub etag: Sha256,               // sha256 dos bytes canônicos
    pub vary: &'static [VaryKey],   // Accept-Encoding + dimensões fechadas do root, inclusive config_version
    pub csp: CspPlan,               // estática; sem nonce
}

pub struct Rendered {
    pub markup: html_auy::Markup,
    pub cache: CachePlan,
    pub assets: AssetPlan,
    pub seo: SeoData,
    pub partial: Option<PartialResponse>,
}
```

`Rendered` é dado. O adaptador converte `Rendered` em resposta HTTP; a conversão é externa ao crate.

## Regras de entrega

| Classe | Headers derivados | Observação |
|---|---|---|
| `Public` | `public, no-cache`, `ETag sha256`, `Vary: Accept-Encoding`, `304` estável | FPC/CDN; sem PII/nonce/relogio no corpo |
| `Private` | `private, no-cache`, `ETag` | autenticado/formulário; `no-store` proibido em página navegável |
| `PartialGet` | cacheável por `PartialId + contexto fechado` | `Vary` restrito; POST não é cacheado publicamente |
| `Mutation` | `303` por padrão; sem cache público | CSRF/autorização decididas antes da view |
| `NoStore` | `Cache-Control: no-store`; sem `304` | upload/segredo efêmero; adaptador não revalida |

- Asset versionado: `public, max-age=31536000, immutable`, `integrity` e `crossorigin`.
- `304` é calculado antes de gerar o corpo quando o ETag bate; o hash vem do golden canônico de F2
  e muda com bytes, `AssetPlan` ou `config_version`. O corpo canônico é o mesmo.
- CSP vem de `CspPlan`, nunca de valor por request; nonce só na exceção privada com ADR.
- `Content-Type` e charset são derivados, nunca escritos na view.
- Invalidação é por escopo de módulo; `Cache::flush()` global não existe.

## Arquivos

```text
crates/template-auy/src/cache.rs        # CachePlan, CacheClass, Sha256, VaryKey, CspPlan
crates/template-auy/src/rendered.rs     # Rendered, SeoData, PartialResponse
crates/template-auy/tests/cache.rs      # classes, 304, Vary, ausência de nonce/PII
crates/template-auy/tests/seo.rs        # @graph determinístico, canonical/hreflang ordenados
crates/template-auy/adapters/example/   # adaptador de exemplo, fora do crate publicado
crates/template-auy/tests/headers.rs      # 304, Vary, ETag derivado e immutable
```

O diretório `adapters/example/` é referência de integração, não quarto crate: não tem publicação,
não altera dependências do núcleo e não é dono de regra de renderização.

## Testes

- `cache.rs`: mesma entrada produz o mesmo `Sha256`, `Vary` e `Cache-Control` derivado.
- `cache.rs::no_nonce`: nenhum campo de `CachePlan` carrega nonce, sessão, PII, relógio ou id.
- `cache.rs::partial`: `PartialGet` cacheável; `Mutation` não cacheado publicamente.
- `seo.rs`: canonical/hreflang e `@graph` ordenados, sem `HashMap`, sem string aleatória.
- `headers.rs`: adaptador de exemplo emite `304` estável e `immutable` para asset versionado.
- `ui/no_response.rs`: `Request`, `Response`, `HeaderMap` ou `IntoResponse` em API pública falham.
- `browser.rs`: evidência de foco/região viva é `manual`/`pending` até execução real (F8).

## Gates

| Gate | Condição de falha | Status | Ativação |
|---|---|---|---|
| `template.cache.metadata_only` | view escreve header ou recebe request/response | derivado | ativo em F6 |
| `template.canonical_bytes` | ETag não é `sha256` dos bytes canônicos | derivado | ativo desde F2, verificado aqui |
| `cache.canonical` | nonce/PII/relogio entra em corpo público ou `Vary` | candidato → ativo | promovido nesta fase com `cache.rs::no_nonce` |
| `cache.asset` | asset versionado sem `immutable` no adaptador | candidato → ativo | promovido nesta fase |
| `cache.partial` | partial POST cacheado publicamente | candidato → ativo | promovido nesta fase com `cache.rs::partial` |
| `sri.external` | asset externo sem `integrity`/`crossorigin` | candidato → ativo | promovido nesta fase |
| `focus.preserved` | foco/região viva ausentes em evidência real | candidato | ativo em F8 com navegador/AT |
| `a11y.field` / `seo.graph` | campo/grafo ausente ou não determinístico | candidato | `seo.graph` ativo aqui; `a11y.field` em F8 |
| `browser.evidence` | promessa de contraste/leitor de tela sem medição | manual | nunca ativo por gate interno |

## Teste de remoção

| Gate | Remoção | Diferença esperada |
|---|---|---|
| `template.cache.metadata_only` | expor `HtmlResponse` com header na crate | `ui/no_response.rs` passa a compilar |
| `cache.canonical` | permitir nonce no corpo | `cache.rs::no_nonce` falha; ETag por request muda |
| `sri.external` | omitir `crossorigin` | teste de SRI perde a correlação |
| `focus.preserved` | remover `FocusRegion` do fragmento | evidência de navegador muda; gate manual permanece pendente |

## DoD

- [ ] `Rendered` contém markup + metadados; nenhum `Request`/`Response`/`HeaderMap` na crate.
- [ ] Adaptador de exemplo emite `public, no-cache` + ETag + `Vary`, `private, no-cache`, `304` e
      `immutable` por classe, com teste.
- [ ] `cache.canonical`, `cache.partial`, `sri.external` e `cache.asset` promovidos a ativos com evidência anexada.
- [ ] `SeoData`/`@graph` determinísticos e versionados no golden.
- [ ] `focus.preserved` e `a11y.field` permanecem candidatos até F8.
- [ ] `repo verify module=template-auy --strict` verde 2× quando o CLI existir; até lá, o fallback é
      `cargo test --workspace --all-features` + `repo gen --check`, com dono do CLI registrado em `11` §6.

Adições das skills locais ([`10-skills.md`](10-skills.md) §3): CSP fechada com ADR de desvio da
skill de segurança e headers de segurança no adaptador de exemplo, nunca na AST.

## Próxima etapa

[`08-release-e-paridade.md`](08-release-e-paridade.md) — release fora do runtime, minificação medida
e modo `parity` para migração incremental.
