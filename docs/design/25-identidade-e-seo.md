# Identidade de página: o que o template monta

> Estado: `SeoData` é contrato existente; nenhum campo novo é proposto aqui. Este documento fixa a
> fronteira da montagem. O contrato normativo é [`../../MODULE.md`](../../MODULE.md).

## 1. Fluxo

```text
router_auy::Href ──> html_auy::ExternalUrl/Href ──> ShellData (head)
                                                     │
db-auy/auth-auy ──> root auy (grafo, @id) ──> JsonLd ─┘
                                                     ▼
                                   template: Page + SeoData ──> Rendered
                                                                  │
                                                            adaptador publica
```

O template **monta**; não decide identidade, vocabulário ou URL.

## 2. O que o template possui

- `SeoData`: `canonical: Option<Href>`, `alternates: Vec<AlternateLink>` ordenados por idioma e
  `graph_version`. É metadado entregue ao adaptador, não markup.
- `Rendered`: markup + `CachePlan` + `AssetPlan<StrictPlan>` + `SeoData`.
- A composição da `Page` e a ordem determinística dos valores recebidos.

O `<head>` em si é emitido pelo `html-auy`: title, description, robots, canonical, manifest,
alternates, Open Graph e JSON-LD. O template não escreve `<meta>` nem `<script>`.

## 3. Regras

1. **Nenhum literal de identidade.** URL, `@id`, path especial ou schema não aparecem como string;
   chegam tipados do router ou do root.
2. **Canonical da rota.** Nunca derive de `Host`, header ou `Session`; `Request` não entra na view
   (`template.operations.metadata_only`).
3. **Sem vocabulário.** O template não conhece `Organization`, `Product` ou `BreadcrumbList`; só
   transporta `JsonLd` já validado.
4. **Determinismo.** Ordem estável, sem `HashMap`; mesma entrada, mesmos bytes
   (`template.canonical_bytes`). `@graph` é versionado no consumidor; o template só transporta a
   versão em `SeoData`.
5. **Documento completo.** Metadado de identidade não vai em partial.

## 4. Quem fornece cada valor

| Valor no documento | Fornecedor |
|---|---|
| `canonical` | `router-auy` (`Href` da rota) |
| `hreflang` alternates | rotas de locale do `router-auy` |
| `og:url`, `og:title`, `og:description` | derivados do documento no `html-auy` |
| `og:image`, `og:type` | app, via `OpenGraph` |
| `meta robots` | app/rota, via `Robots` |
| `manifest`, ícones PWA | app, via `Pwa`/`LUrl` |
| JSON-LD de página | root `auy` (merge do grafo) |
| JSON-LD de entidade | root `auy`, com fatos de `db-auy`/`auth-auy` |

## 5. Lacunas e não-objetivos

- `SeoData` não ganha campo para `manifest`, ícone ou `opensearch`: eles são `<link>` do
  `html-auy` e assets do router.
- `SeoData` não ganha `@graph` completo: o grafo é `JsonLd` no `Page`; `SeoData` carrega só a
  versão publicada.
- Não gerar `sitemap.xml`, `robots.txt` ou `llms.txt` no template: ele não escreve arquivo.
- Não mover validação de Schema.org para o template: o `html-auy` valida JSON e escape; o root
  valida semântica.

## 6. Garantias testáveis aqui

| Garantia | Regra | Teste |
|---|---|---|
| `seo.alternates_sorted_unique` | alternativa de idioma repetido é ignorada e a lista fica ordenada por `lang` | `tests/seo.rs::alternates_are_sorted_by_language`, `::alternates_dedupe_by_language` |
| `seo.graph_version_exposed` | `graph_version` é devolvido como recebido, sem interpretação | `tests/seo.rs::graph_version_is_transported` |
| `seo.canonical_transported` | o `Href` do canonical é devolvido como recebido, sem resolver URL | `tests/seo.rs::canonical_is_transported_unchanged` |
| `seo.metadata_only` | `SeoData` não emite markup nem header; o adaptador publica | `tests/seo.rs::seo_data_is_metadata_only` |

Canonical da rota, ausência de nonce e “identidade só em documento” são regras do `router-auy` ou
do autor da view, não prováveis neste crate: `SeoData` recebe um `Href` já resolvido e não sabe de
onde ele veio. O teste cobre apenas o transporte fiel desse `Href`.

## 7. Critério de aceitação

Nenhum literal de URL/schema no template; `SeoData` recebe o canonical já resolvido; alternates
ordenados e únicos por idioma; nenhum campo novo sem ADR.
