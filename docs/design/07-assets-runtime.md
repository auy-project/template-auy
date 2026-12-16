# 07 — Assets: evocação no servidor sem runtime de template

> Contrato de assets para `template-auy`. O composition root do servidor escolhe **qual**
> asset versionado entra, antes do HTML final; o navegador nunca escolhe markup, URL arbitrária
> ou código inline.

## 1. Separação entre chave lógica e URL física

A "evocação" de assets acontece no servidor/edge, não no cliente. Isto é o que permite ao
Maxima manter `Vary: Accept-Encoding` e um corpo determinístico por request.

A AST pode declarar uma chave lógica de asset, mas não pode conter caminho, URL, hash ou
integridade. O composition root resolve a chave contra um manifesto fechado antes de renderizar
a página.

```text
AST/componente  →  AssetKey (enum fechado do consumidor)
                →  AssetResolver (composition root)
                →  ResolvedAsset { url versionada, tipo, ordem, SRI, prioridade }
                →  Page/Shell de html-auy
```

`AssetKey` é definido pelo consumidor; nenhuma `String` chega a `view!`. Chave desconhecida é
erro de compilação quando detectável na AST; chave sem entrada no manifesto é erro de request
com `code: asset.missing`, nunca 404 silencioso.

## 2. Contrato mínimo

```rust
// Em html-auy (P1a): AssetKey, AssetPlan, ResolvedAsset e ResolvedAssets.
// A template só declara a porta; nenhum tipo paralelo de resolução.
use html_auy::asset_plan::{AssetKey, AssetPlan};

pub trait AssetResolver {
    fn resolve(&self, key: AssetKey, ctx: &AssetContext) -> Result<AssetPlan, TemplateDiag>;
}
```

`AssetContext` contém dimensões fechadas e não sensíveis: `locale`, `theme`, `profile`,
`cohort`, `preset`, `tenant`, `features`, `bucket`, `config_version`. Nunca contém sessão, e-mail,
id aleatório ou relógio. A costura de resolver é a terceira costura permitida pela tese: dono,
gatilho observado e ADR ligada ao diff. Falha devolve `asset.missing` com `reproduce`, `hint` e
chaves válidas; nenhum `Option` silencioso.

## 3. Dimensões de contexto e cache

- Preferências (idioma, tema, movimento, contraste, escala) são resolvidas antes da primeira
  pintura e entram na chave de cache como valores enumerados.
- Cache por contexto fechado, não por sessão: `key = hash(canonical_html | asset_plan | config_version)` com ordem estável.
  Duas sessões com o mesmo contexto compartilham a mesma resposta.
- Nenhum segredo, PII ou nonce entra na chave; HTML com nonce não é cacheável. Plano
`policy`/`dynamic` é aceito apenas quando `resolve()` o reduz a estrito antes da emissão;
`strict()` existe somente no plano estrito. Ver
[`11-preparacao-sibling-crates.md`](11-preparacao-sibling-crates.md).
- Perfil `canonical|minified` é escolha de build, não de request; não fragmenta cache por usuário.

## 4. Evocação no navegador

| Necessidade | Mecanismo | Regra |
|---|---|---|
| CSS crítico | `<link>` na ordem declarada; critical CSS só se medido | sem `@import` em cadeia |
| JS | `type="module"`/`defer`, arquivo externo com hash | sem inline, sem `on*`, sem `eval` |
| Fonte | `preload` com `as="font" type="font/woff2" crossorigin` | `crossorigin` junto, senão baixa duas vezes |
| Imagem LCP | `<img>` no HTML com `width`/`height`, `srcset`+`sizes`, `fetchpriority="high"` | no máximo 1–2 prioridades altas; nunca `loading="lazy"` na LCP |
| Imagem fora da dobra | `loading="lazy"` com dimensões | não combinar com `fetchpriority="low"` |
| Próxima navegação | `prefetch` para assets previstos | não confundir com `preload` da viewport |
| Import tardio | `import()` de mapa fechado de módulos | nenhuma URL derivada de dado do usuário |

Regra curta: **preconnect para domínios, preload para a viewport, prefetch para o futuro**.
`fetchpriority` é progressive enhancement; ausência do atributo cai para heurística do navegador.

## 5. Integridade e terceiros

- SRI `sha384` é calculado por `auy gen` no build/release a partir de bytes locais conhecidos,
  publicado no manifesto de release e entregue ao root como `Integrity` + `CrossOrigin`; nunca é
  buscado no navegador nem escrito na folha.
- Em recurso cross-origin, `integrity`, `crossorigin` e `referrerpolicy` viajam juntos; sem
  CORS legível o navegador não consegue verificar hash.
- URLs de terceiros são versionadas/immutáveis; `latest` é proibido. Preferir self-host para
  manter CSP `script-src 'self'`, cache e SRI sob controle.
- Manifest assinado ou com hash de conteúdo prova freshness; não prova integridade adversária
  sem chave e verificador explícitos.

## 6. Falhas e prova

Toda falha de chave, URL, ordem ou SRI é detectável antes de publicar o HTML. Nenhuma
falha de asset vira JavaScript de cliente nem fallback silencioso.

| Falha | Comportamento |
|---|---|
| chave ausente no manifesto | `asset.missing` com `reproduce`, `hint` e chaves válidas |
| URL fora do manifesto | erro de compilação/request; nenhum fallback para URL livre |
| ordem duplicada ou instável | falha de gate; asset list é ordenada e deduplicada |
| SRI divergente | navegador bloqueia; release falha no teste de hash |
| asset novo sem registro | teste de assets do consumidor falha |

Comandos planejados:

```bash
python3 tools/check_assets.py --manifest dist/release.manifest.json
cargo test -p template-auy --test asset_plan_trybuild
./repo verify module=template-auy --strict
```

## Limites

- O resolver ainda não existe; contratos acima são direção de decisão, não API implementada.
- Efeito de prioridade em LCP/INP depende de medição do navegador; nada aqui é dado medido.
- PWA, service worker e headers são responsabilidade do consumidor; `template-auy` fornece
  apenas uma lista ordenada de assets e o manifesto verificável.
