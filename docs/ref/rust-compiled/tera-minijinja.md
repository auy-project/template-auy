# Tera e MiniJinja: compilação em runtime, bytecode e cache

## Fontes

- `_ref/Tera`, commit `4ad3cd3f078e73f091dedd0272539e6497a89059` (2026-11-26). Foram lidos: `tera/src/tera.rs`, `tera/src/template.rs`, `tera/src/errors.rs`, `tera/src/parsing/{lexer,parser,ast,compiler,instructions}.rs`, `tera/src/vm/{interpreter,state}.rs`.
- `_ref/MiniJinja`, commit `f42734b6e4458aa3bfc8c7b8a05ea4eb84f474db` (2026-12-12). Foram lidos: `minijinja/src/{environment,template,error,loader}.rs`, `minijinja/src/compiler/{ast,codegen,instructions}.rs`, `minijinja/src/vm/mod.rs`.

## 1. Parser e AST

Tera usa um lexer manual cuja tokenização é explicitamente inspirada no MiniJinja (`_ref/Tera/tera/src/parsing/lexer.rs:7-13`); ele percorre o texto procurando os delimitadores de variável, bloco e comentário (`_ref/Tera/tera/src/parsing/lexer.rs:42-60`). O parser é Pratt, com limites fixos de recursão (40), complexidade de expressão (256), dimensão de array (2) e colchetes aninhados (4) (`_ref/Tera/tera/src/parsing/parser.rs:20-27`; ``_ref/Tera/tera/src/parsing/parser.rs:29-60`). A AST de alto nível contém `Content`, `Expression`, `Set`, `BlockSet`, `Include`, `Block`, `ForLoop`, `Break`, `Continue`, `If` e `FilterSection` (`_ref/Tera/tera/src/parsing/ast.rs:916-929`).

MiniJinja possui parser próprio em `compiler/parser.rs` e uma AST com `Stmt::Template`, `EmitExpr`, `EmitRaw`, `ForLoop`, `IfCond`, `WithBlock`, `Set`, `AutoEscape`, `FilterBlock`, e, sob features, `Block`, `Import`, `Extends`, `Include`, `Macro` e `CallBlock` (`_ref/MiniJinja/minijinja/src/compiler/ast.rs:50-85`). A diferença estrutural em relação a Askama é que aqui a AST não é consumida por um proc-macro: ela é compilada para instruções na memória.

## 2. Bytecode / IR

Tera descreve seu compilador literalmente como `//! AST -> bytecode` (`_ref/Tera/tera/src/parsing/compiler.rs:1`). `Instruction` é uma enum com `LoadConst`, `LoadName`, `LoadAttr`, `WriteText`, `WriteTop`, `Include`, `ApplyFilter`, `RunTest`, `RenderBlock`, saltos (`Jump`, `PopJumpIfFalse`, …), `Capture` e `StartIterate`/`Iterate` (`_ref/Tera/tera/src/parsing/instructions.rs:8-91`). Trecho literal de 9 linhas (`_ref/Tera/tera/src/parsing/compiler.rs:475-483`):

```rust
    pub fn compile_node(&mut self, node: Node) {
        match node {
            Node::Content(text) => {
                self.chunk.add(Instruction::WriteText(text), None);
            }
            Node::Expression(expr) => {
                self.compile_expr(expr);
                self.chunk.add(Instruction::WriteTop, None);
            }
```

O compilador também coleta chamadas de filtros, testes, funções, componentes e includes com seus spans para validação posterior e roda `chunk.optimize()` (`_ref/Tera/tera/src/parsing/compiler.rs:23-40`; `_ref/Tera/tera/src/template.rs:66-88`). O interpretador percorre as instruções com um `ip` e uma pilha de valores (`_ref/Tera/tera/src/vm/interpreter.rs:54-59`), escrevendo `WriteText` diretamente e `WriteTop` após checar `is_undefined` (`_ref/Tera/tera/src/vm/interpreter.rs:343-359`). Para herança, o interpretador escolhe o chunk do primeiro template pai, não o do filho (`_ref/Tera/tera/src/vm/interpreter.rs:1061-1075`); a linhagem de blocos é montada em `finalize_templates` com `super` resolvido de trás para frente (`_ref/Tera/tera/src/tera.rs:774-803`).

MiniJinja segue o mesmo desenho: `CompiledTemplate` guarda `Instructions`, um mapa de instruções por bloco, `buffer_size_hint`, config de sintaxe e o autoescape inicial (`_ref/MiniJinja/minijinja/src/template.rs:437-449`). `CompiledTemplate::new` chama `parse`, entrega a AST ao `CodeGenerator` e guarda o resultado (`_ref/MiniJinja/minijinja/src/template.rs:463-489`). O gerador emite `EmitRaw` para texto e `Emit` para expressões — com casos especiais para `super`, `loop`, blocos e chamadas (`_ref/MiniJinja/minijinja/src/compiler/codegen.rs:320-336`; ``_ref/MiniJinja/minijinja/src/compiler/codegen.rs:624-653`). A VM executa `EmitRaw` com `write_str` e `Emit` com `write_escaped` (ou um formatador customizado) (`_ref/MiniJinja/minijinja/src/vm/mod.rs:469-502`). Em ambos os motores, o custo de compilação é pago ao adicionar/carregar um template, não ao compilar o binário da aplicação.

## 3. Cache e recarga

Tera guarda `templates: HashMap<String, Template>` e configurações no próprio `Tera` (`_ref/Tera/tera/src/tera.rs:66-87`). `add_raw_templates` insere todos os templates e chama `finalize_templates`; em caso de erro, desfaz as inserções em ordem reversa (`_ref/Tera/tera/src/tera.rs:860-895`). `load_from_glob` e `full_reload` permitem recarregar o conjunto quando se usa glob (`_ref/Tera/tera/src/tera.rs:95-118`; ``_ref/Tera/tera/src/tera.rs:166-173`). `render_str` cria um `Template` novo a cada chamada e proíbe `extends` (`_ref/Tera/tera/src/tera.rs:1233-1247`), enquanto `Tera::one_off` cria um `Tera` descartável (`_ref/Tera/tera/src/tera.rs:1281-1284`).

MiniJinja separa cache de loader: `insert_cow` compila imediatamente templates emprestados e guarda `Arc<CompiledTemplate>`; templates owns são gerenciados por `OwnedTemplates` (`_ref/MiniJinja/minijinja/src/loader.rs:286-313`). `get` consulta o cache, usa o template existente se `auto_reload` estiver desligado ou se `is_uptodate()`, e só então chama o loader e compila (`_ref/MiniJinja/minijinja/src/loader.rs:325-357`). `set_loader` e `set_auto_reload` controlam esse comportamento (`_ref/MiniJinja/minijinja/src/environment.rs:195-207`; `_ref/MiniJinja/minijinja/src/loader.rs:360-366`). `Environment` mantém `filters`, `tests` e `globals` em `Arc<BTreeMap<…>>`, o que permite clonar o ambiente barato (`_ref/MiniJinja/minijinja/src/environment.rs:68-84`).

## 4. Erros

Tera unifica sintaxe e renderização em `ErrorKind`: `SyntaxError`, `RenderingError`, `CircularExtend`, `CircularInclude`, `MissingParent`, `TemplateNotFound`, `ComponentNotFound`, `InvalidArgument`, `MissingArgument`, `OutOfRangeArgument`, `Io`, `Utf8Conversion` (`_ref/Tera/tera/src/errors.rs:87-149`). Erros de renderização carregam `ReportError` com nome, fonte e span (`_ref/Tera/tera/src/vm/interpreter.rs:968-972`). Referências a filtros/testes/funções/components/include desconhecidos e blocos sem ancestral são detectados em `finalize_templates`, isto é, no carregamento, mas ainda em runtime do processo — não na compilação da aplicação (`_ref/Tera/tera/src/tera.rs:591-640`; ``_ref/Tera/tera/src/tera.rs:737-810`).

MiniJinja usa `ErrorKind` com `SyntaxError`, `TemplateNotFound`, `UnknownFilter`, `UnknownTest`, `UnknownFunction`, `UndefinedError`, `BadInclude`, `EvalBlock`, `WriteFailure`, `OutOfFuel` etc. (`_ref/MiniJinja/minijinja/src/error.rs:92-143`). A diferença de filosofia aparece em `UndefinedBehavior`: o padrão é `Lenient` (`_ref/MiniJinja/minijinja/src/environment.rs:494-501`), e a VM só falha em `Emit` quando `strict_undefined` está ativo (`_ref/MiniJinja/minijinja/src/vm/mod.rs:493-499`). Tera, ao contrário, transforma `undefined` em `RenderingError` ao escrever `WriteTop` (`_ref/Tera/tera/src/vm/interpreter.rs:350-357`).

## 5. Escape e extensões

Tera decide autoescape pelo sufixo do nome (`_ref/Tera/tera/src/tera.rs:176-182`), com `autoescape_on`, `set_escape_fn` e `reset_escape_fn` (`_ref/Tera/tera/src/tera.rs:202-208`; ``_ref/Tera/tera/src/tera.rs:286-293`). `write_value` não escapa valores `safe` ou quando autoescape está desligado; para strings chama `escape_fn` diretamente e para valores compostos formata num buffer e escapa o resultado (`_ref/Tera/tera/src/vm/interpreter.rs:884-915`). Extensões são closures tipadas registradas por `register_filter`, `register_test` e `register_function` (`_ref/Tera/tera/src/tera.rs:306-348`).

MiniJinja usa callback por nome de template (`set_auto_escape_callback`, `_ref/MiniJinja/minijinja/src/environment.rs:487-492`), e registradores `add_filter`, `add_test`, `add_function`, `add_global` (`_ref/MiniJinja/minijinja/src/environment.rs:733-788`). Como em Tera, o escape acontece na escrita (`write_escaped` em `Emit`), não no parser; a diferença é que um formatador customizado substitui essa etapa inteira (`_ref/MiniJinja/minijinja/src/vm/mod.rs:493-502`).

## Limites

- Não verificado: o corpo de `minijinja/src/compiler/parser.rs`, de `minijinja/src/compiler/lexer.rs` e de `tera/src/parsing/parser.rs` além dos limites e da tabela de precedência citados.
- Não verificado: implementação de `Value`, `Value::safe`, `UndefinedBehavior` em detalhe, os filtros/funções concretos de Tera e os testes de snapshot em `tera/src/snapshot_tests/`.
- Não verificado: comportamento de `tera-contrib`, `minijinja-contrib`, CLIs, benchmarks e recursos `fuel`/`debug` além das assinaturas citadas.
