# 20 — Consolidação histórica de requisitos

> Consolida os documentos 00–19, inclui a demanda observada no r-frotas e resolve contradições
> antigas de escopo. **Não é mais a fonte normativa:** [`../../MODULE.md`](../../MODULE.md) prevalece
> em divergência, e [`../implementation/README.md`](../implementation/README.md) é a ordem
> executável. Este arquivo é referência de rastreabilidade.

## 1. Declaração de escopo

`template-auy` é uma **camada de renderização SSR compilada**. Recebe dados tipados já resolvidos e produz HTML canônico, fragmentos e metadados determinísticos para o adaptador HTTP do consumidor.

A engine **não** é framework HTTP, roteador, middleware, sanitizador de HTML hostil, interpreter de template, VDOM ou gerador de sites. Autenticação, autorização, CSRF, sessão, request/response, headers finais e roteamento ficam no consumidor. A engine apenas expõe contratos e metadados que tornam essas camadas mais simples e menos propensas a erro.

Fronteira normativa:

```text
middleware/roteador decide → view!/AST renderiza → adaptador publica
```

Requisito de frente: atingir ou superar, em um projeto Rust novo, os contratos observáveis já provados no Maxima v7 (SSR, FPC, `ETag`, SEO, a11y, assets versionados), sem substituir o public-v7 agora.

## 2. Família de crates

| Crate | Papel | Restrição |
|---|---|---|
| `template-auy-macros-core` | parser, AST selada, validadores, codegen | sem `proc_macro`; testável isoladamente; zero I/O |
| `template-auy-macros` | ponte `proc_macro` ↔ AST | sem regra de linguagem; converte span |
| `template-auy` | contrato público, valores tipados | `no_std + alloc`; dependências normais mínimas |

`template-auy-release` é ferramenta de build fora do workspace: minificação medida, compressão e
manifesto nunca entram no caminho de request nem ganham `token` de crate publicado.

Dependências: `template-auy → html-auy` (normal). `css-auy` não é dependência da template; classes
usam `html_auy::Class` e artefatos CSS ficam no root (ADR 0002). Nunca a inversa. Nenhuma crate
pública carrega `html5ever`, sanitizador ou segundo emissor.

## 3. Requisitos funcionais

### R1 — Pipeline compilado

1. A macro `view!` converte tokens em AST `template-ast/1`.
2. Validadores puros rodam em ordem fixa: `schema.valid`, `element.known`, `attribute.known`, `context.escape`, `effect.absent`, `children.valid`, `determinism.injected`.
3. O gerador emite expressões Rust para `html-auy`; `rustc` faz a checagem final de tipos.
4. A AST é imutável depois do parse; nó novo exige projetor em todos os consumidores (`ast.exhaustive`).
5. Nenhum `render(template, context)` em runtime; template é código-fonte compilado no binário.

### R2 — Escape por tipo e fronteira de autoridade

1. Texto aceita `Msg`, `Text` e `SemanticNode`; `String`/`&str` crus falham.
2. Atributo usa `Alt`, `AttrVal`, `Href`, `LUrl`; URL arbitrária falha.
3. Classe usa `html_auy::Class`/`ClassList` validado; lista livre falha. Artefatos CSS ficam em `css-auy`/root.
4. `Raw`, `|safe`, `raw!`, `From<String>` para markup não existem na API.
5. Nenhuma diretiva `include`, `extends` ou `import` por string; composição é chamada Rust.
6. Nenhum nome de elemento ou atributo interpolado.
7. HTML de terceiros entra por `ExternalFrame` (padrão) ou `TrustedMarkup` de renderer registrado; nunca por confiança de origem.

### R3 — Saída canônica

1. Mesma entrada produz mesmos bytes: ordem de atributos, classes, assets e slots é determinística.
2. Nenhuma ordenação depende de `HashMap`, locale implícito, `mtime`, relógio, nonce, id aleatório ou caminho absoluto.
3. `ETag` é `sha256` dos bytes canônicos.
4. Golden congela AST, código gerado normalizado e bytes; duas execuções do gerador são idênticas.
5. `no_std + alloc`, sem `unsafe`, `unwrap`, `expect`, `panic`, indexação ou aritmética não verificada no caminho da biblioteca.

### R4 — Diagnóstico

1. Erro estruturado: `code`, `message`, `span?`, `reproduce`, `hint?`, `retryable?`.
2. Códigos fechados: `template.parse`, `element.unknown`, `attribute.unknown`, `children.invalid`, `escape.text.invalid`, `escape.url.invalid`, `escape.class.invalid`, `effect.present`, `ast.version`, `ast.exhaustive`, `api.removed`, `asset.missing`, `partial.unregistered`, `operation.unknown`, `swap.invalid`, `permission.undeclared`, `client.eval`, `focus.missing`, `prop.duplicate`, `prop.order`, `enum.literal.invalid`.
3. Falhas acumulam em ordem fixa; `trybuild` congela diagnósticos.
4. Span do `proc_macro` é preservado na macro; o núcleo carrega coordenada lógica.

### R5 — Composição e expressividade SSR

1. Três formas de uso: template individual, componente com props tipadas e shell com slots nomeados.
2. A sintaxe aceita elemento conhecido, atributo calculado `(expr)`, atributo enumerado literal,
   texto tipado, blocos fechados `@if`/`@else`/`@for`/`@match`, componente com props e com filhos,
   `slot(nome)` e `Field`/`SemanticNode`.
3. Bloco Rust não contém I/O, relógio, id, caminho, aleatoriedade, escopo aberto nem expressão
   arbitrária no navegador; reutilização é composição Rust, sem `include`/`extends`/`import`.
4. `Page` de `html-auy` continua dona de `<html>`, `<head>`, `<body>`, skip link, região viva e
   `<main>`; slot vazio não emite wrapper.
5. Preset, locale, preferências A11y, tema, widgets e assets são **valores** resolvidos no
   composition root antes da primeira pintura; não mudam estrutura compilada nem API pública.
6. `SemanticNode` é a base de significado; não existe projeção A11y paralela.

### R6 — Segurança de conteúdo

1. CSP estático sem inline, sem `unsafe-inline`, sem `unsafe-eval` e sem nonce por request no HTML
   cacheável. Exceção só em resposta privada não-cacheável, com ADR e população nomeada.
2. Um único tipo opaco de markup confiável, produzido por produtor registrado com `RenderPolicy`
   nomeada, dono e allowlist versionada. `SanitizedHtml` e `TrustedMarkup` não são dois produtores.
3. `ExternalFrame` usa `sandbox` mínimo, `title` obrigatório, `referrerpolicy=no-referrer` e altura
   reservada; nunca `allow-scripts` junto de `allow-same-origin`.
4. `JsonForScript<T>` substitui `|json|safe` com escaping de `<` e `</`.
5. Nenhum `<script>` inline no template; JS é asset externo com hash e `type=module`/`defer`.
6. Nenhum atributo `on*`, `javascript:`, `srcdoc` ou expressão avaliada no cliente.

### R7 — Assets

1. AST declara `AssetKey`; `AssetResolver` no composition root resolve para URL versionada, ordem, tipo, prioridade e SRI.
2. `AssetPlan` de `html-auy` segue a escada `strict → policy → dynamic`; `strict` é default e obrigatório em HTML público/cacheável.
3. Chave desconhecida falha com `asset.missing`; URL fora do manifesto falha; nada de `latest`, CDN flutuante ou URL derivada de request.
4. Ordem é estável, deduplicada e verificável; `crossorigin` acompanha SRI.
5. Prioridade de rede é tipada (`FetchPriority`, `Loading`); LCP nunca recebe `loading=lazy`.
6. Manifesto de release registra hashes e ordem; nenhum timestamp, caminho absoluto ou id aleatório.

### R8 — Interatividade

1. Portas nomeadas: formulário GET/POST, `Action`/`PartialId` e `ServerFn<In, Out>`.
2. Método, `Operation`, `Path`, `Target`, `Swap`, `Trigger` e `PartialId` são conjuntos fechados registrados.
3. Formulário mutante usa CSRF; POST usa `303 See Other` por padrão; PUT/DELETE usam method override tipado.
4. `ServerFn` roda no servidor; `In` é validado pelo adaptador; `Out` mapeia para partial ou página.
5. Documento e fragmento são gerados pela **mesma AST** (`fragment.equivalent`).
6. Runtime cliente é asset externo mínimo: intercepta submit, envia dados, aplica `Swap`, move foco e atualiza região viva. Não avalia expressão, não escolhe URL, não monta HTML por template string, não sanitiza HTML hostil.
7. Swap usa parse do servidor + `replaceChildren()`/`setHTML()` com Trusted Types quando disponível; nunca `innerHTML` direto em dado não confiável.
8. Foco e `aria-live` são emitidos no fragmento (`focus.preserved`).

### R9 — Cache e entrega

1. `CachePlan` declara `public`, `private`, `partial_get`, `mutation` ou `no_store`; o adaptador aplica headers.
2. HTML público: `public, no-cache` + `ETag sha256` + `Vary: Accept-Encoding`; `304` estável.
3. HTML autenticado/formulário: `private, no-cache` + `ETag`; `no-store` é proibido em página navegável, mas a resposta de upload/segredo efêmero usa `CacheClass::NoStore` (sem `304`).
4. Asset com hash: `public, max-age=31536000, immutable`.
5. Partial GET é cacheável por `PartialId + contexto fechado`; partial POST não é cacheado publicamente.
6. Minificação de HTML é opcional, no build, medida e provada equivalente por DOM/MAIA; nunca por request.
7. Compressão `.br`/`.gz` é no build; ofuscação de HTML foi removida do escopo.
8. Invalidação é por escopo de módulo; nenhum `Cache::flush()` global.

### R10 — SEO e A11y

1. `SeoData`, canonical/hreflang e JSON-LD `@graph` são determinísticos e ordenados na mesma AST.
2. `Field`, `Label`, `Table`, `Caption`, `Button`, `FocusRegion` são tipos; `<label for>`, `<legend>`, `<th>`, `autocomplete`, `aria-invalid` e resumo de erro derivam de contrato.
3. Contraste, foco, reflow, movimento e leitores de tela são verificados por gates do navegador; a engine não promete conformidade real sem medição.

### R11 — Flexibilidade controlada

1. `strict` é default; `policy` exige nome, dono, allowlist, erro estruturado e teste; `dynamic` só no composition root, com ADR e redução a `strict` antes da emissão.
2. Escape por contexto, ordem canônica, determinismo, baseline A11y, ausência de runtime de template e fronteira de autoridade **não** são flexibilizados.
3. Qualquer forma flexível que introduza nonce, sessão, relógio, id aleatório ou `HashMap` na decisão de bytes é rejeitada.

### R12 — Compatibilidade e migração (demanda r-frotas)

1. Ler DTOs Rust existentes sem exigir `Display`/`Serialize` novo em cada struct.
2. Preservar nomes de template por módulo e permitir migração incremental, uma rota por vez.
3. Modo `parity` produz bytes idênticos às fixtures congeladas.
4. Renderização shadow ao lado de Askama compara DOM normalizado antes de trocar a engine.
5. Manter `pt-BR`, `America/Sao_Paulo`, decimais `0.0000`, datas Joda e ordem de colunas DataTables.
6. `JsonForScript<T>` substitui `|json|safe`; `CsrfField` substitui `csrf_token` solto; `TrustedMarkup` substitui `|safe`.
7. `DataTables` vira adapter com contrato de colunas/ordem/JSON escapado; classes DashLite viram tokens versionados.
8. Auditoria por rota conta `<script>` inline, `style=`, `|safe`, `on*`, `javascript:` e `write!` de HTML.

## 4. Requisitos não funcionais e gates

| Gate | Condição de falha |
|---|---|
| `schema.valid` / `ast.exhaustive` | nó desconhecido ou sem projetor |
| `element.known` / `attribute.known` / `children.invalid` | vocabulário inválido |
| `context.escape` / `api.removed` | tipo errado ou escape proibido |
| `effect.present` | I/O, relógio, id, caminho ou aleatoriedade no template |
| `determinism.injected` | ordenação instável no gerador |
| `asset.missing` / `asset.live` | chave ausente, URL livre ou `latest` |
| `partial.registered` / `swap.closed` / `fragment.equivalent` | partial, troca ou projeção inválida |
| `form.method_closed` / `path.registered` / `csrf.present` / `permission.declared` | operação insegura |
| `client.no_eval` / `focus.preserved` / `cache.partial` | runtime, foco ou cache inválidos |
| `cache.canonical` | ETag instável, nonce/PII no corpo público |
| `parity.dom` / `parity.bytes` | divergência contra fixtures do baseline |
| `a11y.field` / `seo.graph` | rótulo/foco/grafo ausente ou não determinístico |

## 5. Ordem de implementação

A sequência executável, com DoD, gates e critérios de ativação, está em
[`../implementation/README.md`](../implementation/README.md). Resumo:

1. Rigor de lint e workspace vazio (F-1).
2. AST e núcleo puro (F0) → parser e diagnóstico (F1) → codegen e bytes canônicos (F2).
3. Composição SSR expressiva (F3) → interatividade e partials (F4).
4. Assets e terceiros (F5) → adaptador e entrega (F6) → release e paridade (F7).
5. Aceite final (F8).

Segurança, interatividade e compatibilidade vêm antes de minificação porque são onde moram risco de
segurança e custo de migração.

## 6. Aceite final

O protótipo é considerado viável quando:

- `cargo check` e `cargo test` das crates passam com `--all-features` e sem features opcionais;
- golden e `trybuild` são estáveis em duas execuções;
- `ETag` e `304` são idênticos para o mesmo contexto fechado;
- partial e documento são equivalentes por DOM;
- nenhum erro de asset, partial, escape ou operação é advisório;
- modo `parity` reproduz as fixtures do r-frotas escolhidas;
- axe/sniff e medições de navegador são executados pelo consumidor, com evidência anexada.

## Limites

- Nenhuma API, crate ou benchmark foi implementado neste planejamento.
- Esta consolidação é histórica; [`../../MODULE.md`](../../MODULE.md) é a fonte normativa.
- Requisitos de paridade dependem de fixtures congeladas e não autorizam mudança no r-frotas.
- Conformidade real de A11y e resistência a ataque continuam sob verificação humana.
