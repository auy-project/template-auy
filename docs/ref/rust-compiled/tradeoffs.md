# Tradeoffs: cinco motores e decisões para o template-auy

## Fontes

- `_ref/Askama`, commit `a466e7f08c6cac48c211b36646421ff0bb14e889`: `askama_macros/src/lib.rs`, `askama_derive/src/lib.rs`, `askama_derive/src/config.rs`, `askama_derive/src/input.rs`, `askama_derive/src/heritage.rs`, `askama_derive/src/generator.rs`, `askama_derive/src/generator/node.rs`, `askama_derive/src/generator/expr.rs`, `askama_derive/src/generator/helpers/macro_invocation.rs`, `askama_derive/src/integration.rs`, `askama_parser/src/node.rs`, `askama/src/lib.rs`, `askama/src/error.rs`, `askama/src/filters/escape.rs`.
- `_ref/Tera`, commit `4ad3cd3f078e73f091dedd0272539e6497a89059`: `tera/src/tera.rs`, `tera/src/template.rs`, `tera/src/errors.rs`, `tera/src/parsing/lexer.rs`, `tera/src/parsing/parser.rs`, `tera/src/parsing/ast.rs`, `tera/src/parsing/compiler.rs`, `tera/src/parsing/instructions.rs`, `tera/src/vm/interpreter.rs`.
- `_ref/MiniJinja`, commit `f42734b6e4458aa3bfc8c7b8a05ea4eb84f474db`: `minijinja/src/environment.rs`, `minijinja/src/template.rs`, `minijinja/src/error.rs`, `minijinja/src/loader.rs`, `minijinja/src/compiler/ast.rs`, `minijinja/src/compiler/codegen.rs`, `minijinja/src/vm/mod.rs`.
- `_ref/Handlebars-Rust`, commit `83f5d88746d96304c6ff6a5d1e289ffdc5f83c27`: `src/registry.rs`, `src/render.rs`, `src/template.rs`, `src/error.rs`, `src/support.rs`, `src/helpers/mod.rs`.
- `_ref/Liquid-Rust`, commit `e9ca373802c65476809cc0a96ab1fe4b0a45e51d`: `src/parser.rs`, `src/template.rs`, `crates/core/src/parser/parser.rs`, `crates/core/src/parser/filter.rs`, `crates/core/src/parser/filter_chain.rs`, `crates/core/src/parser/text.rs`, `crates/core/src/parser/lang.rs`, `crates/core/src/parser/registry.rs`, `crates/core/src/runtime/runtime.rs`, `crates/core/src/error/error.rs`, `crates/lib/src/stdlib/filters/html.rs`.

## 1. Quadro comparativo

| Sistema | Momento do erro | Runtime | Escape | Extensibilidade | Custo de compilação |
|---|---|---|---|---|---|
| Askama | Sintaxe, herança, macros e nomes de campos no proc-macro, virando `compile_error!` (`_ref/Askama/askama_derive/src/lib.rs:283-296`; `_ref/Askama/askama_derive/src/heritage.rs:109-139`; `_ref/Askama/askama_derive/src/input.rs:104-113`); sobram `Fmt`, `ValueMissing`, `ValueType`, `Custom`, `Json` (`_ref/Askama/askama/src/error.rs:17-32`) | Monomórfico: tokens Rust em `render_into_with_values`, com `SIZE_HINT` e writer `fmt::Write`/`io::Write` (`_ref/Askama/askama_derive/src/generator.rs:268-301`; `_ref/Askama/askama/src/lib.rs:113-166`) | Escaper escolhido pela extensão em compile time (`_ref/Askama/askama_derive/src/input.rs:91-113`); literais podem ser escapados pelo proc-macro (`_ref/Askama/askama_derive/src/generator.rs:484-486`), demais passam por `AutoEscaper` (`_ref/Askama/askama_derive/src/generator/node.rs:1696-1704`; `_ref/Askama/askama/src/filters/escape.rs:181-237`) | Configuração `askama.toml`, `#[askama::filter_fn]` (`_ref/Askama/askama_macros/src/lib.rs:13-18`), macros/imports resolvidos no derive (`_ref/Askama/askama_derive/src/heritage.rs:194-210`) | Alto no build: parser + geração + checagem pelo rustc; zero parsing no hot path |
| Tera | Sintaxe no `Template::new`; filtros/components/includes desconhecidos e blocos órfãos em `finalize_templates`; dados em `RenderingError` com span (`_ref/Tera/tera/src/template.rs:44-63`; `_ref/Tera/tera/src/tera.rs:591-640`; `_ref/Tera/tera/src/tera.rs:737-810`; `_ref/Tera/tera/src/vm/interpreter.rs:968-972`) | Bytecode `Instruction` executado por VM com pilha (`_ref/Tera/tera/src/parsing/instructions.rs:8-91`; `_ref/Tera/tera/src/vm/interpreter.rs:54-59`) | Por sufixo do nome + `escape_fn`, aplicado em `write_value` (`_ref/Tera/tera/src/tera.rs:176-182`; `_ref/Tera/tera/src/tera.rs:286-293`; `_ref/Tera/tera/src/vm/interpreter.rs:884-915`) | `register_filter`/`test`/`function`, `set_escape_fn`, delimiters (`_ref/Tera/tera/src/tera.rs:210-229`; `_ref/Tera/tera/src/tera.rs:286-348`) | Médio: lexer→AST→bytecode+`optimize()` ao adicionar template (`_ref/Tera/tera/src/template.rs:66-79`); cache em `HashMap` (`_ref/Tera/tera/src/tera.rs:72`) |
| MiniJinja | `SyntaxError` em `CompiledTemplate::new`; `UnknownFilter`/`UndefinedError`/`WriteFailure`/`OutOfFuel` na VM (`_ref/MiniJinja/minijinja/src/template.rs:463-489`; `_ref/MiniJinja/minijinja/src/error.rs:92-143`; `_ref/MiniJinja/minijinja/src/vm/mod.rs:493-502`) | `Instructions` por template/bloco executadas por VM (`_ref/MiniJinja/minijinja/src/template.rs:437-449`; `_ref/MiniJinja/minijinja/src/compiler/codegen.rs:624-653`; `_ref/MiniJinja/minijinja/src/vm/mod.rs:469-502`) | Callback por nome em `CompiledTemplate::initial_auto_escape`; `write_escaped` em `Emit` (`_ref/MiniJinja/minijinja/src/environment.rs:487-492`; `_ref/MiniJinja/minijinja/src/template.rs:488`; `_ref/MiniJinja/minijinja/src/vm/mod.rs:493-502`) | `add_filter`/`add_test`/`add_function`/`add_global`, loader + auto reload, formatador customizado (`_ref/MiniJinja/minijinja/src/environment.rs:68-84`; `_ref/MiniJinja/minijinja/src/environment.rs:733-788`; `_ref/MiniJinja/minijinja/src/loader.rs:325-357`) | Médio: parse+codegen na inserção; `Arc<CompiledTemplate>` em cache, recompilação condicional por `is_uptodate()` (`_ref/MiniJinja/minijinja/src/loader.rs:286-357`) |
| Handlebars-Rust | `TemplateError` no `Template::compile2` com linha/coluna; `RenderError` com nome/linha/coluna na renderização (`_ref/Handlebars-Rust/src/template.rs:664-688`; `_ref/Handlebars-Rust/src/error.rs:16-43`) | Árvore de `TemplateElement` interpretada por `Renderable`, com `RenderContext` mutável (`_ref/Handlebars-Rust/src/render.rs:37-72`; `_ref/Handlebars-Rust/src/render.rs:868-933`; `_ref/Handlebars-Rust/src/template.rs:1109-1119`) | `{{{...}}}` desliga `disable_escape`; `do_escape` aplica `escape_fn` a uma String já renderizada (`_ref/Handlebars-Rust/src/render.rs:829-835`; `_ref/Handlebars-Rust/src/render.rs:878-917`; `_ref/Handlebars-Rust/src/support.rs:40-56`) | `register_helper`, `register_decorator`, `register_partial`, `register_escape_fn`, `dev_mode` (`_ref/Handlebars-Rust/src/registry.rs:282-313`; `_ref/Handlebars-Rust/src/registry.rs:511-514`; `_ref/Handlebars-Rust/src/registry.rs:590-614`; `_ref/Handlebars-Rust/src/registry.rs:626-646`) | Baixo-médio: pest→AST na inserção, recompila em dev mode; sem geração de código |
| Liquid-Rust | `parse`/`parse_variable` devolvem `Error` com pest convertido; mesma `Error` com `Trace` em parse e render (`_ref/Liquid-Rust/src/parser.rs:241-246`; `_ref/Liquid-Rust/crates/core/src/parser/parser.rs:49-79`; `_ref/Liquid-Rust/crates/core/src/error/error.rs:13-28`) | Árvore de `Box<dyn Renderable>` executada contra `RuntimeBuilder` por chamada (`_ref/Liquid-Rust/src/template.rs:14-33`; `_ref/Liquid-Rust/crates/core/src/parser/parser.rs:57-79`; `_ref/Liquid-Rust/crates/core/src/runtime/runtime.rs:10-39`) | Nenhum autoescape: `escape`/`escape_once` são filtros explícitos (`_ref/Liquid-Rust/src/parser.rs:74-76`; `_ref/Liquid-Rust/crates/lib/src/stdlib/filters/html.rs:20-63`); `FilterChain::render_to` escreve o resultado (`_ref/Liquid-Rust/crates/core/src/parser/filter_chain.rs:57-62`) | `PluginRegistry` de blocks/tags/filters, `ParserBuilder::stdlib()` (`_ref/Liquid-Rust/src/parser.rs:16-24`; `_ref/Liquid-Rust/src/parser.rs:44-110`; `_ref/Liquid-Rust/crates/core/src/parser/lang.rs:6-12`; `_ref/Liquid-Rust/crates/core/src/parser/registry.rs:19-34`) | Baixo: pest + construção da árvore; nenhuma compilação de código, mas dispatch dinâmico na renderização |

## 2. Decisões para o template-auy

Cada recomendação é fundamentada nas locações acima. `rejeitada` marca opção que conflita com a filosofia auy (artefato validado por tipos, macro como açúcar sobre núcleo testável, sem `String` crua, sem camada advisory, erro em compilação sempre que decidível).

### D1 — Onde o template é compilado

- **Prós:** compilar no derive, como Askama, elimina parsing no hot path e transforma sintaxe inválida em erro do build (`_ref/Askama/askama_macros/src/lib.rs:6-11`; `_ref/Askama/askama_derive/src/lib.rs:270-296`).
- **Contras:** perde carregamento dinâmico; Tera, MiniJinja e Liquid aceitam fontes em runtime (`_ref/Tera/tera/src/tera.rs:860-895`; `_ref/MiniJinja/minijinja/src/loader.rs:325-357`; `_ref/Liquid-Rust/src/parser.rs:241-246`).
- **Recomendação:** compilação em build time com núcleo de parser testável separado — o pipeline do Askama (`parser` → `derive` → gerador); manter uma API de parser para os testes, sem expor renderização dinâmica na API pública. **rejeitada:** adotar `add_template`/`register_template_string` como caminho principal.

### D2 — Forma do artefato intermediário

- **Prós:** tokens Rust permitem ao próprio rustc checar campos e tipos (`_ref/Askama/askama_derive/src/generator/expr.rs:957-985`; `_ref/Askama/askama_derive/src/generator.rs:773-775`).
- **Contras:** bytecode VM simplifica hot reload e inspeção (`_ref/Tera/tera/src/parsing/instructions.rs:8-91`; `_ref/MiniJinja/minijinja/src/template.rs:437-449`).
- **Recomendação:** gerar tokens Rust a partir de AST própria; a AST é o núcleo testável e os tokens são o artefato validado pelo compilador. **rejeitada:** interpretar uma árvore `Box<dyn Renderable>` estilo Liquid (`_ref/Liquid-Rust/crates/core/src/parser/filter_chain.rs:57-62`).

### D3 — Escrita de saída

- **Prós:** `render_into_with_values` com `fmt::Write`, `SIZE_HINT` e `io::Write` dá previsibilidade e evita String intermediária (`_ref/Askama/askama/src/lib.rs:113-166`; `_ref/Askama/askama_derive/src/generator.rs:268-301`).
- **Contras:** `Display` perde a causa do erro ao mapear para `fmt::Error` (`_ref/Askama/askama_derive/src/integration.rs:52-63`).
- **Recomendação:** expor `render_into(&mut impl Write) -> Result<()>` como API primária; implementar `Display` só como conveniência e documentar a perda de detalhe, como faz Askama (`_ref/Askama/askama/src/lib.rs:99-113`).

### D4 — Escape

- **Prós:** escolha do escaper em compile time mais escape estático de literais eliminam decisões por renderização (`_ref/Askama/askama_derive/src/input.rs:91-113`; `_ref/Askama/askama_derive/src/generator.rs:484-486`; `_ref/Askama/askama_derive/src/generator/node.rs:1718-1723`).
- **Contras:** escaper por sufixo (`_ref/Tera/tera/src/tera.rs:176-182`) ou callback por nome (`_ref/MiniJinja/minijinja/src/environment.rs:487-492`) são flexíveis, mas só decidem em runtime.
- **Recomendação:** escaper por atributo/extensão resolvido no derive, com tipo `HtmlSafe` análogo para marcar valores seguros (`_ref/Askama/askama/src/filters/escape.rs:218-237`). **rejeitada:** escape implícito por callback registrado em runtime ou "escape é responsabilidade do autor" estilo Liquid (`_ref/Liquid-Rust/crates/lib/src/stdlib/filters/html.rs:20-63`).

### D5 — Strings literais

- **Prós:** `Writable::Lit` com `Cow::Borrowed` sobre a fonte evita alocação e ainda gera literal Rust escapado (`_ref/Askama/askama_derive/src/generator/node.rs:1750-1789`; ``_ref/Askama/askama_derive/src/generator/node.rs:1718-1723`).
- **Contras:** `do_escape` do Handlebars escapa uma `String` já materializada (`_ref/Handlebars-Rust/src/render.rs:829-835`); `write_value` do Tera precisa de buffer temporário para valores compostos (`_ref/Tera/tera/src/vm/interpreter.rs:903-913`).
- **Recomendação:** manter literais como fatias emprestadas até a emissão de tokens; nenhuma `String` crua no pipeline. **rejeitada:** acumular saída em `StringOutput` para depois escapar (`_ref/Handlebars-Rust/src/render.rs:615-629`).

### D6 — Variáveis e erros de nome

- **Prós:** `resolve_or_self` transforma nomes em `self.campo`, de modo que campo inexistente é erro do compilador (`_ref/Askama/askama_derive/src/generator.rs:773-775`; `_ref/Askama/askama_derive/src/generator/expr.rs:988-1002`).
- **Contras:** Tera e MiniJinja precisam de `RenderingError`/`undefined` para o mesmo caso (`_ref/Tera/tera/src/vm/interpreter.rs:350-357`; `_ref/MiniJinja/minijinja/src/error.rs:120-121`).
- **Recomendação:** exigir que toda variável seja campo do tipo ou `let` local; ausência é erro de compilação. **rejeitada:** `UndefinedBehavior::Lenient` por omissão (`_ref/MiniJinja/minijinja/src/environment.rs:494-501`).

### D7 — Herança e composição

- **Prós:** `Heritage::blocks` com vetor ordenado de definições resolve `super()` por índice em compile time (`_ref/Askama/askama_derive/src/heritage.rs:13-38`; `_ref/Askama/askama_derive/src/generator/node.rs:1361-1382`).
- **Contras:** Tera precisa de `block_lineage` e validação de blocos órfãos no carregamento (`_ref/Tera/tera/src/tera.rs:752-803`).
- **Recomendação:** adotar cadeia de ancestrais estática e resolução de macros por import no derive (`_ref/Askama/askama_derive/src/heritage.rs:194-210`; `_ref/Askama/askama_derive/src/generator/node.rs:765-798`), com erro para bloco recursivo.

### D8 — Macros e recursão

- **Prós:** Askama detecta recursão e emite funções Rust reais com parâmetros tipados e `caller` (`_ref/Askama/askama_derive/src/generator/helpers/macro_invocation.rs:500-526`; ``_ref/Askama/askama_derive/src/generator/helpers/macro_invocation.rs:531-624`).
- **Contras:** sem essa transformação, chamadas recursivas estouram a pilha ou exigem dispatch dinâmico como um helper do Handlebars (`_ref/Handlebars-Rust/src/helpers/mod.rs:79-145`).
- **Recomendação:** seguir o modelo de funções geradas para macros recursivas; macros não-recursivas permanecem inlined no corpo.

### D9 — Extensibilidade

- **Prós:** uma `PluginRegistry` de tags/filtros permite adicionar sintaxe sem recompilar (`_ref/Liquid-Rust/src/parser.rs:16-24`; `_ref/Liquid-Rust/crates/core/src/parser/registry.rs:19-34`); `register_helper` faz o mesmo no Handlebars (`_ref/Handlebars-Rust/src/registry.rs:511-514`).
- **Contras:** registry em runtime impede checagem de tipos no build e empurra falhas para `RenderError`/`Error` (`_ref/Handlebars-Rust/src/error.rs:16-43`; `_ref/Liquid-Rust/crates/core/src/error/error.rs:13-28`).
- **Recomendação:** extensões de template-auy devem ser funções Rust normais ligadas por um atributo análogo a `#[askama::filter_fn]` (`_ref/Askama/askama_macros/src/lib.rs:13-18`) e resolvidas pelo gerador. **rejeitada:** camada advisory de registry dinâmico.

### D10 — Whitespace e determinismo

- **Prós:** `Lit` separa `lws`/`val`/`rws` e o gerador controla `Preserve`/`Minimize`/`Suppress` de forma determinística (`_ref/Askama/askama_parser/src/node.rs:1120-1141`; `_ref/Askama/askama_derive/src/generator/node.rs:1750-1789`).
- **Contras:** regras de trim do Handlebars dependem de flags no parser e de estado na renderização (`_ref/Handlebars-Rust/src/template.rs:672-676`; `_ref/Handlebars-Rust/src/render.rs:57-67`); MiniJinja guarda whitespace na configuração de sintaxe do template (`_ref/MiniJinja/minijinja/src/template.rs:30-43`).
- **Recomendação:** decidir whitespace na AST, antes de gerar tokens, com saída canônica; nenhum ajuste de indentação durante a escrita.

## Limites

- Não verificado: implementação completa de `askama_derive/src/filter_fn.rs`, dos escapers concretos, dos helpers do Handlebars, dos filtros Liquid exceto `html.rs`, e de todos os testes/benchmarks dos cinco repositórios.
- Não verificado: custos numéricos de compilação/renderização — a tabela compara mecanismos observados no código, não medições.
- Não verificado: detalhes de contratos AIOA além da filosofia resumida no escopo da tarefa; nenhum arquivo de `../AIOA-thesis/` foi lido.
