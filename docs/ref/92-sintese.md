# 92 — Síntese das 20 engines: o que entra na arquitetura

> Fechamento comparativo das trilhas. Toda afirmação de mecanismo remete à trilha; a decisão
> final está em `docs/design/`. Este arquivo não inventa citação: as locações vivem nos
> arquivos por família, verificados por `python3 docs/ref/verify_dossier.py`.

## Eixo 1 — Quando o erro aparece

| Momento | Engines | Lição para `template-auy` |
|---|---|---|
| Compilação AOT | Askama, JSX/React, Pug, Razor (pré-compilação), Twig, Blade, Jinja (`compile_templates`) | Erro de estrutura, nome e tipo deve aparecer em `cargo check`. Ver `rust-compiled/askama.md`, `js-compiled/jsx.md`, `server-native/go-razor.md`. |
| JIT/cache com validação | EtaJS, Vento, Nunjucks, Handlebars, Mustache, Tera, MiniJinja, Thymeleaf | Cache e checksum resolvem recompilação, não produzem artefato; ficam fora do núcleo. Ver `js-compiled/eta-vento.md`, `dynamic-interpreted/jinja.md`. |
| Execução | Go templates, Liquid, Handlebars-Rust, Mustache | Campo inexistente e tipo errado descobertos na renderização são o modo que queremos eliminar. Ver `server-native/go-razor.md`, `rust-compiled/tradeoffs.md`. |

**Decisão:** compilação AOT por proc-macro, sem interpretador e sem `render(context)` na API.

## Eixo 2 — Forma do artefato

- **Tokens Rust** (Askama): o próprio rustc checa campos e tipos; o gerador não precisa
  reimplementar checagem de tipo. Ver `rust-compiled/askama.md`.
- **Bytecode** (Tera, MiniJinja): simples de inspecionar e cachear, mas exige VM. Ver
  `rust-compiled/tera-minijinja.md`.
- **Função JS** (EtaJS, Vento, Pug, Nunjucks): compila para `new Function`; escape de dados
  aberto epara runtime. Ver `js-compiled/eta-vento.md`, `js-compiled/pug.md`.
- **Código hospedeiro em cache** (Blade, Razor, Twig, Jinja): PHP/C#/Python gerados e
  avaliados; úteis para hot reload, incompatíveis com `no_std`. Ver `server-native/`.
- **Árvore interpretada** (Go, Liquid, Thymeleaf, Mustache): erro e escape tardios. Ver
  `dynamic-interpreted/`.

**Decisão:** AST própria imutável `template-ast/1` → validadores puros → tokens Rust →
`html-auy`. Nenhuma VM, `eval`, `new Function` ou cache de compilação no núcleo.

## Eixo 3 — Escape

| Modelo | Onde decidido | Adequação |
|---|---|---|
| Por tipo de valor (`HtmlSafe`, `AutoEscaper`) em Askama; por posição em `html-auy` | compilação | **adotado** |
| Contextual reescrito na AST em Go `html/template` | pré-execução | inspira a validação de posição, mas sem reescrita em runtime |
| Léxico (`#{}`/`!{}` em Pug; `{!! !!}`/`{{ }}` em Blade; `~` em EtaJS) | sintaxe do autor | rejeitado: deixa a escolha nas mãos de quem escreve |
| `raw`/`SafeString`/`th:utext`/`Htmlable` por valor | runtime | **rejeitado**: anula a garantia |
| `autoescape` configurável (Vento desligado, Jinja por escopo) | configuração | rejeitado: dois comportamentos para o mesmo template |

**Contradição resolvida:** `js-compiled/tradeoffs.md` chegou a recomendar um construtor
explícito de HTML cru porque EtaJS e Pug oferecem bruto sintaticamente. A recomendação foi
**rejeitada** e corrigida na trilha: em `html-auy`, `Raw`/`|safe` foram removidos por decisão
arquitetural; conteúdo hostil é dado do consumidor, não escape hatch da macro.

## Eixo 4 — Composição

- Askama resolve herança e macros em compile time com cadeia ordenada e funções Rust geradas
  (`rust-compiled/askama.md`): inspira componentes tipados e erro de recursão.
- Blade/Twig/Razor/Jinja usam include/extends com caminho, cache e herança em arquivo
  (`server-native/blade.md`, `dynamic-interpreted/jinja.md`): caminho e autoridade nas mãos do
  template; **rejeitado**.
- Handlebars/Liquid registram helpers e filtros em runtime
  (`dynamic-interpreted/mustache-handlebars.md`, `rust-compiled/handlebars-liquid.md`):
  tabela aberta e erro adiado; **rejeitado**.
- JSX compoe por funções e children (`js-compiled/jsx.md`): forma declarativa serve, modelo
  de elementos mutáveis não.

**Decisão:** reutilização é composição Rust (função/componente), sem `include`, `extends`,
`import` ou registro de helper por string.

## Eixo 5 — Whitespace e determinismo

Askama separa `lws`/`val`/`rws` e aplica política na AST; EtaJS resolve `trimWS` antes do
codegen; Pug separa lexer/parser/codegen; Handlebars depende de flags e estado de renderização.
Ver `rust-compiled/tradeoffs.md`, `js-compiled/tradeoffs.md`.

**Decisão:** whitespace é função pura da AST, resolvida antes do codegen. Nenhuma decisão de
formatação durante escrita, nenhuma dependência de `HashMap`, locale ou mtime.

## Eixo 6 — Diagnóstico

- Span com linha/coluna: JSX, Askama, Pug, EtaJS, Jinja, Twig, Go, Razor, Thymeleaf.
- Erro estruturado com código e sugestão: o diferencial que a tese AIOA exige; nenhuma das
  engines consultadas devolve `{code, message, reproduce, hint?, retryable?}` completo. Ver
  `dynamic-interpreted/tradeoffs.md` e `docs/design/04-compilacao-e-diagnostico.md`.

**Decisão:** manter span do autor no nó da AST e devolver erro canônico AIOA; `trybuild`
congela o formato.

## Matriz final de adoção

| Mecanismo | Origem observada | Status |
|---|---|---|
| Declaração markup-like | JSX, Pug | adotar forma, rejeitar VDOM |
| Parser/AST separado do proc-macro | Askama, Jinja, Pug | adotar |
| Tokens Rust como artefato | Askama | adotar |
| Escape por tipo/posição | Askama + `html-auy` | adotar |
| Span e erro precoce | JSX, Askama, Go | adotar |
| Whitespace resolvido na AST | Askama, EtaJS | adotar |
| Composição por funções | JSX, Askama | adotar |
| VM/bytecode | Tera, MiniJinja | rejeitar |
| Runtime registry | Handlebars, Liquid, Vento | rejeitar |
| Include/herança por arquivo | Blade, Twig, Jinja, Askama | rejeitar |
| SafeString/raw | EtaJS, Vento, Blade, Thymeleaf | rejeitar |
| Cache por mtime/checksum | Blade, Razor, Twig | rejeitar no núcleo |

## Limites

- Nenhuma engine foi executada ou benchmarked neste dossiê; comparações são de mecanismo lido.
- A filosofia auy é o critério de decisão, não uma propriedade medida das engines.
- O código Rust 1.100 ainda não existe; custos de compilação e monomorphização são
  `não verificado` até o primeiro protótipo.
