# Nunjucks e Liquid: parsing, extensões, tags, filtros, whitespace e escape

## Fontes

- `Nunjucks` @ `a3e90a92a1e38217bd9631f4cf60b010780d41a7` (`docs/ref/CORPUS.md`).
- `Liquid` @ `3710c29d2c8b163fa4802b72b3c6425ff61c04d6` (`docs/ref/CORPUS.md`).
- Arquivos lidos: de Nunjucks, `nunjucks/src/{lexer,parser,compiler,runtime,environment,lib,filters,precompile}.js`;
  de Liquid, `lib/liquid/{lexer,tokenizer,parser,expression,variable,block_body,template,context,environment,errors,standardfilters}.rb`.

## Nunjucks

### Parser e geração

`Tokenizer.nextToken` alterna entre modo texto e modo código (`in_code`); delimitadores,
tipos de token e `lineno`/`colno` são definidos no mesmo módulo
(`_ref/Nunjucks/nunjucks/src/lexer.js:5-50`). No modo código, strings, whitespace e os
fechamentos `{%}`/`%}` e `{{`/`}}` são reconhecidos; no modo texto, o lexer procura os
delimitadores de início e trata comentários
(`_ref/Nunjucks/nunjucks/src/lexer.js:78-124`;
`_ref/Nunjucks/nunjucks/src/lexer.js:248-328`). Erros de comentário são
`throw new Error('unexpected end of comment')` / `'expected end of comment, got end of file'`
(`_ref/Nunjucks/nunjucks/src/lexer.js:307-323`).

`Parser` lê tokens com `nextToken(withWhitespace)` e faz *peek* em um slot único
(`_ref/Nunjucks/nunjucks/src/parser.js:8-52`). `error` incrementa `lineno` e `colno` antes
de construir `lib.TemplateError`; `fail` faz `throw`
(`_ref/Nunjucks/nunjucks/src/parser.js:54-71`). `expect` falha com
`'expected ' + type + ', got ' + tok.type`
(`_ref/Nunjucks/nunjucks/src/parser.js:82-90`).

`parseStatement` é o despacho de tags: `raw`, `verbatim`, `if`/`ifAsync`, `for`/
`asyncEach`/`asyncAll`, `block`, `extends`, `include`, `set`, `macro`, `call`, `import`,
`from`, `filter`, `switch`, e, no `default`, itera `this.extensions` procurando `ext.tags`;
senão `fail('unknown block tag: ...')`
(`_ref/Nunjucks/nunjucks/src/parser.js:595-653`). `parseRaw` usa regex explícita e
contador `rawLevel` para o aninhamento de `raw`/`endraw`
(`_ref/Nunjucks/nunjucks/src/parser.js:655-698`).

O compiler emite JavaScript, não executa a AST: `compileOutput` escreve
`buffer += runtime.suppressValue(..., env.opts.autoescape)` para expressões e
`buffer += literal` para `TemplateData`, "never autoescaped ... for optimization"
(`_ref/Nunjucks/nunjucks/src/compiler.js:1094-1117`). `_emitFuncBegin` abre
`function root(env, context, frame, runtime, cb)` com `lineno`/`colno` locais, e
`_emitFuncEnd` envolve a chamada em `try/catch` que entrega
`cb(runtime.handleError(e, lineno, colno))`
(`_ref/Nunjucks/nunjucks/src/compiler.js:70-89`). `compileRoot` gera o root, uma função
`b_<name>` por bloco, rejeita bloco duplicado com `throw new Error`, e monta o objeto de
props (`_ref/Nunjucks/nunjucks/src/compiler.js:1119-1166`).

`Environment.addExtension`, `addFilter`, `addTest` e `getFilter` são registros
mutáveis em dicionários; filtro desconhecido falha em runtime com
`'filter not found: ' + name` (`_ref/Nunjucks/nunjucks/src/environment.js:120-177`).
`Template._compile` chama `compiler.compile(tmplStr, asyncFilters, extensionsList, path, opts)`
e cria a função com `new Function(source)`
(`_ref/Nunjucks/nunjucks/src/environment.js:553-572`). `precompile` oferece o caminho
AOT: escreve o mesmo código gerado em arquivos/wrapper para o runtime consumir sem
compilar no cliente (`_ref/Nunjucks/nunjucks/src/precompile.js:17-26`;
`_ref/Nunjucks/nunjucks/src/precompile.js:106-120`).

### Whitespace e escape

`trimBlocks` remove a newline após o `block_end` dentro do lexer
(`_ref/Nunjucks/nunjucks/src/lexer.js:96-122`); `lstripBlocks` remove whitespace no
início da linha antes de um `{%`, inclusive colapsando o token quando ele fica vazio
(`_ref/Nunjucks/nunjucks/src/lexer.js:286-304`). No parser, o sufixo `-` em `block_end`
ou `variable_end` ativa `dropLeadingWhitespace`
(`_ref/Nunjucks/nunjucks/src/parser.js:105-146`).

`SafeString` é uma subclasse de `String` cujo `valueOf`/`toString` devolvem o valor cru;
o comentário diz que o escape "happens magically ... only on primitive string objects"
(`_ref/Nunjucks/nunjucks/src/runtime.js:156-180`). `markSafe` transforma strings e
embrulha funções cujo retorno seja string; `suppressValue` escapa com `lib.escape` quando
`autoescape` e o valor não é `SafeString`
(`_ref/Nunjucks/nunjucks/src/runtime.js:182-217`). `copySafeness` propaga a marca
(`_ref/Nunjucks/nunjucks/src/runtime.js:182-187`). O filtro `escape` marcifica o
resultado de `lib.escape`, e `safe` é o análogo
(`_ref/Nunjucks/nunjucks/src/filters.js:133-145`;
`_ref/Nunjucks/nunjucks/src/filters.js:648`).

Erro com localização: `lib.TemplateError` guarda `lineno`/`colno`, e seu `Update(path)`
produz mensagens do tipo `(path) [Line N, Column M]`, apenas na primeira atualização
(`_ref/Nunjucks/nunjucks/src/lib.js:48-73`). `handleError` converte qualquer erro sem
`lineno` em `TemplateError(error, lineno, colno)`
(`_ref/Nunjucks/nunjucks/src/runtime.js:259-265`).

## Liquid

### Tokenizer, lexer e parser

Liquid separa *tokenização estrutural* de *lexagem de expressões*. `Tokenizer` quebra o
fonte em texto, tags `{% ... %}` e variáveis `{{ ... }}` com `StringScanner`, mantendo
`line_number` e avançando-o por `token.count("\n")`
(`_ref/Liquid/lib/liquid/tokenizer.rb:17-51`;
`_ref/Liquid/lib/liquid/tokenizer.rb:74-108`). `next_tag_token` procura `%}`;
`next_variable_token` lida com `}}` e com a transição para tag
(`_ref/Liquid/lib/liquid/tokenizer.rb:110-155`).

`Lexer.tokenize` consome espaços e produz tokens de expressão a partir de tabelas de
*jump* por byte: identificadores, números, strings, operadores de comparação de um e dois
caracteres, e símbolos especiais (`|`, `.`, `:`, `,`, `[`, `]`, `(`, `)`, `?`, `-`)
(`_ref/Liquid/lib/liquid/lexer.rb:5-99`;
`_ref/Liquid/lib/liquid/lexer.rb:103-160`). `contains` é reclassificado como comparison
quando não precede um ponto (`_ref/Liquid/lib/liquid/lexer.rb:150-156`). Falhas usam
`raise_syntax_error`, que faz `raise SyntaxError, "Unexpected character #{ss.getch}"`
(`_ref/Liquid/lib/liquid/lexer.rb:172-176`).

`Parser` é um cursor sobre `@tokens`: `consume(type)` falha com
`"Expected #{type} but found ..."`, `consume?`, `id?` e `look` são não-destrutivos
(`_ref/Liquid/lib/liquid/parser.rb:5-48`). `expression` reconhece `:id`, `:string`,
`:number`, `:open_square` e intervalos `(:a..:b)`; `variable_lookups` acumula `.` e `[...]`
(`_ref/Liquid/lib/liquid/parser.rb:50-104`). `Expression.parse` resolve literais
(`nil`, `true`, `false`, `empty`, `blank`) e números antes de cair em `VariableLookup`
(`_ref/Liquid/lib/liquid/expression.rb:7-19`;
`_ref/Liquid/lib/liquid/expression.rb:37-74`).

`Template#parse` cria o `tokenizer` e guarda `@root = Document.parse(tokenizer, parse_context)`
(`_ref/Liquid/lib/liquid/template.rb:96-109`). O cabeçalho da classe descreve o modelo como
"two step process": compilar com checagem extensiva de erro, depois render o template
compilado cacheado (`_ref/Liquid/lib/liquid/template.rb:4-10`). Tags são classes
registradas: `Environment#register_tag` e `#register_filter` populam tabelas mutáveis e
`tag_for_name` as consulta (`_ref/Liquid/lib/liquid/environment.rb:88-104`;
`_ref/Liquid/lib/liquid/environment.rb:144-150`). A taxa de erro é configurável em
`:lax`, `:warn`, `:strict`, `:strict2`
(`_ref/Liquid/lib/liquid/template.rb:23-32`).

### Whitespace, filtros e escape

`BlockBody#whitespace_handler` implementa o controle: `{{-`/`{%-` (terceiro byte `WhitespaceControl`)
faz `rstrip!` no token de texto anterior, `-}}`/`-%}` (terceiro último byte) liga
`parse_context.trim_whitespace`, que no próximo texto aplica `lstrip!`
(`_ref/Liquid/lib/liquid/block_body.rb:127-169`;
`_ref/Liquid/lib/liquid/block_body.rb:176-188`). O parser também incrementa
`parse_context.line_number` pelas quebras dentro da tag, importante para `{% liquid %}`
multilinha (`_ref/Liquid/lib/liquid/block_body.rb:139-147`).

Filtros são expressões avaliadas em sequência: `Variable#render` faz
`obj = context.evaluate(@name)` e para cada par `(filter_name, args)` chama
`context.invoke(filter_name, obj, *args)`, terminando com `apply_global_filter`
(`_ref/Liquid/lib/liquid/variable.rb:100-109`). `Context#invoke` delega ao *strainer*
(`_ref/Liquid/lib/liquid/context.rb:104-106`). A saída é escrita por
`render_obj_to_output`, que usa `Liquid::Utils.to_s` — nenhum escape é implícito
(`_ref/Liquid/lib/liquid/variable.rb:111-128`). O escape é um filtro explícito:
`escape` usa `CGI.escapeHTML`, `escape_once` usa regex que preserva entidades já escapadas
(`_ref/Liquid/lib/liquid/standardfilters.rb:100-121`).

Erros carregam `line_number`, `template_name` e `markup_context`; `message_prefix`
gera `"Liquid syntax error (template line N): "` ou `"Liquid error ..."`
(`_ref/Liquid/lib/liquid/errors.rb:4-41`). `Context#handle_error` converte exceções
não-Liquid em `internal_error` e delega ao `exception_renderer` configurável
(`_ref/Liquid/lib/liquid/context.rb:96-102`).

## Trecho literal (12 linhas)

`_ref/Nunjucks/nunjucks/src/compiler.js:1094-1105` (recorte exato):

```javascript
  compileOutput(node, frame) {
    const children = node.children;
    children.forEach(child => {
      // TemplateData is a special case because it is never
      // autoescaped, so simply output it for optimization
      if (child instanceof nodes.TemplateData) {
        if (child.value) {
          this._emit(`${this.buffer} += `);
          this.compileLiteral(child, frame);
          this._emitLine(';');
        }
```

## Limites

- `não verificado`: módulos de grammática/parser do Handlebars e demais backends; este
  arquivo cobre só Nunjucks e Liquid.
- `não verificado`: conteúdo de `nunjucks/src/nodes.js`, `transformer.js`, loaders e
  tests; as afirmações sobre nodos vêm do uso em `parser.js`/`compiler.js`.
- `não verificado`: implementação de `Liquid::Document`, `FullToken`, `WhitespaceControl`
  e `Liquid::Utils.to_s`; apenas os pontos de chamada e os comentários dos arquivos lidos
  são citados.
- `não verificado`: execução de qualquer template, benchmarks e documentação de usuário.
  `docs/ref/CORPUS.md` foi lido somente para fixar commits.
