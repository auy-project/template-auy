# Metadados que viram headers HTTP

> Estado: `CachePlan`, `CacheClass`, `VaryKey` e `CspPlan` são contrato existente. Este documento
> fixa a fronteira com o adaptador e com o Caddy; nenhum campo novo é proposto.

## 1. Fronteira

```text
template-auy: CacheClass, Sha256(ETag), VaryKey, CspPlan, SeoData
                     │  Rendered
router-auy:   CachePlan, Csp, OriginPolicy, CookiePolicy, Conditional  ──> headers
                     │
Caddy:        TLS, HSTS, HTTP/3, compressão, access log
```

O template **declara metadado**; o router **escreve o header**; o Caddy **entrega**. A view nunca
escreve `Cache-Control`, `CSP` ou `Vary` como texto.

## 2. O que já existe

| Tipo | Valores | Header derivado |
|---|---|---|
| `CacheClass` | `Public`/`PartialGet` → `public, no-cache`; `Private` → `private, no-cache`; `Mutation`/`NoStore` → `no-store` | `Cache-Control` |
| `VaryKey` | `AcceptEncoding`, `ConfigVersion`, `Locale`, `Theme`, `Contrast`, `Motion`, `TextScale` | `Vary` |
| `CachePlan` | classe + `Sha256` + `Vec<VaryKey>` + `CspPlan` | `ETag`, `Vary`, CSP |
| `CspPlan` | `script-src`, `style-src`, `object-src`, `base-uri` | `Content-Security-Policy` |
| `SeoData` | canonical, alternates, graph version | metadado do adaptador |

`CachePlan::new` já inclui `Vary: Accept-Encoding` e CSP self-only. `Vary` é enum fechado:
não existe dimensão arbitrária, `User-Agent` ou `Vary: *`.

## 3. Mapping com a entrega Caddy

| Metadado do template | Header | Camada que escreve | Caddy |
|---|---|---|---|
| `CacheClass::Public` | `Cache-Control: public, no-cache` | router | passa; CDN pode aplicar `s-maxage` |
| `CacheClass::Private` | `private, no-cache` | router | não cachear |
| `CacheClass::Mutation` | `no-store` | router | não cachear |
| `CacheClass::NoStore` | `no-store` | router | upload/segredo efêmero; nunca `304` |
| `CacheClass::PartialGet` | `public, no-cache` | router | fragmento GET; contexto fechado no `Vary` |
| `Sha256` dos bytes | `ETag` | router | passa; `304` antes do handler |
| `VaryKey::AcceptEncoding` | `Vary: Accept-Encoding` | router | só se a origem varia o encoding |
| `VaryKey::Locale/Theme/...` | dimensão nomeada | router | fragmenta cache: declarar por necessidade |
| `CspPlan` | CSP estática | router | nunca reescrever |

## 4. Ressalvas para o Caddy

1. **Compressão.** Se o Caddy usa `encode`, ele gerencia `Accept-Encoding`; a origem não deve
   variar por encoding ao mesmo tempo. `CachePlan::new` inclui a dimensão por default: em
   deployment com Caddy comprimindo, remova-a no composition root com
   `CachePlan::without_vary(VaryKey::AcceptEncoding)` (ou sirva as variantes). Uma camada só.
2. **Cache compartilhado.** O Caddy não tem cache HTTP embutido: `s-maxage` não é uma decisão do
   template. Só existe se houver CDN à frente.
3. **HSTS/Permissions-Policy.** Não passam pelo template; são Caddy/edge.
4. **Nonce.** CSP com nonce não entra em HTML cacheável (`template.cache.metadata_only`); nesse
   caso o Caddy não deve remover nem alterar o header.

## 5. Regras

1. `Vary` só por `VaryKey`; dimensão nova é ADR no enum, não string.
2. `ETag` é o `Sha256` já calculado sobre os bytes canônicos; o template valida o hex e não calcula o hash.
3. Classe de cache é da operação, não da view: mutação nunca é pública.
4. Template não emite HSTS, CORS, cookie, compressão ou header de CDN.
5. `CspPlan::self_only()` não tem nonce. Anexar nonce é decisão explícita do adaptador e só é válida quando a resposta não é cacheável; o tipo não impede a combinação.
6. A ordem de `Vary` é a ordem de declaração de `VaryKey`, determinística mas não alfabética pelo
   nome do header. `vary_header()` vazio significa que a origem não declara `Vary`.

## 6. Garantias testáveis aqui

| Garantia | Regra | Teste |
|---|---|---|
| `vary.closed_set` | `Vary` só aceita `VaryKey`; o header é determinístico e sem repetição | `tests/cache.rs::classes_derive_cache_control_and_304`, `::vary_is_sorted_unique` |
| `cache.class_mapping` | cada classe mapeia para um único `Cache-Control`; mutação/upload não usam 304 | `tests/cache.rs::classes_derive_cache_control_and_304` |
| `csp.default_static` | o default é `'self'` sem nonce | `tests/cache.rs::csp_has_no_nonce` |
| `vary.single_owner` | a dimensão `Accept-Encoding` pode ser removida quando o Caddy comprime | `tests/cache.rs::without_vary_removes_only_the_named_dimension`, `::removing_every_vary_dimension_is_empty_and_idempotent` |

`ETag` dos bytes emitidos é do adaptador/release (o template recebe o hash pronto), e “sem nonce em
HTML cacheável” é regra do adaptador: `CspSource` aceita nonce e `CachePlan` não acopla a CSP à
classe.

## 7. Não fazer

- Não escrever header na view ou no template gerado.
- Não criar `VaryKey` para `User-Agent` ou `Origin` (CORS é do router).
- Não duplicar compressão ou `Vary: Accept-Encoding` com o Caddy.
- Não tratar `CacheClass::Public` como permissão de cache longo: o TTL é do plano do router/CDN.

## 8. Critério de aceitação

Nenhum header como string no template; `Vary` fechado; `ETag` é o hash recebido; `CspPlan::self_only`
é o default sem nonce; uma única camada de compressão entre origem e Caddy.
