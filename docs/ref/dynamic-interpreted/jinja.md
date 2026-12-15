# Jinja: de texto-fonte a código Python executável

## Fontes

- `Jinja` @ `5ef70112a1ff19c05324ff889dd30405b1002044` (`docs/ref/CORPUS.md`).
- Arquivos lidos integralmente ou em trechos: `_ref/Jinja/src/jinja2/lexer.py`,
  `_ref/Jinja/src/jinja2/parser.py`, `_ref/Jinja/src/jinja2/compiler.py`,
  `_ref/Jinja/src/jinja2/environment.py`, `_ref/Jinja/src/jinja2/exceptions.py`,
  `_ref/Jinja/src/jinja2/debug.py`, `_ref/Jinja/src/jinja2/utils.py`,
  `_ref/Jinja/src/jinja2/filters.py`, `_ref/Jinja/src/jinja2/runtime.py`.
- Nenhuma documentação externa foi usada como fonte de mecanismo; `docs/ref/CORPUS.md`
  apenas fixa o commit.

## Pipeline: source → tokens → AST → código Python

`Environment.compile` é o orquestrador: se recebe `str`, chama `_parse`, que devolve uma
árvore `nodes.Template`; em seguida `_generate` produz uma *string* de código Python e
`_compile` a transforma em `CodeType` com `compile(source, filename, "exec")`
(`_ref/Jinja/src/jinja2/environment.py:730-770`;
`_ref/Jinja/src/jinja2/environment.py:617-621`;
`_ref/Jinja/src/jinja2/environment.py:681-708`). Os três estágios são ganchos separados:
`_tokenize`, `_generate` e `_compile` podem ser sobrepostos por subclasses
(`_ref/Jinja/src/jinja2/environment.py:660-679`).

O gerador não interpreta a árvore: `generate` instancia `CodeGenerator`, faz `visit(node)`
e devolve `generator.stream.getvalue()` (`_ref/Jinja/src/jinja2/compiler.py:101-122`).
`Environment.from_string` transforma o código em `Template` via `from_code`
(`_ref/Jinja/src/jinja2/environment.py:1089-1108`). A renderização acontece em funções
geradas `root(context, missing=missing, environment=environment)`
(`_ref/Jinja/src/jinja2/compiler.py:867-872`), ou seja, o namespace do template é código
Python compilado, não um interpretador de nós.

Antes do parser, `_tokenize` aplica `preprocess` de todas as extensões e deixa que cada
extensão reescreva o `TokenStream` com `filter_stream`
(`_ref/Jinja/src/jinja2/environment.py:644-679`). Assim a extensão atua sobre texto ou
sobre tokens, não sobre o AST final.

## Lexer: regras, delimitadores e numeração de linha

Os tipos de token são internados e as regras de tag são compostas por regex sobre os
delimitadores configuráveis do ambiente; operadores são mapeados para tipos nomeados
(`add`, `pipe`, `block_begin`, `variable_end`, …)
(`_ref/Jinja/src/jinja2/lexer.py:62-143`). `Lexer.__init__` monta os estados `root`,
`comment`, `block` e `variable`, e registra `trim_blocks`/`lstrip_blocks` como parte das
próprias regex — o `-` ou `+` após o delimitador é capturado na regra
(`_ref/Jinja/src/jinja2/lexer.py:479-568`).

`tokeniter` mantém `lineno`, `pos` e uma pilha de estados; a cada match, soma
`data.count("\n")` ao número da linha e trata o sinal de *strip* contando as quebras
removidas (`_ref/Jinja/src/jinja2/lexer.py:669-784`). Um `balancing_stack` impede que
`}}` ou `%}` dentro de expressões com colchetes abertos encerrem a tag
(`_ref/Jinja/src/jinja2/lexer.py:790-812`). Se nenhuma regex casa, o lexer falha com
`TemplateSyntaxError(f"unexpected char ...", lineno, name, filename)`
(`_ref/Jinja/src/jinja2/lexer.py:858-868`). `TokenStream.expect` também produz
`TemplateSyntaxError` com `self.current.lineno`
(`_ref/Jinja/src/jinja2/lexer.py:403-425`).

`wrap` converte literais: normaliza newlines em dados, valida identificadores com
`str.isidentifier()`, decodifica strings e converte inteiros/floats
(`_ref/Jinja/src/jinja2/lexer.py:604-667`). O token, portanto, já carrega valor tipado e
linha antes do parser.

## Parser: AST, herança, macros e filtros

`Parser.__init__` guarda o `TokenStream` e registra `extension.tags → extension.parse` em
um dicionário (`_ref/Jinja/src/jinja2/parser.py:53-74`). `parse_statement` despacha
palavras-chave para `parse_<tag>`, trata `call`/`filter` como casos especiais e delega
tags desconhecidas às extensões; falha com `fail_unknown_tag`
(`_ref/Jinja/src/jinja2/parser.py:163-190`). `parse_statements` consome o `block_end`,
chama `subparse` e verifica fim prematuro com `fail_eof`
(`_ref/Jinja/src/jinja2/parser.py:192-219`).

`subparse` é o construtor do corpo: `data` vira `nodes.TemplateData` agrupado em
`nodes.Output`, `{{...}}` vira expressão via `parse_tuple`, `{%...%}` vira statement;
o método mantém `_end_token_stack` para diagnóstico de aninhamento
(`_ref/Jinja/src/jinja2/parser.py:990-1035`). `parse()` coroa com `nodes.Template` e
`set_environment` (`_ref/Jinja/src/jinja2/parser.py:1037-1041`).

Os nós estruturais:

- **Herança**: `parse_extends` produz `nodes.Extends` com a expressão do pai
  (`_ref/Jinja/src/jinja2/parser.py:324-327`); `parse_block` produz `nodes.Block`, aceita
  `scoped`/`required` e rejeita nomes com hífen (`_ref/Jinja/src/jinja2/parser.py:292-322`).
  `include`/`import`/`from` registram
  `with_context`, `ignore_missing` e proíbem nomes iniciados com `_` via
  `TemplateAssertionError` (`_ref/Jinja/src/jinja2/parser.py:341-400`).
- **Macros**: `parse_signature` monta argumentos e defaults e falha em
  `non-default argument follows default argument`
  (`_ref/Jinja/src/jinja2/parser.py:402-416`); `parse_macro` e `parse_call_block`
  constroem `nodes.Macro`/`nodes.CallBlock` com corpo via `parse_statements`
  (`_ref/Jinja/src/jinja2/parser.py:418-444`).
- **Filtros**: `parse_filter` consome `|`, nomes pontuados e argumentos de chamada,
  gerando `nodes.Filter` com `lineno` do token
  (`_ref/Jinja/src/jinja2/parser.py:929-950`); `parse_test` gera `nodes.Test` e veta
  encadeamento de `is` (`_ref/Jinja/src/jinja2/parser.py:952-988`).
- **Autoescape por escopo**: `parse_autoescape` gera
  `nodes.ScopedEvalContextModifier(Keyword("autoescape", expr))` dentro de um
  `nodes.Scope` (`_ref/Jinja/src/jinja2/parser.py:286-290`).

Todo erro do parser passa por `fail`, que usa `self.stream.current.lineno` quando o
chamador não fornece linha e constrói `TemplateSyntaxError(msg, lineno, name, filename)`
(`_ref/Jinja/src/jinja2/parser.py:76-88`). `_fail_ut_eof` ainda recupera a pilha de tags e
o conjunto de tokens esperados para mensagens como "You probably made a nesting mistake"
(`_ref/Jinja/src/jinja2/parser.py:90-146`).

## Compiler: geração de Python

`visit_Template` emite os imports de runtime, detecta `Extends`, cataloga blocos (falhando
em `block ... defined twice`), resolve aliases de import, gera `name` e a função `root`,
e só depois emite uma função por bloco (`block_<name>`) e o mapa `blocks`
(`_ref/Jinja/src/jinja2/compiler.py:825-943`). `debug_info` é serializado como pares
`template_line=code_line` (`_ref/Jinja/src/jinja2/compiler.py:942-943`).

Herança é código gerado: `visit_Extends` recusa `extends` fora do top level com
`fail(..., node.lineno)`, chama `environment.get_template(...)`, copia os blocos do pai
para `context.blocks` com `setdefault` e, sabendo que o extends é conhecido, interrompe a
geração com `CompilerExit`
(`_ref/Jinja/src/jinja2/compiler.py:994-1034`). `visit_Block` emite
`yield from context.blocks['nome'][0]\(context)` e, para blocos `required`, gera
`TemplateRuntimeError` em tempo de execução se não houver substituto
(`_ref/Jinja/src/jinja2/compiler.py:945-992`). O pai é chamado no fim do root com
`yield from parent_template.root_render_func(context)`
(`_ref/Jinja/src/jinja2/compiler.py:890-908`).

Macros viram funções Python aninhadas: `macro_body` analisa `caller`/`kwargs`/`varargs`,
emite a assinatura, preenche defaults com `undefined("parameter ... was not provided")`
e devolve o buffer com `force_unescaped=True`
(`_ref/Jinja/src/jinja2/compiler.py:610-691`); `macro_def` encapsula a função em
`Macro(environment, macro, nome, args, ..., context.eval_ctx.autoescape)`
(`_ref/Jinja/src/jinja2/compiler.py:693-703`).

Filtros e testes são *resolvidos na compilação* quando possíveis: `pull_dependencies`
descobre os nomes e gera uma atribuição `environment.filters['nome']` dentro de `try`, com
`except KeyError` que produz `TemplateRuntimeError` se a dependência só for avaliada em
caminho não executado (`_ref/Jinja/src/jinja2/compiler.py:534-578`). No corpo,
`_filter_test_common` chama `self.fail(f"No filter named {name!r}.", node.lineno)` quando
o filtro não existe e o frame não é *soft* (`_ref/Jinja/src/jinja2/compiler.py:1789-1828`).
O registro em si é um dicionário de funções Python em `FILTERS`
(`_ref/Jinja/src/jinja2/filters.py:1812-1835`).

## Autoescape: fronteira estática e dinâmica

Na geração de saída, `_output_child_pre` escolhe três possíveis envelopes —
`(escape if context.eval_ctx.autoescape else str)(`, `escape(` ou `str(` — conforme o
`EvalContext` seja volátil, fixo com autoescape ou fixo sem autoescape
(`_ref/Jinja/src/jinja2/compiler.py:1470-1495`). Dados literais de template não passam
por `finalize` (`_ref/Jinja/src/jinja2/compiler.py:1442-1468`). A decisão de escape
pode, portanto, ser moldada em compilação, mas permanece uma pergunta de runtime quando
`autoescape` é uma função do nome do template.

`select_autoescape` implementa essa política por sufixo de nome (`.html`, `.htm`, `.xml`,
case-insensitive), com `default_for_string` e `default`
(`_ref/Jinja/src/jinja2/utils.py:581-634`). O filtro `e`/`escape` é `markupsafe.escape`
registrado diretamente, e `forceescape` chama `__html__` antes de escapar
(`_ref/Jinja/src/jinja2/filters.py:1812-1835`;
`_ref/Jinja/src/jinja2/filters.py:139-145`).

A sutileza está em macros: `Macro.__call__` decide o autoescape pelo `EvalContext` *de
chamada*, não pelo da definição, e só cai no flag compilado quando nenhum contexto é
passado; `_invoke` envolve o resultado em `Markup` se autoescape estiver ativo
(`_ref/Jinja/src/jinja2/runtime.py:694-717`;
`_ref/Jinja/src/jinja2/runtime.py:780-789`). Isto é uma decisão semântica de runtime, não
uma propriedade sintática do artefato.

## Exceções e correspondentidade de linha

A hierarquia separa falha de compilação de falha de execução: `TemplateSyntaxError` e
`TemplateAssertionError` carregam `lineno`, `name`, `filename` e `source`
(`_ref/Jinja/src/jinja2/exceptions.py:88-106`;
`_ref/Jinja/src/jinja2/exceptions.py:139-145`); `TemplateRuntimeError`, `UndefinedError`,
`SecurityError` e `FilterArgumentError` são erros de runtime
(`_ref/Jinja/src/jinja2/exceptions.py:147-166`). `TemplateSyntaxError.__str__` produz
`line N`, o nome do arquivo e a própria linha do fonte quando `source` está disponível
(`_ref/Jinja/src/jinja2/exceptions.py:108-129`).

Como o código gerado não tem as mesmas linhas do template, `rewrite_traceback_stack`
troca frames de código gerado por frames falsos apontando para o template, usando
`get_corresponding_lineno(tb.tb_lineno)`; para `TemplateSyntaxError`, marca
`translated=True` e anexa o source (`_ref/Jinja/src/jinja2/debug.py:14-73`;
`_ref/Jinja/src/jinja2/environment.py:1476-1502`). `Environment.handle_exception` é o
único ponto que dispara essa reescrita (`_ref/Jinja/src/jinja2/environment.py:935-941`).

## Trecho literal (13 linhas)

`_ref/Jinja/src/jinja2/environment.py:758-770`:

```python
        source_hint = None
        try:
            if isinstance(source, str):
                source_hint = source
                source = self._parse(source, name, filename)
            source = self._generate(source, name, filename, defer_init=defer_init)
            if raw:
                return source
            if filename is None:
                filename = "<template>"
            return self._compile(source, filename)
        except TemplateSyntaxError:
            self.handle_exception(source=source_hint)
```

## Limites

- `não verificado`: implementação de `Extensão` concreta (`ext.py`), sandbox (`sandbox.py`),
  loaders (`loaders.py`), otimizador (`optimizer.py`) e visitor de rastreamento de
  identificadores (`idtracking.py`); as afirmações sobre extensões limitam-se ao contrato
  `tags`/`parse`/`preprocess`/`filter_stream` visível em `environment.py` e `parser.py`.
- `não verificado`: código real emitido por `generate` para um template específico — a
  descrição das funções geradas vem das chamadas de `writeline`/`write` no compiler, não
  de um artefato de saíta inspecionado.
- `não verificado`: `docs/` do Jinja, CHANGES, benchmark e testes; nenhum comportamento
  foi executado.
- `não verificado`: `markupsafe` (dependência externa) e o módulo `ast` do Python;
  `escape` é citado apenas pelo nome e pelo uso no compiler/filters.
