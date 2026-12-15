# Mustache como spec lógica; Handlebars como helpermodel em JavaScript

## Fontes

- `Mustache` @ `b015f866942a6eb45ce4d34009f2ba6ff16ce4c1` (`docs/ref/CORPUS.md`).
- `Handlebars` @ `13a7a679910d2adbfe7f6fad61ce8f98426b0378` (`docs/ref/CORPUS.md`).
- Arquivos lidos: de Mustache, `lib/mustache/{parser,generator,template,context,utils}.rb`
  e `lib/mustache.rb`; de Handlebars, `lib/handlebars/{base,runtime,utils,safe-string}.js`,
  `lib/handlebars/compiler/{compiler,javascript-compiler,ast}.js`,
  `lib/handlebars/helpers/{if,each}.js`, `lib/handlebars/decorators/inline.js`,
  `lib/handlebars.js` e `package.json`.

## Mustache: uma spec lógica, sem expressões

### Sintaxe como contrato de símbolos

O parser converte o template em uma sequência de tokens e expressões; seu próprio
comentário mostra `[:multi, [:static, "Hi "], [:mustache, :etag, "thing"], [:static, "!\n"]]`
(`_ref/Mustache/lib/mustache/parser.rb:4-24`). O conjunto de sigils é fixo:
`#`, `^`, `/`, `=`, `!`, `<`, `>`, `&`, `{`
(`_ref/Mustache/lib/mustache/parser.rb:47-52`). Tags que ocupam a linha inteira
(`#`, `^`, `/`, `<`, `>`, `=`, `!`) têm a newline seguinte removida — a regra
`SKIP_WHITESPACE`, aplicada em `scan_tags`
(`_ref/Mustache/lib/mustache/parser.rb:75-78`;
`_ref/Mustache/lib/mustache/parser.rb:214-223`). `ALLOWED_CONTENT` restringe nomes a
`(\w|[?!\/.@-])*`, com exceção explícita para comentário e mudança de delimitadores
(`_ref/Mustache/lib/mustache/parser.rb:80-85`). Não há operadores, precedência, filtros
com argumentos nem chamadas: a única "expressão" é `fetch` com pontos
(`_ref/Mustache/lib/mustache/parser.rb:198`).

`scan_tags` captura `padding`, registra a posição de início de seção em `@sections` e
fecha com `find_closing_tag`, que falha com `error "Unclosed tag"`
(`_ref/Mustache/lib/mustache/parser.rb:163-165`;
`_ref/Mustache/lib/mustache/parser.rb:168-230`). `SyntaxError.new(message, position)`
constrói uma mensagem com `Line N`, a linha recortada e um `^` na coluna
(`_ref/Mustache/lib/mustache/parser.rb:26-44`). `Parser.add_type` é um ponto de extensão
do próprio parser, mas ele apenas adiciona sigils ao conjunto
(`_ref/Mustache/lib/mustache/parser.rb:54-73`).

### Compilação e escape

`Template#render` compila uma vez e substitui o próprio método com `instance_eval`:
`compiled = "def render(ctx) #{compile} end"`; a partir daí as chamadas pulam a compilação
(`_ref/Mustache/lib/mustache/template.rb:27-45`). `compile` chama
`Generator.new(@options).compile(tokens(src))`
(`_ref/Mustache/lib/mustache/template.rb:47-60`). O gerador traduz `:multi`, `:static` e
`:mustache` para uma string interpolável Ruby (`_ref/Mustache/lib/mustache/generator.rb:36-99`).

`on_etag` emite `ctx.escape(v)` e `on_utag` emite `v.to_s` — a distinção `{{x}}` vs
`{{{x}}}`/`{{&x}}` é sintática e decide a fronteira de escape
(`_ref/Mustache/lib/mustache/generator.rb:167-187`). O escape padrão é `CGI.escapeHTML`,
com `escape` e `escapeHTML` sobrescrevíveis
(`_ref/Mustache/lib/mustache.rb:198-230`). Seções e inverted sections são geradas como
condicionais sobre o valor buscado, e partials como `ctx.partial(name, indentation)`
(`_ref/Mustache/lib/mustache/generator.rb:101-165`).

Contexto é uma pilha: `fetch` procura em cada frame e levanta `ContextMiss` quando não
encontra e `raise_on_context_miss?` está ativo
(`_ref/Mustache/lib/mustache/context.rb:105-125`). `find` tenta `to_hash` ou método com o
nome da chave, com níveis de segurança 2–5 que bloqueiam reflexão, métodos herdados,
acesso a método e acesso a não-Hash
(`_ref/Mustache/lib/mustache/context.rb:127-170`). Lambdas são reinterpretados como
template Mustache pelo gerador (opção `static_lambdas` alterna para chamada direta)
(`_ref/Mustache/lib/mustache/generator.rb:108-124`;
`_ref/Mustache/lib/mustache/generator.rb:179-186`).

A "spec lógica" aparece também no que *não* existe: o submódulo da spec canônica está
declarado mas o diretório está vazio neste checkout
(`_ref/Mustache/.gitmodules:1-3`), então nenhuma afirmação sobre o spec.txt oficial é feita
aqui; o que se descreve é a implementação Ruby e a gramática que ela aceita.

## Handlebars: helpermodel em JavaScript

### Parser, AST e compilação

`HandlebarsEnvironment` mantém três registros mutáveis — `helpers`, `partials`,
`decorators` — e registra os helpers/decorators padrão
(`_ref/Handlebars/lib/handlebars/base.js:25-32`). A API pública expõe `compile`,
`precompile`, `parse` e `parseWithoutProcessing` vindos de `@handlebars/parser`
(`_ref/Handlebars/lib/handlebars.js:1-6`;
`_ref/Handlebars/lib/handlebars.js:22-40`). `package.json` declara a versão
`5.0.0-alpha.1` e a revisão de compilador `8` está em `base.js`
(`_ref/Handlebars/package.json:1-4`;
`_ref/Handlebars/lib/handlebars/base.js:8-10`).

`compileEnvironment` faz `ast = env.parse(input, options)` e entrega
`new env.Compiler().compile(ast, options)`; `compile` usa `JavaScriptCompiler` e o
retorno é uma função chamada sob demanda e cacheada
(`_ref/Handlebars/lib/handlebars/compiler/compiler.js:449-472`;
`_ref/Handlebars/lib/handlebars/compiler/compiler.js:500-502`). `precompile` usa o mesmo
par compile/JavaScriptCompiler, mas devolve o código da função
(`_ref/Handlebars/lib/handlebars/compiler/compiler.js:442-446`). `checkRevision` rejeita
templates pré-compilados com revisão incompatível
(`_ref/Handlebars/lib/handlebars/runtime.js:16-44`).

O compilador de AST decide estaticamente entre `simple`, `helper` e `ambiguous`:
`classifySexpr` usa `AST.helpers.helperExpression` (tem parâmetros ou hash), verifica
`knownHelpers`/`knownHelpersOnly` e rotula o caso não resolvido como `ambiguous`
(`_ref/Handlebars/lib/handlebars/compiler/compiler.js:366-399`;
`_ref/Handlebars/lib/handlebars/compiler/ast.js:3-26`). `MustacheStatement` emite
`appendEscaped` quando `mustache.escaped && !options.noEscape`, senão `append`
(`_ref/Handlebars/lib/handlebars/compiler/compiler.js:204-212`). `invokeHelper` gera uma
cadeia `helper || nonHelper || helperMissing` quando não estrito; `invokeKnownHelper`
gera chamada direta; `invokeAmbiguous` é o caso resolvido em runtime
(`_ref/Handlebars/lib/handlebars/compiler/javascript-compiler.js:670-741`).

`appendEscaped` no JavaScriptCompiler monta
`appendToBuffer([aliasable('container.escapeExpression'), '(', popStack(), ')'])`
(`_ref/Handlebars/lib/handlebars/compiler/javascript-compiler.js:454-469`).
`escapeExpression` respeita `toHTML` (SafeString), devolve `''` para null e aplica
`string.replace(badChars, escapeChar)`
(`_ref/Handlebars/lib/handlebars/utils.js:61-82`). `SafeString.prototype.toHTML` é o
mecanismo de marcação "já seguro" (`_ref/Handlebars/lib/handlebars/safe-string.js:1-10`).
Em runtime, `container.lookupProperty` bloqueia acesso a prototype via
`resultIsAllowed(..., protoAccessControl, ...)`, e `lookup` varre `depths` (contextos
empilhados) (`_ref/Handlebars/lib/handlebars/runtime.js:110-159`).

Helpers são funções ordinárias com `(valor, options)`: `if` escolhe `options.inverse(this)`
ou `options.fn(this)`, com `includeZero`
(`_ref/Handlebars/lib/handlebars/helpers/if.js:4-32`); `each` itera, atualiza
`@index`/`@first`/`@last` e fornece `blockParams`
(`_ref/Handlebars/lib/handlebars/helpers/each.js:4-38`). Decorators como `inline`
substituem `container.partials` em torno da execução
(`_ref/Handlebars/lib/handlebars/decorators/inline.js:3-24`). O helpermodel é, portanto,
uma interface de extensão em tempo de execução, com ambiguidade resolvida na chamada.

Erros de compilação usam `Exception` do parser (`_ref/Handlebars/lib/handlebars/compiler/compiler.js:90` para tipo de nó
desconhecido; `_ref/Handlebars/lib/handlebars/compiler/compiler.js:268-271` para `knownHelpersOnly`); erros de runtime usam
`Exception` em `container.strict` com `loc`
(`_ref/Handlebars/lib/handlebars/runtime.js:111-117`).

## Contraste: o que cada uma ensina

- Mustache fixa uma fronteira declarativa: um sigil por comportamento, nenhuma
  expressão arbitrária; o escape é uma propriedade da posição sintática do tag
  (`_ref/Mustache/lib/mustache/parser.rb:47-52`;
  `_ref/Mustache/lib/mustache/generator.rb:167-187`).
- Handlebars mantém a mesma forma `{{...}}`, mas transforma o nome em chamada de helper,
  com resolução estática quando `knownHelpers` e dinâmica quando `ambiguous`
  (`_ref/Handlebars/lib/handlebars/compiler/compiler.js:366-399`).
- Ambos deixam o dado sem tipo: Mustache procura chaves numa pilha heterogênea
  (`_ref/Mustache/lib/mustache/context.rb:111-125`), Handlebars varre depths com `in`
  (`_ref/Handlebars/lib/handlebars/runtime.js:143-159`).

## Trecho literal (9 linhas)

`_ref/Mustache/lib/mustache/generator.rb:178-187`:

```ruby
    # An escaped tag.
    def on_etag(name, offset)
      ev(<<-compiled)
        v = #{compile!(name)}
        if v.is_a?(Proc)
          v = #{@option_static_lambdas ? 'v.call' : 'Mustache::Template.new(v.call.to_s).render(ctx.dup)'}
        end
        ctx.escape(v)
      compiled
    end
```

## Limites

- `não verificado`: `@handlebars/parser` (gramática, `Exception`, `Visitor`) — não está
  presente como arquivo neste checkout; `lib/handlebars.js` apenas importa seus símbolos.
- `não verificado`: `dist/`, `release-notes.md`, testes e documentação de Handlebars;
  a versão citada vem de `package.json`, a revisão de `base.js`.
- `não verificado`: spec canônica de Mustache (`ext/spec` vazio no checkout), benchmarks,
  manuais e testes da implementação Ruby.
- `não verificado`: execução de templates; as descrições de comportamento derivam apenas
  do código lido.
