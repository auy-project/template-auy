# 06 — Entrega otimizada: build, minificação e cache

> Design de release. A macro `view!` produz HTML canônico e determinístico; compressão e
> minificação estável, quando houver ganho medido, acontecem no build. Nada aqui autoriza
> mudança de bytes por request.
>
> **Ofuscação foi removida do escopo:** é engenharia desnecessária para o estado atual da
> arquitetura. Renomear HTML quebraria contrato semântico e de cache sem prometer sigilo real.

## 1. Três camadas que não se confundem

| Camada | O que otimiza | Dono | Proibido |
|---|---|---|---|
| Macro/código gerado | alocações, escape, constant folding de literais | `template-auy-macros-core` | minificar documento inteiro, decidir URL, ler manifesto |
| Release/build | bytes de transporte, compressão, manifesto, SRI | ferramenta `template-auy-release` | depender de `proc_macro`, decidir cache HTTP |
| Runtime do consumidor | escolha de asset por contexto, headers, SW | composition root do consumidor | gerar HTML novo, minificar, aceitar caminho livre |

```mermaid
flowchart LR
  A[view!/AST] --> B[código Rust canônico]
  B --> C[HTML canônico + sha256]
  C --> D[release: minificação estável + compressão + grafo de assets]
  D --> E[manifest imutável: hashes, SRI, ordem]
  E --> F[runtime: AssetResolver + headers + service worker]
```

## 2. HTML canônico é a verdade

- `view!` emite a mesma sequência de bytes para a mesma entrada; ordem de atributos, classes e
  assets é canônica (herdado de `html-auy`).
- O `ETag` canônico é `sha256` dos bytes canônicos. Nenhum id de build, nonce, timestamp ou
  caminho absoluto entra no HTML.
- Knobs que mudam byte (`trim`, `rmWhitespace`, autoescape, delimitador, resolução de caminho)
  não existem. Perfil de release é escolha de build, não opção de request.
- Minificação em runtime é proibida: muda `ETag`, impede golden estável e esconde defeito de
  acessibilidade atrás de transformação tardia.

## 3. Pipeline de release

**Minificação é opcional e medida.** O default é HTML canônico com `.br`/`.gz` no build,
como no ADR-022 do Maxima. Um perfil `minified` só entra em produção quando a diferença de
bytes for mensurada e a equivalência semântica provada; minificar por request continua proibido.

1. **Render canônico**: produto da macro + dados; salvo como golden de entrada.
2. **Minificador determinístico**: remove comentários não normativos e whitespace redundante,
   normaliza literais já escapados e preserva DOM, ARIA, `SemanticNode`, `alt`, `label`,
   `srcset`/`sizes`, ordem de foco e conteúdo de `<pre>`/`<textarea>`.
3. **Checagem de equivalência** (somente no perfil `minified`): parsear canônico e minificado
   com `html5ever` na ferramenta de release (nunca no crate público), comparar árvore,
   atributos semânticos, nomes acessíveis, operações (`SemanticNode`) e lista de assets.
   Divergência falha o release.
4. **Compressão no build**: gerar `.br` e `.gz` determinísticos; servir `.br` com
   `Content-Encoding: br` e `Vary: Accept-Encoding`; `.gz` é fallback.
5. **Manifesto**: registrar `canonical_sha256`, `minified_sha256`, hashes dos assets, SRI,
   ordem de assets e perfil. Sem timestamp, sem caminho absoluto, sem id aleatório.
6. **Publicação**: efeito consequente exige `dry-run` com diff e confirmação; publicar troca
   o manifesto de forma atômica. Não há purge manual: conteúdo novo tem hash novo.

O minificador é puro e testável; sua saída é golden. Nenhuma decisão de whitespace da macro
depende do minificador: a AST já resolve whitespace antes do codegen.

## 4. Ofuscação — removida do escopo

Não há perfil `obfuscated`. HTML é contrato lido por navegador, tecnologia assistiva, CSS e
auditoria; renomear tag, atributo, classe, id, `data-*` ou ARIA degrada acessibilidade e
fragmenta cache sem entregar sigilo de código entregue ao cliente. JS é minificado/mangado
pelo pipeline normal do consumidor; hash no nome de asset é versionamento, não segurança.

| Alvo | Política |
|---|---|
| HTML | canônico por padrão; minificação estável opcional no build, com equivalência provada |
| JS | minificado e mangado no build; ESM externo, sem inline e sem `eval` |
| CSS | minificado com ordem canônica; sem hash-scoping de classes em v1 |
| Nome de asset | hash de conteúdo para cache imutável |

## 5. Cache HTTP e service worker

| Recurso | Política | Origem da regra |
|---|---|---|
| asset com hash no nome | `public, max-age=31536000, immutable` | o nome muda com o conteúdo; `html-auy` 09 §2.1 |
| HTML público | `public, no-cache` + `ETag sha256` | revalida barato; `304` estável |
| HTML autenticado/formulário | `private, no-cache` + `ETag` | revalidação privada; `no-store` proibido em página navegável porque mata `bfcache`; resposta de upload/segredo efêmero usa `CacheClass::NoStore` (sem `304`) |
| `/sw.js`, `/manifest.webmanifest` | URL fixa, `no-cache` + `ETag` | protocolo exige URL estável |
| fragmento de swap | herda política da página de origem | não inventa regime novo |

Service worker do consumidor: `NetworkFirst` para navegação, `CacheFirst` para assets
versionados, `StaleWhileRevalidate` só para recurso não crítico, expiração e limite de quota.
Não cachear resposta opaca nem POST. O worker não é dono da verdade de render: ele serve bytes
já publicados.

## 6. Orçamento e medição

- Golden: bytes canônicos, bytes minificados quando o perfil existir, e manifesto; hashes conferidos por `repo gen --check`.
- Gate de orçamento: crescimento de HTML minificado acima do limite da fixture falha o release.
- Medição real no consumidor: LCP, CLS, INP, `cache hit ratio`, taxa de `304`, falhas de
  asset/SRI e tamanho do worker. Nenhum número é publicado sem execução e commit.
- `audit` de `html-auy` roda sobre canônico e, quando houver perfil `minified`, também sobre minificado; equivalência semântica é gate.

## 7. Comandos planejados (crate ainda não existe)

```bash
cargo test --manifest-path tools/template-auy-release/Cargo.toml
python3 tools/check_release.py --check
python3 tools/check_assets.py --manifest dist/release.manifest.json
./repo gen --check
./repo verify module=template-auy --strict
```

Estes comandos são contrato de verificação futuro, não execução realizada neste planejamento.

## Limites

- Otimizações de macro, compressão e ofuscação ainda não foram medidas; não há binário nem
  benchmark neste repositório.
- Equivalência DOM/MAIA entre canônico e minificado é requisito de gate, não prova de uso real
  por leitores de tela.
- Estratégia de CDN/edge é do consumidor; esta engine entrega manifesto e contrato de assets,
  não configuração de infraestrutura.
