# Handlebars-Rust e Liquid-Rust: helpers, filtros e ponto de escape

## Fontes

- `_ref/Handlebars-Rust`, commit `83f5d88746d96304c6ff6a5d1e289ffdc5f83c27` (2026-12-14). Foram lidos: `src/{registry,render,template,error,output,block,support}.rs`, `src/helpers/mod.rs`.
- `_ref/Liquid-Rust`, commit `e9ca373802c65476809cc0a96ab1fe4b0a45e51d` (2026-12-01). Foram lidos: `src/{parser,template,partials}.rs`, `crates/core/src/parser/{parser,filter,filter_chain,text,lang,registry}.rs`, `crates/core/src/runtime/{runtime,renderable}.rs`, `crates/core/src/error/error.rs`, `crates/lib/src/stdlib/filters/html.rs`.

## 1. Dois modelos de extensão

Handlebars compila a fonte com pest (`HandlebarsParser::parse(Rule::handlebars, source)`), convertendo falhas de sintaxe em `TemplateError` com linha/coluna (`_ref/Handlebars-Rust/src/template.rs:664-688`). A AST é uma lista de `TemplateElement`: `RawString`, `HtmlExpression`, `Expression`, `HelperBlock`, `DecoratorExpression/Block`, `PartialExpression/Block`, `Comment` (`_ref/Handlebars-Rust/src/template.rs:29-34,1109-1119`). Não há bytecode: a própria enum implementa `Renderable` e despacha na renderização (`_ref/Handlebars-Rust/src/render.rs:868-933`). O `Registry` concentra templates, helpers, decorators, escape fn e fontes (`_ref/Handlebars-Rust/src/registry.rs:59-82`), com `register_helper` recebendo `Box<dyn HelperDef + Send + Sync>` e `register_escape_fn` trocando a função global (`_ref/Handlebars-Rust/src/registry.rs:511-514,598-614`). `dev_mode` recompila o template a cada acesso quando a fonte veio de arquivo (`_ref/Handlebars-Rust/src/registry.rs:626-646`).

Liquid, por outro lado, monta uma `Language` a partir de três `PluginRegistry`: `blocks`, `tags` e `filters` (`_ref/Liquid-Rust/src/parser.rs:16-24`; `_ref/Liquid-Rust/crates/core/src/parser/lang.rs:6-12`). `with_stdlib` regista explicitamente tags (`assign`, `for`, `include`, `render`, …), blocos (`raw`, `if`, `case`, `capture`, …) e uma longa lista de filtros (`_ref/Liquid-Rust/src/parser.rs:44-110`). `Parser::parse` chama `parser::parse` e envolve o resultado em `runtime::Template` (`_ref/Liquid-Rust/src/parser.rs:241-246`). O resultado é uma árvore de objetos `Box<dyn Renderable>`, não uma AST interpretada nem tokens Rust (`_ref/Liquid-Rust/crates/core/src/parser/parser.rs:57-79`).

## 2. Helper vs filtro

`HelperDef` tem duas portas de entrada: `call_inner`, que devolve um `ScopedJson` tipado e é composável em subexpressões, e `call`, que escreve num `Output` e serve para helpers de bloco como `if`/`each` (`_ref/Handlebars-Rust/src/helpers/mod.rs:79-145`). A implementação padrão de `call` chama `call_inner` e aplica `do_escape` ao resultado. Quando um helper só implementa `call`, `call_helper_for_value` captura a saída num `StringOutput` com escape temporariamente desligado e tenta reconstruir um `Json::String` a partir dela — com a ressalva documentada de que isso é propenso a bugs com números (`_ref/Handlebars-Rust/src/render.rs:603-635`).

Em Liquid, o filtro é uma função pura sobre valores: `Filter::evaluate(&self, input: &dyn ValueView, runtime: &dyn Runtime) -> Result<Value>`, enquanto `ParseFilter::parse` converte argumentos sintáticos numa instância `Box<dyn Filter>` (`_ref/Liquid-Rust/crates/core/src/parser/filter.rs:143-145,221-225`). `FilterChain` guarda `entry: Expression` e `filters: Vec<Box<dyn Filter>>`; `evaluate` aplica cada filtro em sequência, envolvendo o valor em `ValueCow::Owned` e anexando contexto de erro, e `render_to` escreve `entry.render()` diretamente (`_ref/Liquid-Rust/crates/core/src/parser/filter_chain.rs:13-42,57-62`). Ou seja: helpers do Handlebars podem controlar fluxo e escrita; filtros do Liquid transformam valores, e tags/blocks separados controlam fluxo.

## 3. Onde o escape acontece

Handlebars decide por elemento sintático: `Expression` e `HtmlExpression` caem no mesmo braço, mas `HtmlExpression` (`{{{...}}}`) liga `disable_escape` antes de avaliar e o desliga depois; o braço normal renderiza o valor e chama `do_escape` (`_ref/Handlebars-Rust/src/render.rs:878-917`). `do_escape` consulta `rc.is_disable_escape()` e, se não estiver desligado, aplica `registry.get_escape_fn()` a um `String` já renderizado (`_ref/Handlebars-Rust/src/render.rs:829-835`). A função padrão escapa `< > " & ' \` =` para entidades (`_ref/Handlebars-Rust/src/support.rs:40-56`). Portanto escape é uma etapa de renderização, por string, configurável globalmente via `register_escape_fn`.

Liquid não tem autoescape global: `escape` e `escape_once` são filtros explícitos do stdlib, registrados na lista de `with_stdlib` (`_ref/Liquid-Rust/src/parser.rs:74-76`) e implementados por uma função que percorre os caracteres e substitui `< > ' " &` (`_ref/Liquid-Rust/crates/lib/src/stdlib/filters/html.rs:20-63`). Texto literal é escrito cru por `Text::render_to` (`_ref/Liquid-Rust/crates/core/src/parser/text.rs:20-24`) e `FilterChain::render_to` escreve o valor semi-escapado sem nova decisão (`_ref/Liquid-Rust/crates/core/src/parser/filter_chain.rs:57-62`). A responsabilidade pela segurança é do autor do template, que precisa aplicar `| escape`.

## 4. Runtime e erros

`Template::render_to` do Liquid constrói um `RuntimeBuilder` com globals e partials por chamada e delega a `runtime::Template::render_to` (`_ref/Liquid-Rust/src/template.rs:14-33`); o trait `Runtime` expõe partials, nome atual, roots, leitura/escrita do stack e `registers` para plugins (`_ref/Liquid-Rust/crates/core/src/runtime/runtime.rs:10-39`). Erros de parse e de render usam o mesmo `Error`, com mensagem, backtrace de `Trace`s e causa encadeada (`_ref/Liquid-Rust/crates/core/src/error/error.rs:13-28`).

Handlebars guarda o estado da renderização em `RenderContext` (helpers locais, pilha de blocos, `disable_escape` e informações de indentação) (`_ref/Handlebars-Rust/src/render.rs:37-72`), e `RenderError` carrega nome do template, linha e coluna (`_ref/Handlebars-Rust/src/error.rs:16-43`). Ambos, portanto, só detectam problemas dependentes de dados durante a renderização; problemas estruturais aparecem no `register`/`parse`.

## Limites

- Não verificado: conteúdo integral de `src/grammar.rs`, dos helpers concretos (`helper_each.rs`, `helper_if.rs`, `helper_lookup.rs`, `helper_raw.rs`) e dos decorators do Handlebars.
- Não verificado: `src/partials.rs`, estratégias `eager`/`lazy`/`ondemand` de partials do Liquid, derive macros e os filtros stdlib exceto `html.rs`.
- Não verificado: testes de escaping, benchmarks e a crate `liquid-core` além dos arquivos citados acima.
