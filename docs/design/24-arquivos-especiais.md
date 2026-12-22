# Arquivos especiais: referência tipada no documento

> Estado: **documentado, não implementado como extensão**. Este documento fixa o que cabe ao
> `template-auy` na história de `robots.txt`, `sitemap.xml`, `/.well-known/`, `llms.txt` e afins.
> O contrato normativo continua em [`../../MODULE.md`](../../MODULE.md); nada aqui vira campo novo
> sem ADR, golden e invariante no mesmo diff.

## 1. Fronteira

O template não cria, não serve e não decide caminho especial. Ele compõe o documento e entrega
metadados determinísticos ao adaptador. A divisão completa:

| Pergunta | Dono |
|---|---|
| Qual é o path canônico, o `Content-Type` e o cache? | `router-auy` |
| Quem gera os bytes de `sitemap.xml`, `llms.txt`, `mcp.json`? | CLI `auy` (root) |
| Quem declara `security.txt`, `ads.txt`, `carbon.txt`? | app consumidor |
| Quem emite `<link>` e `<meta>` no `<head>`? | `html-auy` (`Page`/`ShellData`) |
| Quem resolve o valor tipado e monta `Rendered`? | `template-auy` |

O documento irmão no router é
[`router-auy/docs/design/09-arquivos-especiais.md`](https://github.com/auy-project/router-auy/blob/main/docs/design/09-arquivos-especiais.md).

## 2. O que já existe hoje

Não é preciso inventar contrato para a maior parte disso:

- `html-auy::Page`/`ShellData` (`crates/html-auy/src/shell.rs`) já emite, com tipos:
  `<meta name="robots">` (`Robots`), `<link rel="canonical">` (`ExternalUrl`),
  `<link rel="manifest">` (`LUrl`), `<link rel="icon">` (`LUrl`), `<link rel="search">`
  (`SearchLink`), alternates de idioma e os dois `<meta name="theme-color">` do `Pwa`.
- `html-auy::Pwa` fornece cores e `PwaIcon` validados para o manifesto; o manifesto, os ícones e o
  service worker são artefatos do consumidor. `ServiceWorker::PATH` é fixo em `/sw.js`.
- `template-auy::SeoData` (`crates/template-auy/src/rendered.rs`) carrega `canonical: Option<Href>`,
  `alternates: Vec<AlternateLink>` ordenados por idioma e `graph_version`. É metadado para o
  adaptador, não markup.
- `template-auy::Rendered` empacota markup + `CachePlan` + `AssetPlan<StrictPlan>` + `SeoData`.
  O adaptador publica; o template não escreve header.

Consequência: o template **não** precisa de um tipo novo para `robots.txt` ou `sitemap.xml`. Ele
precisa de uma regra: nenhum path especial aparece como literal na AST ou no código gerado.

## 3. Regras

1. **Valor tipado, nunca string de path.** `"/llms.txt"` não existe em template, view ou exemplo.
   O caminho chega como tipo do router pelo root (`router_auy::SpecialPath` →
   `html_auy::LUrl`/`Href`, a mesma ponte de [`01-root-auy`](https://github.com/auy-project/router-auy/blob/main/docs/integration/01-root-auy.md)).
2. **Documento completo, não fragmento.** Referências de `<head>` só existem em `Page`; um partial
   nunca carrega `link`/`meta` de identidade do site.
3. **Canonical vem da rota, não do request.** `Request`, `Host` e `Session` não entram na view
   (`template.operations.metadata_only`); o canonical é derivado do `RouteSpec`.
4. **Determinismo.** Ordem fixa, sem `HashMap`; mesma entrada, mesmos bytes
   (`template.canonical_bytes`). `SeoData` já ordena alternates.
5. **Sem canal paralelo para IA.** Nada de texto escondido, `<meta name="keywords">` para LLM ou
   atributo inventado. O que existe para agente é operação do router, não markup especial.

## 4. Cada arquivo no documento

| Arquivo | Referência no HTML | Valor | Quem serve |
|---|---|---|---|
| `robots.txt` | nenhuma; o `<meta name="robots">` é política por página | `Robots` do `html-auy` | router |
| `sitemap.xml` | nenhuma (não há `rel` padronizado) | gerado do `RouteRegistry` | router |
| `security.txt`, `ads.txt`, `humans.txt`, `carbon.txt`, `tdmrep.json` | nenhuma | app | router |
| `ai.txt`, `brand.txt` | nenhuma | app | router |
| `llms.txt`, `llms-full.txt` | nenhuma hoje; adotar `rel` exige ADR | CLI `auy` | router |
| `agents.json`, `mcp.json` | nenhuma; o descritor é a própria URL | descritor gerado pela CLI `auy` | router |
| `manifest.webmanifest` | `<link rel="manifest">` já existe | `LUrl` no `ShellData` | router |
| `favicon` | `<link rel="icon">` via `ShellData::icon` | `LUrl` | router |
| ícones PWA | vão no manifesto, não em `<link>` | `PwaIcon` | router |
| `opensearch.xml` | `<link rel="search">` via `SearchLink` | `LUrl` + `Text` | router |

Não há lacuna restante no template: `manifest`, `icon` e `search` são `<link>` do `html-auy`;
ícones PWA vão no manifesto por desenho. O template só projeta o tipo existente.

## 5. Onde uma mudança entraria

- **`html-auy`**: novo valor de `rel` (alternate de IA, por exemplo), novo tipo de valor ou
  novo campo do `ShellData`. Regra de `MODULE.md`: elemento/atributo muda na spec; tipo pedido pelo
  template entra aqui.
- **`template-auy`**: só se um campo determinístico novo for necessário em `SeoData`. Hoje não é:
  canonical, hreflang e versão de grafo já cobrem o que o adaptador publica. Campo novo exige ADR,
  golden e invariante.
- **`router-auy`**: path, registro, `Content-Type`, cache e serving. É lá que a população cresce.

## 6. Não fazer

- Não criar `SpecialPath` local, enum paralelo ou constante com `"/.well-known/..."`.
- Não gerar `sitemap.xml` ou `llms.txt` dentro do template: o template não escreve arquivo.
- Não emitir `<link>` de arquivo especial em partial.
- Não derivar canonical de `Host` ou de header do request.
- Não adicionar markup "para IA" que não tenha semântica equivalente para humano.
- Não prometer que crawler respeita `llms.txt`: é declaração de intenção.

## 7. Critério de aceitação

Nenhum literal de path especial nos crates do template; referências de `<head>` só em documento
completo; `manifest` como `LUrl` tipado; canonical da rota; `SeoData` inalterado sem ADR; e todo
arquivo servido pelo registro do `router-auy`.
