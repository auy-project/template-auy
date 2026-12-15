# Askama: de uma árvore sintática a tokens Rust e bytes

## Fontes

- `_ref/Askama`, commit `a466e7f08c6cac48c211b36646421ff0bb14e889` (2026-12-15). Foram lidos: `askama_macros/src/lib.rs`, `askama_derive/src/lib.rs`, `askama_derive/src/config.rs`, `askama_derive/src/input.rs`, `askama_derive/src/heritage.rs`, `askama_derive/src/generator.rs`, `askama_derive/src/generator/node.rs`, `askama_derive/src/generator/expr.rs`, `askama_derive/src/generator/helpers/macro_invocation.rs`, `askama_derive/src/integration.rs`, `askama_parser/src/lib.rs`, `askama_parser/src/node.rs`, `askama_parser/src/expr.rs`, `askama/src/lib.rs`, `askama/src/error.rs`, `askama/src/filters/escape.rs`.

## 1. A fronteira proc-macro

O ponto de entrada público é um derive: `#[proc_macro_derive(Template, attributes(template))]` chama `askama_derive::make_derive_template!`, que por sua vez fornece `extern crate askama` ao corpo gerado (`_ref/Askama/askama_macros/src/lib.rs:6-11`). `derive_template` analisa o item Rust, constrói um `TemplateInput` e chama `build_template`; qualquer `CompileError` é convertido em `compile_error!(#msg)` mais um esqueleto de item, para que o Rust ainda tenha um tipo sobre o qual reportar erros subsequentes (`_ref/Askama/askama_derive/src/lib.rs:270-297`). Todo o código é emitido dentro de `const _: () = { … }` (`_ref/Askama/askama_derive/src/lib.rs:302-323`).

A configuração — diretórios, sintaxes, escapers e whitespace — é memorizada por uma chave que inclui a raiz do manifesto, a fonte e o caminho do `askama.toml` (`_ref/Askama/askama_derive/src/config.rs:60-90`); a lista de escapers combina extensões configuradas com os padrões `askama::filters::*` (`_ref/Askama/askama_derive/src/config.rs:162-173`). O escaper de cada template é escolhido pelo atributo `escaping` ou pela extensão do arquivo; se nenhum casar, o erro é de compilação (`_ref/Askama/askama_derive/src/input.rs:91-113`).

## 2. Texto literal e expressões como tokens Rust

O parser produz `Node` (`Lit`, `Comment`, `Expr`, `Call`, `Let`, `If`, `Match`, `Loop`, `Extends`, `BlockDef`, `Include`, `Import`, `Macro`, `Raw`, `Break`, `Continue`, `FilterBlock`) e `Parsed` mantém a fonte viva junto com a AST (`_ref/Askama/askama_parser/src/node.rs:19-41`; `_ref/Askama/askama_parser/src/lib.rs:47-79`). Um `Lit` não é um único blobo: ele separa `lws`, `val` e `rws` para aplicar supressão de whitespace (`_ref/Askama/askama_parser/src/node.rs:1120-1141`). As expressões são uma enum Rust-like — `BoolLit`, `NumLit`, `StrLit`, `Var`, `Path`, `Array`, `AssociatedItem`, `Filter`, `BinOp`, `Call`, `Struct`, `RustMacro` etc. — com `span` em cada variante (`_ref/Askama/askama_parser/src/expr.rs:205-284`).

No gerador, `handle` despacha `Node::Lit` para `write_lit`, que empilha `Writable::Lit` com `Cow::Borrowed` sobre a fatia da fonte; `Node::Expr` vai para `write_expr` (`_ref/Askama/askama_derive/src/generator/node.rs:99-122`). `write_lit` não copia a string: guarda referências emprestadas e aplica `Preserve`/`Minimize`/`Suppress` conforme os marcadores de whitespace (`_ref/Askama/askama_derive/src/generator/node.rs:1750-1789`). `write_expr_item` empilha `Writable::Expr`, mas antes tenta `compile_time_escape`: literais simples são escapados pelo próprio proc-macro (`_ref/Askama/askama_derive/src/generator/node.rs:1499-1512`; `_ref/Askama/askama_derive/src/generator.rs:484-486`).

A descarga para tokens Rust acontece em `write_buf_writable`. Um `Writable::Lit` vira literal de string Rust com `string_escape` e `buf.write_str_lit`; um `Writable::Expr` é visitado por `visit_expr` (traduzindo cada variante da AST em tokens, `_ref/Askama/askama_derive/src/generator/expr.rs:63-124`), passa por `auto_escape` salvo se já vier marcado como seguro, e é envolvido em `askama::filters::Writable(...).askama_write(...)` (`_ref/Askama/askama_derive/src/generator/node.rs:1696-1743`). Trecho literal de 20 linhas do gerador, iniciando na assinatura em `_ref/Askama/askama_derive/src/generator/node.rs:1706`:

```rust
    pub(crate) fn write_buf_writable(
        &mut self,
        ctx: &Context<'_>,
        buf: &mut Buffer,
    ) -> Result<SizeHint, CompileError> {
        let mut size_hint = SizeHint::EMPTY;
        let items = mem::take(&mut self.buf_writable.buf);
        let var_writer = crate::var_writer();
        let var_values = crate::var_values();

        for item in &items {
            match item {
                Writable::Lit { value, span } => {
                    size_hint += value.len();
                    let mut literal = String::new();
                    string_escape(&mut literal, value);
                    buf.write_str_lit(literal, ctx.span_for_node(*span));
                }
                Writable::Expr(s) => {
                    size_hint += 3;
```

Variáveis locais são resolvidas por `MapChain::resolve_or_self`, que transforma um nome não-local em `self.nome`; desse modo, um campo inexistente é um erro do compilador Rust, não uma exceção de runtime (`_ref/Askama/askama_derive/src/generator.rs:766-775`; `_ref/Askama/askama_derive/src/generator/expr.rs:988-1002`). Caminhos são escritos como campos/segmentos com spans vindos da fonte original (`_ref/Askama/askama_derive/src/generator/expr.rs:957-985`; `_ref/Askama/askama_derive/src/integration.rs:211-217`).

## 3. Herança e macros

`Context::new` percorre a AST e constrói mapas de blocos, macros, imports, `block_holders` e `block_parents`, rejeitando `extends` duplicado, blocos duplicados no mesmo arquivo e blocos aninhados em estruturas proibidas (`_ref/Askama/askama_derive/src/heritage.rs:84-158`). `extends` e `import` são resolvidos para caminhos reais via `config.find_template` (`_ref/Askama/askama_derive/src/heritage.rs:194-210`).

`Heritage::new` começa no contexto folha e sobe a cadeia `extends`, acumulando em `blocks: HashMap<nome, Vec<(contexto, definição)>>` — a ordem do vetor é a ordem da linhagem, do filho ao ancestral (`_ref/Askama/askama_derive/src/heritage.rs:13-38`). `impl_template_inner` executa o contexto filho uma primeira vez com `RenderFor::Extends` (descartando a saída, mas preservando avaliações de variáveis) e só então renderiza o contexto raiz da herança com `RenderFor::Template` (`_ref/Askama/askama_derive/src/generator/node.rs:27-50`). `write_block` calcula o índice da definição na linhagem: nome explícito começa em 0; `super()` incrementa o índice; blocos recursivos são erro (`_ref/Askama/askama_derive/src/generator/node.rs:1361-1382`). Ele mescla macros/imports do filho que não sobrescrevem os do pai e gera o corpo com um `Generator` filho (`_ref/Askama/askama_derive/src/generator/node.rs:1394-1450`).

Macros são resolvidas em tempo de compilação: `write_call` procura a definição no contexto local ou no `import` correspondente, com erro imediato se o escopo ou a macro não existir (`_ref/Askama/askama_derive/src/generator/node.rs:749-798`). Chamadas recursivas são transformadas em métodos Rust reais por `write_macro_functions`, que cria `fn __askama_macro_N` com parâmetros tipados e um `caller: &dyn Fn(...)` opcional (`_ref/Askama/askama_derive/src/generator/helpers/macro_invocation.rs:500-526`; ``_ref/Askama/askama_derive/src/generator/helpers/macro_invocation.rs:531-624`).

## 4. Display/Template: como os bytes saem

`impl_template` gera uma função `render_into_with_values(&self, &mut dyn fmt::Write, &dyn Values) -> askama::Result<()>` contendo o corpo e uma constante `SIZE_HINT` (`_ref/Askama/askama_derive/src/generator.rs:268-309`). `Template: fmt::Display + FastWritable` fornece `render`, `render_into`, `write_into` e o método obrigatório `render_into_with_values`; `render` reserva `SIZE_HINT` antes de escrever (`_ref/Askama/askama/src/lib.rs:113-166`). `impl_everything` implementa `Display` e `FastWritable` delegando a `Template::render_into` e `Template::render_into_with_values` (`_ref/Askama/askama_derive/src/integration.rs:18-82`). `Display::fmt` mapeia qualquer `askama::Error` para `fmt::Error`, portanto `to_string()` perde a causa — o próprio trait recomenda `render()`/`write_into()` por serem monomórficos, com diferença documentada de 100–200% (`_ref/Askama/askama/src/lib.rs:99-113`).

O escape é uma decisão de tipos: `auto_escape` emite `AutoEscaper::new(&expr, escaper).askama_auto_escape()?`, exceto para o escaper `Text`, que devolve a expressão intacta (`_ref/Askama/askama_derive/src/generator/node.rs:1693-1704`). `AutoEscaper` usa `EscapeDisplay` para valores `Display`, mas devolve o próprio valor para `T: HtmlSafe` (`_ref/Askama/askama/src/filters/escape.rs:181-237`).

## 5. Compile-time vs runtime

**Compile time:** erros de sintaxe do template, `extends` duplicado, bloco duplicado, blocos recursivos, macro/import inexistente, ausência de escaper para a extensão, ausência de campo Rust e incompatibilidade de tipos nas expressões geradas. A falha vira `compile_error!` no token stream (`_ref/Askama/askama_derive/src/lib.rs:283-296`; `_ref/Askama/askama_derive/src/heritage.rs:109-139`; `_ref/Askama/askama_derive/src/input.rs:104-113`; `_ref/Askama/askama_derive/src/generator/node.rs:777-787`; ``_ref/Askama/askama_derive/src/generator/node.rs:1365-1380`).

**Runtime:** `askama::Error` é não-exaustivo e contém apenas `Fmt`, `ValueMissing`, `ValueType`, `Custom` (via `?` no template), e `Json` opcional (`_ref/Askama/askama/src/error.rs:17-32`). Ou seja, estrutura, nomes e tipos são decididos antes de executar; o que sobra são falhas de escrita, valores dinâmicos via `Values` e erros originados pelo código de usuário/filtros.

## Limites

- Não verificado: comportamento de `askama_derive/src/filter_fn.rs`, `askama_derive/src/tests.rs`, benchmarks, integrações HTTP (axum/actix/warp/poem/rocket) e o livro em `book/`.
- Não verificado: implementação interna dos filtros std (`askama/src/filters/*.rs` exceto `escape.rs`), de `askama/src/values.rs` e de `askama_escape/src/lib.rs`.
- Não verificado: testes de UI (erros exibidos) e produção de spans nightly (`nightly-spans`).
