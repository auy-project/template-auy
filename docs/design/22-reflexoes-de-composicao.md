# 22 — Reflexões de composição: base comum, JavaScript, runtime, dinamismo, conteúdo rico e casos comuns

> **Status:** reflexão registrada em 2026-12-15. **Não é contrato:** os nomes propostos viram
> contrato apenas com ADR ligada ao diff, testes e atualização de
> [`../../MODULE.md`](../../MODULE.md). Os planos [`../implementation/04`](../implementation/04-composicao-ssr.md)
> e [`../implementation/06`](../implementation/06-assets-e-terceiros.md) apontam para esta reflexão.
> `21-panorama-final.md` continua sendo resumo executivo; `20` é consolidação histórica.

## 1. Base comum, como Blade — sem `extends`

A empresa quer que todas as páginas partam de um template-base normalizado, com metadados
configuráveis por página e fallback ditado pelo sistema. O sistema consegue representar isso, mas
não com herança de arquivo, `@yield` ou flags soltas.

A forma equivalente é:

```text
SeoDefaults / SitePolicy (composition root)
        +
SeoInput / PageMeta por página (Option + enums)
        ↓ resolve
ResolvedMeta → Shell/BaseLayout + slots → html_auy::Markup + CachePlan
```

- `Page` de `html-auy` continua dono de `<html>`, `<head>`, `<body>`, skip link, região viva e
  `<main>`; `<html>` escrito na view falha `composition.shell_only`.
- Portanto, "todas as páginas partem da base" é uma propriedade estrutural: o único caminho para o
  documento é o shell. Não depende de convenção de time.
- `SeoInput` usa `Option`/enums: `None` → `SeoDefaults`, `Some` → override tipado. `Robots::NoIndex`
  exige motivo; `canonical` vem de `Path` registrado; override vazio não emite tag vazia.
- O shell é componente Rust nomeado (`PortalShell`, `CmsShell`) ou fornecido em `prelude`; nunca é
  arquivo descoberto por string.

| Blade | `template-auy` |
|---|---|
| `@extends('layouts.base')` | composição explícita via `PortalShell(meta, assets)` |
| `@yield('head')` / `@section` | `slot(head)` / `slot(main)` tipados |
| `$title ?? config('site.title')` | `Option<Text>` resolvido contra `SeoDefaults` |
| `$noindex` | `Robots::NoIndex { reason }` |
| `@include('partial')` | chamada/componente Rust |

**Risco nominal:** o contrato já cobre shell/slots/config-por-valores, mas ainda não nomeia
`PageMeta`, `SeoInput` e `SeoDefaults`. Registrar esses nomes é ação de F3, não mudança de runtime.

## 2. JavaScript: asset tipado, não código na view

JavaScript é representado por chave lógica e política de carregamento, nunca por `<script>` escrito
na view:

```text
ScriptRef(AssetKey, Load, Position)
        ↓ composition root + manifesto fechado
`AssetPlan::strict()` / `resolve()` → `html_auy::Assets` → `<link>`/`<script>` tipados com URL versionada, SRI e crossorigin
```

- `Load` é fechado: `Module`/`Defer`; sem `async` livre, porque ordem afeta bytes canônicos.
- `Position` é `head` ou `body_end`; fragmento/partial não emite script de documento.
- CSP é estática: allowlist/hash de asset externo, sem `unsafe-inline`, `unsafe-eval` e sem nonce em
  HTML cacheável.
- Chave desconhecida falha `asset.missing`; URL fora do manifesto falha `asset.live`.
- O hash do `AssetPlan` participa do contexto canônico: trocar bundle troca ETag; nonce, mtime e
  caminho absoluto não entram.

### Página solta

Uma página isolada declara `AssetKey`, resolvedor resolve no root e `Page` emite a tag. Se for só
fragmento, não há tag de script: asset pertence ao documento.

### Várias ou todas as páginas

`SiteAssets::page(extra)` faz união determinística de globais + chaves da página, deduplicada por
`AssetKey` e ordenada pelo manifesto. A página não remove asset comum sem política nomeada e ADR.
`auy-mini.js` é asset comum apenas quando existem partials; ele aplica `Swap`, foco e região viva,
sem `eval`, sem escolha de URL e sem montagem de HTML.

### Dados do servidor para o JS

| Necessidade | Porta correta |
|---|---|
| Configuração pequena | atributos `data-auy-*` tipados |
| Modelo maior | endpoint JSON buscado pelo módulo externo |
| JSON determinístico no documento | `JsonForScript<T>` como dado escapado, não JS executável escrito pelo autor |

**Tensão resolvida:** `JsonForScript<T>` produz dado escapado em `data-auy-*` tipado ou asset
`.json` versionado; nunca `<script>` executável escrito na view. A decisão está em
[`../implementation/10-skills.md`](../implementation/10-skills.md) §2; F5 escolhe a saída padrão com golden.

## 3. Configuração que muda em runtime e blocos pré-moldados

"Mudar em runtime" pode significar coisas diferentes. A separação que preserva o contrato é:

| Horizonte | O que muda | Dono | O que não muda |
|---|---|---|---|
| Compilação | sintaxe, elementos, props, conjuntos fechados | `template-auy` | estrutura compilada |
| Admin/deploy | cor da marca, título da plataforma, defaults de SEO, manifesto | composition root | regra de escape e ordem canônica |
| Request | seleção de valores do snapshot (`locale`, `theme`, `config_version`) | composition root | I/O dentro da view |
| Navegador | toggle de tema já pré-compilado | cliente mínimo | HTML estrutural e CSS arbitrário |

O sistema pode mudar em **runtime do sistema**; o template não interpreta runtime. Um administrador
altera `SiteDefaults`, o root publica um snapshot imutável e versionado, e cada request recebe
valores já resolvidos. A view nunca lê banco, ambiente, relógio ou sessão.

### Cor/tema

- `Theme` é enum fechado; cores vivem em `StyleSheet`/tokens de `css-auy`, não em string de cor.
- Default é resolvido no root e emitido como `AssetKey` de folha versionada.
- Toggle no navegador só alterna entre folhas pré-compiladas ou `data-auy-theme` com CSS já embutido;
  nunca injeta CSS arbitrário nem escreve `<style>`.
- Se o tema for escolhido por request, a dimensão entra no contexto de cache e no `Vary` fechado —
  nunca `Cookie` cru ou PII.

### Título da plataforma e metadados globais

- `SiteDefaults.brand_title`, `canonical_base`, `locale`, `description`, `robots` e `@graph` de
  organização formam o fallback de todas as páginas.
- Cada página fornece `PageMeta`/`SeoInput` com overrides; o restante vem do snapshot.
- `config_version`/hash faz parte da chave de cache: alterar o título da plataforma invalida as
  páginas que herdam o fallback por escopo de módulo, sem `Cache::flush()` global.
- ETag muda quando o snapshot muda — isso é correto e esperado.

### Blocos pré-moldados

Bloco pré-moldado é **componente registrado**, não template em banco:

```rust
enum Block {
    Hero(HeroProps),
    ArticleList(ArticleListProps),
    Form(FormSpec),
    RichText(SemanticNode),
    External(ExternalFrame),
}

// PageSpec: sequência de BlockId + props tipadas, validada no composition root
view! {
    @for block in blocks {
        @match block {
            Block::Hero(p) => Hero { p },
            Block::ArticleList(p) => ArticleList { p },
            Block::Form(p) => Form { p },
            Block::RichText(node) => node,
            Block::External(frame) => frame,
        }
    }
}
```

- Runtime escolhe **quais** blocos registrados aparecem e com quais valores; não escolhe código-fonte.
- `BlockId` desconhecido falha `block.unknown` com `reproduce` e alternativas registradas.
- Texto rico entra como `SemanticNode`/`Msg`/`Text`; HTML arbitrário entra por `ExternalFrame` ou
  renderer registrado, nunca por `From<String>`.
- Um tipo de bloco novo exige deploy + ADR; não é "novo bloco criado no admin" interpretado pela
  macro.

## 4. Templates dinâmicos: onde e se vale a pena

**Definição.** Template dinâmico aqui é texto/estrutura escrito fora do deploy e interpretado ou
compilado em runtime. Não é dinâmico: dado por request, escolha entre blocos registrados, variante
pré-compilada por tenant/flag ou tema resolvido no root. Tudo isso já cabe em F3/F5/F6.

```mermaid
flowchart TD
  A["Muda só valores?"] -->|sim| B["template-auy AOT"]
  A -->|não| C["Estrutura enumerável em BlockId?"]
  C -->|sim| D["BlockSpec validado no root"]
  C -->|não| E["Existe variante pré-compilada registrada?"]
  E -->|sim| F["flag/tenant escolhe variante; ainda AOT"]
  E -->|não| G["Dinâmico real: extensão separada, com ADR"]
```

### Casos que AOT puro não resolve

| Caso real | Por que AOT não resolve | Primeira tentativa | Veredito |
|---|---|---|---|
| Page builder para editores não desenvolvedores | editores criam estrutura nova sem deploy | restringir a blocos registrados | se o vocabulário fechar, `BlockSpec`; se for arbitrário, extensão |
| CMS legado com centenas de templates em banco | não é possível enumerar todos em compilação | migrar rota a rota com `parity.dom` | extensão temporária de migração, nunca motor do núcleo |
| White-label com markup exclusivo por tenant | layout do tenant não cabe no registro comum | conjuntos de blocos por tenant | se virar HTML livre, extensão com política |
| Newsletter/e-mail com tabelas e CSS próprios | emissor e regras de e-mail são diferentes de web | componente tipado | fora de `template-auy`; outro artefato |
| Layout gerado por LLM ou usuário final | estrutura arbitrária e não auditada | `ExternalFrame` | nunca compilar como template; isolar ou rejeitar |
| A/B test, tenant, locale, tema | são valores/variantes, não estrutura nova | `PageMeta` + `AssetPlan` | AOT resolve; não precisa de dinamismo |

### Se existir caso real, qual seria a forma aceitável

Não interpretar texto por request. Preferir **compilação no publish**: o editor grava uma descrição
fechada, o serviço de publicação a valida contra `BlockId`/props e grava um plano versionado. Cada
request seleciona o plano por id/hash; o render continua canônico e o hash entra no ETag.

Condições obrigatórias:

1. vocabulário fechado: sem expressão arbitrária, `include`, `extends`, URL livre, `Raw` ou HTML cru;
2. validação no publish, com envelope `{code, message, reproduce, hint?, retryable?}`;
3. tokens, spans e golden do plano versionado; nenhum parser no hot path;
4. módulo próprio (`template-dynamic-auy`, outro `id`/`token`) ou adaptador do consumidor — nunca
   uma segunda engine dentro de `template-auy`;
5. terceiro/hostil entra por `ExternalFrame` ou renderer registrado com política nomeada;
6. teste de remoção prova que o núcleo AOT continua idêntico sem a extensão.

### Veredito

**Não vale a pena tratar agora dentro de `template-auy`.** Vale como extensão separada, condicionada
a um consumidor real que demonstre estruturas não representáveis por `BlockSpec` e a uma medição de
custo de publicação. O gate `dynamic.template` fica candidato; não entra em `verify --strict` por
preferência arquitetural.

## 5. Rich editor Tiptap: conteúdo rico sem HTML manual

Tiptap/ProseMirror produz uma árvore JSON (`editor.getJSON()`). Isso é uma **AST de conteúdo**, não
um template dinâmico e não HTML. A integração é possível — e é mais barata que suportar templates
dinâmicos — desde que o produto consuma o JSON e nunca `getHTML()`.

```mermaid
flowchart LR
  T["Tiptap getJSON"] --> A["adaptador + schema registry"]
  A --> V["valida e normaliza no publish"]
  V --> C["ContentDoc + sha256"]
  C --> S["view! slot(main) ou Block::RichText"]
  S --> H["html_auy::Markup"]
```

| Tiptap/ProseMirror | Contrato auy | Regra |
|---|---|---|
| `paragraph`, `heading`, `text` | `Msg`/`Text`/`SemanticNode` | sem `String` crua; hierarquia vira semântica |
| `bold`, `italic`, `link` | conjunto fechado de marcas; `Href` | link registrado; nenhum `javascript:` |
| `bulletList`, `orderedList`, `blockquote`, `codeBlock` | elementos tipados de `html-auy` | conteúdo-modelo validado |
| `table`, `tableRow`, `tableCell` | `Table`, `Caption`, `Th` com `scope` | cabeçalho e legenda obrigatórios |
| extensão de colunas | `Columns::Two`/`Columns::Three` fechado | largura não é string CSS livre |
| `image` | `Img(AssetKey, Alt, WidthPx, HeightPx, Loading)` | `alt` obrigatório; sem base64/URL livre |
| nó/extensão desconhecida | erro `rich.unsupported_node` | `reproduce` + nós aceitos |

### O que falta — no consumidor/adaptador, não no núcleo

1. **`ContentDoc` fechado:** AST de conteúdo distinta de `template-ast/1`; a primeira descreve o que
   o editor produziu, a segunda descreve código compilado. Não misturar as duas.
2. **Adaptador fora do núcleo:** `serde_json` e o schema do Tiptap ficam em crate própria
   (`rich-auy` ou adaptador do consumidor), não em `template-auy` (`no_std + alloc`).
3. **Schema registry versionado:** quais extensões Tiptap são aceitas, com dono e allowlist. Nova
   extensão entra com ADR, não por ativar plugin no editor.
4. **Validação no publish:** converter JSON → `ContentDoc`, normalizar ordem/whitespace/atributos,
   gravar AST + hash. Request seleciona o plano por id/hash; nenhum parser no hot path.
5. **Política de mídia:** upload gera `AssetKey` no manifesto; `alt`, dimensões e `Loading` tipados;
   LCP não recebe lazy loading; imagem externa segue `ExternalFrame` ou renderer registrado.
6. **Semântica de tabela/colunas:** legenda, `scope`, foco e região viva derivados do contrato;
   colunas são tokens fechados, nunca `style=` arbitrário.
7. **Cache:** hash do `ContentDoc` participa do ETag; alterar o artigo invalida por versão do
   conteúdo, sem `Cache::flush()` global.
8. **Provas:** golden Tiptap JSON → `ContentDoc` → bytes; casos negativos para nó desconhecido,
   `alt` ausente, URL livre, `<script>`/HTML cru e atributo de estilo arbitrário.

O produto usa `Block::RichText(ContentDoc)` ou `slot(main)` — o mesmo caminho dos blocos
pré-moldados de §3. Nada disso exige `TrustedMarkup`, porque não há HTML escrito pelo usuário. Se o
editor passar a devolver `getHTML()` como string, essa saída volta a ser dado hostil: iframe estrito
ou renderer registrado com política de ameaça, nunca `From<String>`.

**Veredito:** integrável. O que hoje falta não é um motor dinâmico, mas um **adaptador de conteúdo
rico com schema fechado, validação no publish e política de mídia**. Isso é mais simples e mais
seguro que suportar template dinâmico.

## 6. Fronteira de responsabilidade: o que entra no `template-auy`

A observação do consumidor está correta: o adaptador Tiptap pertence à implementação final, não ao
núcleo. O `template-auy` não deve conhecer ProseMirror, `serde_json`, extensões do editor nem o
pipeline de publicação. Ele só precisa manter a porta pela qual o conteúdo já normalizado entra.

| Responsabilidade | Dono | Por quê |
|---|---|---|
| `editor.getJSON()`, schema das extensões, conversão nó/marca | consumidor / `rich-auy` | domínio do editor; muda com o produto |
| Validar e normalizar no publish; gravar AST de conteúdo + versão | consumidor / `rich-auy` | publicação é política de negócio |
| Converter nós em `SemanticNode`, `Msg`, `Text`, `Href`, `Field`, `Table`, `Img` | adaptador, tipos de `html-auy` | vocabulário e escape já têm dono |
| Emitir componente `RichText { doc }` com `html!` | adaptador | é componente Rust tipado, não template source |
| Aceitar `slot(main)` / `Block::RichText` sem `String` e sem markup cru | `template-auy` | já é porta do contrato em `MODULE.md` |
| ETag dos bytes finais | `template-auy` + adaptador | hash do resultado, não do JSON do editor |
| Códigos `rich.*` e gates do editor | adaptador | não inflam o `verify` do núcleo sem ADR própria |

Portanto, **quase nada novo entra no núcleo**. O que vale registrar como contrato é a porta, não o
adaptador:

1. conteúdo rico entra como componente tipado/`SemanticNode`, nunca `String`, `Raw` ou `Markup` cru;
2. `Img`, `Table`, `Caption`, `Field` e `Alt` continuam pertencendo a `html-auy`;
3. o envelope `{code, message, reproduce, hint?, retryable?}` é reutilizado em forma, sem importar
   códigos específicos do Tiptap para o núcleo;
4. nenhum `serde_json`, parser de editor, schema registry ou pipeline de publish entra em
   `template-auy`;
5. se o reuso entre consumidores virar real, cria-se módulo separado com `id`/`token` próprios — não
   uma segunda engine dentro do núcleo.

**Veredito revisado:** a contribuição do `template-auy` é estrutural e negativa — garantir que o
adaptador do consumidor tenha uma porta segura e não precise de escape hatch. O adaptador em si é
implementação final, fora do crate.

## 7. Casos comuns ainda não abordados explicitamente

Sim. A arquitetura já cobre a maior parte deles, mas vários só estão implícitos em
`html-auy`/adaptador. Falta **documentar a projeção e a fronteira**, não criar novo motor. Quando a
tabela disser “F3 + `html-auy`”, o tipo novo entra primeiro em `html-auy`; a template só o projeta.

| Caso | Já coberto por | Lacuna a registrar | Dono |
|---|---|---|---|
| Links internos/externos | `Href`, `LUrl`, `Path` registrado, R2/R7 | política fechada de `rel`, `target`, `download`, `mailto`/`tel` e fragmento de âncora | F3 + `html-auy` |
| Tags/elementos | spec de `html-auy`, `element.known` | distinguir tag HTML de taxonomia de conteúdo; taxa é dado, não elemento | F3 |
| Personalização avançada de elemento | `CssIdent`, `TwClass`, `AttrVal`, escada `strict → policy → dynamic` | `AttributeSet` fechado, `DataAttr` tipado, ARIA derivado e proibição explícita de `style=` | F3 + `html-auy` |
| Vídeo e áudio | `Mime`, `Controls`, `Transcript`, `Track` com `Lang` em `html-auy` | tabela de projeção `view! → html!` e política de autoplay/muted/poster | F3 |
| Imagem | `Src`, `Alt`, `SrcSet` ordenado | `alt` obrigatório, dimensões tipadas, `Loading`/`FetchPriority`, regra de LCP sem lazy | F3 + F5 |
| `<picture>` com múltiplos src | `Picture`/`Source`/`SrcSet` em `html-auy` | hierarquia fechada com `Media`/`Mime` resolvidos pelo manifesto, sem URL livre | F3 |
| Legendas | `Track::subtitles` exige `Lang`; `Caption` para tabela | separar legenda de faixa de mídia de legenda de imagem/tabela | F3 + `html-auy` |
| Cálculo no template | `effect.absent`, `arithmetic_side_effects = deny` | cálculo puro e total permitido; formatação de moeda/data fica no root | F3 |
| Conversão de dados | `Msg`/`Text`/`SemanticNode` | proibir `Display`/`ToString`/`format!` de HTML na view; conversores tipados no root | F3 |
| Servir HTML, não JSON | `Rendered` + adaptador em F6 | `Rendered::{Document, Fragment, Asset}` e `Content-Type` derivado; JSON API é outra `Operation` | F6 |
| Receber JSON e transformar em HTML | §5 (`ContentDoc` do Tiptap) | regra genérica: JSON externo é hostil, exige schema, allowlist, números/datas tipados e sem chaves HTML | consumidor |
| Âncoras e `id` | `Id` auditável e skip link de `Page` | `AnchorId` derivado de `SemanticNode`/título, nunca escrito à mão | F3 + `html-auy` |

### Decisões recomendadas

1. **Mídia:** a engine não cria tipos novos de vídeo/áudio/imagem; ela só projeta os tipos de
   `html-auy` na AST. `AssetKey` escolhe o arquivo, `Alt`/`Lang`/`Mime` escolhem o significado.
2. **Atributos:** personalização avançada vale por conjuntos fechados. `data-*` vira `DataAttr`
   tipado, ARIA deriva de `SemanticNode`, e `style=` continua proibido.
3. **Cálculo:** preferir calcular no composition root. Cálculo puro dentro da view só se for total,
   determinístico e com aritmética verificada; locale, fuso, moeda e arredondamento são valores
   resolvidos antes da view.
4. **Saída:** HTML é o produto padrão. O adaptador publica `text/html` para `Document`, fragmento
   para `Fragment` e asset para `Asset`. Uma resposta JSON é uma `Operation` separada, não modalidade
   do template.
5. **JSON externo:** o núcleo não parseia JSON de negócio. Adaptador valida contra schema fechado,
   converte para tipos de `html-auy` e entrega por componente tipado; chaves chamadas `html`/`raw`
   são rejeitadas.

Gates candidatos, nenhum ativo: `link.closed`, `attr.allowlisted`, `media.typed`,
`calc.pure`, `format.resolved`, `output.mode`, `json.schema_valid`.

## 8. Ações pendentes desta reflexão


| Ação | Documento de origem | Status | Por quê |
|---|---|---|---|
| Nomear `PageMeta`, `SeoInput`, `SeoDefaults` | F3 | adiado | Sem segunda página real que compartilhe defaults; não criar mecanismo antes da população |
| Nomear `ScriptRef`, `Load`, `SiteAssets::page(...)` | F5 | removido | `AssetPlan`/`AssetPolicy` e `SiteAssets` já cobrem script, prioridade e herança |
| Decidir saída padrão de `JsonForScript<T>` | F5 | resolvido: dado tipado ou asset versionado | fechar a tensão antiga sem script executável na view |
| Nomear `SiteDefaults` versionado e `config_version` em cache | F3/F6 | adiado | Só com medição de invalidação; hoje seria configuração sem consumidor |
| Registrar `BlockId`/`BlockSpec` e gate `block.unknown` | F3 | removido | Componente Rust + enum do consumidor bastam; reabrir só com editor não desenvolvedor |
| Definir `ContentDoc` + adaptador Tiptap via `getJSON()` | consumidor / `rich-auy` | fora do núcleo | integrar rich editor sem HTML cru nem parser em runtime |
| Manter a porta de conteúdo rico no núcleo (`SemanticNode`/slot/componente tipado) | `template-auy` | decidido: já coberta por F3 | não transformar Tiptap em dependência do core |
| Registrar ADR de fronteira para templates dinâmicos | `template-auy` | decidido: fora do núcleo; extensão condicionada | evitar segunda engine, parser em runtime e emissor duplicado |
| Documentar projeção de links, mídia, atributos, cálculo e modos de saída | F3/F6 | proposto, não implementado | fechar casos comuns sem criar novos tipos no core |
| Registrar gates candidatos `link.closed`, `attr.allowlisted`, `media.typed`, `calc.pure`, `format.resolved`, `output.mode`, `json.schema_valid` | F3/F6 | candidato | Permanecem candidatos; nenhum entra em `verify` sem medição e teste de remoção |

## Limites

- Os itens marcados removidos ou adiados não geram código; os demais seguem como decisões de desenho pendentes.
- Configuração por request com sessão/PII não vira HTML público sem ADR e dimensão de cache fechada.
- Capacidade de trocar tema/cor por usuário final depende de folhas pré-compiladas e evidência de
  navegador; o crate não promete contraste nem acessibilidade por essa mudança.
