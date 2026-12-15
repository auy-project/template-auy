# Trade-offs das engines interpretadas e consequências para template-auy

## Fontes

- Commits lidos (fixados em `docs/ref/CORPUS.md`): `Jinja` @ `5ef70112a1ff19c05324ff889dd30405b1002044`
  (`docs/ref/CORPUS.md`), `Nunjucks` @ `a3e90a92a1e38217bd9631f4cf60b010780d41a7`
  (`docs/ref/CORPUS.md`), `Liquid` @ `3710c29d2c8b163fa4802b72b3c6425ff61c04d6`
  (`docs/ref/CORPUS.md`), `Mustache` @ `b015f866942a6eb45ce4d34009f2ba6ff16ce4c1`
  (`docs/ref/CORPUS.md`), `Handlebars` @ `13a7a679910d2adbfe7f6fad61ce8f98426b0378`
  (`docs/ref/CORPUS.md`).
- Código efetivamente lido: `Jinja` — `_ref/Jinja/src/jinja2/lexer.py`,
  `_ref/Jinja/src/jinja2/parser.py`, `_ref/Jinja/src/jinja2/compiler.py`,
  `_ref/Jinja/src/jinja2/environment.py`, `_ref/Jinja/src/jinja2/exceptions.py`,
  `_ref/Jinja/src/jinja2/debug.py`, `_ref/Jinja/src/jinja2/utils.py`,
  `_ref/Jinja/src/jinja2/filters.py`, `_ref/Jinja/src/jinja2/runtime.py`;
  `Nunjucks` — `_ref/Nunjucks/nunjucks/src/lexer.js`,
  `_ref/Nunjucks/nunjucks/src/parser.js`, `_ref/Nunjucks/nunjucks/src/compiler.js`,
  `_ref/Nunjucks/nunjucks/src/runtime.js`, `_ref/Nunjucks/nunjucks/src/environment.js`,
  `_ref/Nunjucks/nunjucks/src/lib.js`, `_ref/Nunjucks/nunjucks/src/filters.js`,
  `_ref/Nunjucks/nunjucks/src/precompile.js`; `Liquid` —
  `_ref/Liquid/lib/liquid/lexer.rb`, `_ref/Liquid/lib/liquid/tokenizer.rb`,
  `_ref/Liquid/lib/liquid/parser.rb`, `_ref/Liquid/lib/liquid/expression.rb`,
  `_ref/Liquid/lib/liquid/variable.rb`, `_ref/Liquid/lib/liquid/block_body.rb`,
  `_ref/Liquid/lib/liquid/template.rb`, `_ref/Liquid/lib/liquid/context.rb`,
  `_ref/Liquid/lib/liquid/environment.rb`, `_ref/Liquid/lib/liquid/errors.rb`,
  `_ref/Liquid/lib/liquid/standardfilters.rb`; `Mustache` —
  `_ref/Mustache/lib/mustache/parser.rb`, `_ref/Mustache/lib/mustache/generator.rb`,
  `_ref/Mustache/lib/mustache/template.rb`, `_ref/Mustache/lib/mustache/context.rb`,
  `_ref/Mustache/lib/mustache.rb`; `Handlebars` —
  `_ref/Handlebars/lib/handlebars/base.js`, `_ref/Handlebars/lib/handlebars/runtime.js`,
  `_ref/Handlebars/lib/handlebars/utils.js`,
  `_ref/Handlebars/lib/handlebars/safe-string.js`,
  `_ref/Handlebars/lib/handlebars/compiler/compiler.js`,
  `_ref/Handlebars/lib/handlebars/compiler/javascript-compiler.js`,
  `_ref/Handlebars/lib/handlebars/compiler/ast.js`,
  `_ref/Handlebars/lib/handlebars/helpers/if.js`,
  `_ref/Handlebars/lib/handlebars/helpers/each.js`,
  `_ref/Handlebars/lib/handlebars/decorators/inline.js`,
  `_ref/Handlebars/lib/handlebars.js`.
- O dossiê local complementar está em `jinja.md`, `nunjucks-liquid.md` e
  `mustache-handlebars.md`, no mesmo diretório. Nenhuma documentação externa foi usada.

## Tabela comparativa

| Sistema | Linguagem alvo | Compilação AOT/JIT | Tipagem de dados | Escape | Extensão | Erro |
|---|---|---|---|---|---|---|
| Jinja | Código-fonte Python, executado por `compile(source, filename, "exec")` (`_ref/Jinja/src/jinja2/environment.py:702-708`; `_ref/Jinja/src/jinja2/compiler.py:101-122`) | Geração de fonte + compilação Python em `compile()`; `compile_templates` permite AOT (`_ref/Jinja/src/jinja2/environment.py:730-770`; `_ref/Jinja/src/jinja2/environment.py:817-885`) | Dinâmico: nomes resolvidos em `context.vars`, `Undefined`/`missing` em runtime (`_ref/Jinja/src/jinja2/runtime.py:780-789`; `_ref/Jinja/src/jinja2/compiler.py:867-872`) | Estático na emissão (`escape(` vs `str(`) e dinâmico por `eval_ctx.autoescape`; `Markup`/`select_autoescape` (`_ref/Jinja/src/jinja2/compiler.py:1470-1495`; `_ref/Jinja/src/jinja2/utils.py:581-634`) | `Extension` com `tags`, `parse`, `preprocess`, `filter_stream` no parser/tokenizer (`_ref/Jinja/src/jinja2/parser.py:66-71`; `_ref/Jinja/src/jinja2/environment.py:660-679`); filtros em `FILTERS` (`_ref/Jinja/src/jinja2/filters.py:1812`) | `TemplateSyntaxError` com `lineno/name/filename/source` (`_ref/Jinja/src/jinja2/exceptions.py:88-129`); `TemplateAssertionError` na compilação e `TemplateRuntimeError` no runtime; `rewrite_traceback_stack` mapeia linhas (`_ref/Jinja/src/jinja2/debug.py:14-73`) |
| Nunjucks | JavaScript via `new Function(source)` (`_ref/Nunjucks/nunjucks/src/environment.js:553-566`; `_ref/Nunjucks/nunjucks/src/compiler.js:1119-1166`) | AST → fonte JS em `compile()` (JIT); `precompile` produz fonte para o runtime sem compilar no cliente (`_ref/Nunjucks/nunjucks/src/precompile.js:17-26`; `_ref/Nunjucks/nunjucks/src/precompile.js:106-120`) | Dinâmico: `runtime.contextOrFrameLookup`, `memberLookup` sobre objetos JS (`_ref/Nunjucks/nunjucks/src/runtime.js:230-257`) | `runtime.suppressValue(val, env.opts.autoescape)`; `SafeString`/`markSafe` (`_ref/Nunjucks/nunjucks/src/runtime.js:156-217`; `_ref/Nunjucks/nunjucks/src/filters.js:133-145`) | `addExtension` com `tags`/`parse` consumido por `parseStatement` (`_ref/Nunjucks/nunjucks/src/environment.js:120-125`; `_ref/Nunjucks/nunjucks/src/parser.js:640-648`); `addFilter`/`addTest` em dicionários (`_ref/Nunjucks/nunjucks/src/environment.js:157-177`) | `lib.TemplateError` com `lineno/colno` e `Update(path)` (`_ref/Nunjucks/nunjucks/src/lib.js:48-73`); `_emitFuncEnd` captura e passa `handleError(e, lineno, colno)` (`_ref/Nunjucks/nunjucks/src/compiler.js:80-89`; `_ref/Nunjucks/nunjucks/src/runtime.js:259-265`) |
| Liquid | Árvore de nodos Ruby interpretada por `render` (`_ref/Liquid/lib/liquid/template.rb:4-10`; `_ref/Liquid/lib/liquid/template.rb:96-109`; `_ref/Liquid/lib/liquid/variable.rb:100-128`) | Compila para nodos reutilizáveis/cacheáveis, não para código-fonte; avaliação em runtime (`_ref/Liquid/lib/liquid/template.rb:4-10`) | Dinâmico: `Context#evaluate` sobre escopos empilhados, `Drop`/`to_liquid` (`_ref/Liquid/lib/liquid/context.rb:104-106`; `_ref/Liquid/lib/liquid/variable.rb:100-109`) | Nenhum escape implícito: `render_obj_to_output` usa `to_s`; `escape`/`escape_once` são filtros explícitos (`_ref/Liquid/lib/liquid/variable.rb:111-128`; `_ref/Liquid/lib/liquid/standardfilters.rb:100-121`) | `Environment#register_tag`/`#register_filter` e `@tags` (`_ref/Liquid/lib/liquid/environment.rb:88-104`; `_ref/Liquid/lib/liquid/environment.rb:144-150`); modos `:lax`/`:warn`/`:strict`/`:strict2` (`_ref/Liquid/lib/liquid/template.rb:23-32`) | `Liquid::Error` com `line_number`, `template_name`, `markup_context` (`_ref/Liquid/lib/liquid/errors.rb:4-41`); `SyntaxError` do lexer (`_ref/Liquid/lib/liquid/lexer.rb:172-176`); `handle_error` delega a `exception_renderer` (`_ref/Liquid/lib/liquid/context.rb:96-102`) |
| Mustache | String Ruby interpolável; `instance_eval("def render(ctx) ... end")` reescreve o próprio método (`_ref/Mustache/lib/mustache/template.rb:27-51`) | Compila na primeira renderização e se auto-substitui (JIT); `Parser`/`Generator` separam tokenização de emissão (`_ref/Mustache/lib/mustache/template.rb:34-60`) | Dinâmico: pilha de contextos, `fetch` por hash ou método (`_ref/Mustache/lib/mustache/context.rb:105-170`) | Decidido pelo sigil: `on_etag` → `ctx.escape(v)`, `on_utag` → `v.to_s`; `CGI.escapeHTML` padrão (`_ref/Mustache/lib/mustache/generator.rb:167-187`; `_ref/Mustache/lib/mustache.rb:198-230`) | `Parser.add_type` adiciona sigils ao conjunto (`_ref/Mustache/lib/mustache/parser.rb:54-73`); lambdas reavaliadas como template (`_ref/Mustache/lib/mustache/generator.rb:108-124`) | `Parser::SyntaxError` com `Line N`, linha e coluna marcada por `^` (`_ref/Mustache/lib/mustache/parser.rb:26-44`); `Unclosed tag`/`Illegal content in tag` (`_ref/Mustache/lib/mustache/parser.rb:163-196`); `ContextMiss` em runtime (`_ref/Mustache/lib/mustache/context.rb:120-124`) |
| Handlebars | JavaScript: `JavaScriptCompiler` gera uma função template (`_ref/Handlebars/lib/handlebars/compiler/compiler.js:442-472`; `_ref/Handlebars/lib/handlebars/compiler/javascript-compiler.js:454-469`) | `compile` gera e cacheia a função na primeira chamada (JIT); `precompile` emite código para `runtime.js` verificar `COMPILER_REVISION` (`_ref/Handlebars/lib/handlebars/compiler/compiler.js:442-446`; `_ref/Handlebars/lib/handlebars/base.js:8-21`) | Dinâmico: `lookup` percorre `depths`, `strict` opcional (`_ref/Handlebars/lib/handlebars/runtime.js:111-159`); path `strict`/`falsy` no compiler (`_ref/Handlebars/lib/handlebars/compiler/compiler.js:253-276`) | `appendEscaped` → `container.escapeExpression`; `toHTML`/`SafeString`, `protoAccessControl` (`_ref/Handlebars/lib/handlebars/compiler/compiler.js:204-212`; `_ref/Handlebars/lib/handlebars/utils.js:61-82`; `_ref/Handlebars/lib/handlebars/safe-string.js:1-10`) | `registerHelper`/`registerPartial`/`registerDecorator` em `_ref/Handlebars/lib/handlebars/base.js:25-79`; `knownHelpers` resolve estático, `helperMissing` cobre o resto (`_ref/Handlebars/lib/handlebars/compiler/compiler.js:366-399`; `_ref/Handlebars/lib/handlebars/compiler/javascript-compiler.js:670-741`) | `Exception` no parser/compile (`_ref/Handlebars/lib/handlebars/compiler/compiler.js:90`; `_ref/Handlebars/lib/handlebars/compiler/compiler.js:268-271`) e `container.strict` com `loc` em runtime (`_ref/Handlebars/lib/handlebars/runtime.js:111-117`); `checkRevision` para pré-compilados (`_ref/Handlebars/lib/handlebars/runtime.js:16-44`) |

Leitura da tabela: nenhuma das cinco tem tipo de dado de template. Mesmo as que geram
código-fonte (Jinja, Nunjucks, Handlebars) e as que pré-compilam (Jinja, Nunjucks,
Handlebars) apenas deslocam *quando* a decisão é tomada; a semântica de nomes, escape e
helpers permanece uma pergunta feita ao contexto em execução. A fronteira de escape é a
única que chega a ser sintaticamente decidível — e até nela Jinja e Nunjucks admitem um
modo volátil que reabre a decisão no runtime
(`_ref/Jinja/src/jinja2/compiler.py:1476-1481`;
`_ref/Nunjucks/nunjucks/src/runtime.js:209-217`).

## O que uma engine interpretada ensina sobre semântica de template

1. **A separação source → tokens → AST → emissão é uma faixa de responsabilidades útil, não um runtime.** Jinja mantém `preprocess`/`filter_stream`
   antes do parser (`_ref/Jinja/src/jinja2/environment.py:644-679`), o parser monta nós com
   `lineno` (`_ref/Jinja/src/jinja2/parser.py:990-1041`) e o compiler é um visitante que
   escreve texto (`_ref/Jinja/src/jinja2/compiler.py:101-122`). Liquid separa tokenizer
   estrutural de lexer de expressão (`_ref/Liquid/lib/liquid/tokenizer.rb:74-108`;
   `_ref/Liquid/lib/liquid/lexer.rb:103-160`). Essa separação é transportável para
   `no_std` + alloc com saída canônica: o que não é transportável é a etapa final
   `compile`/`new Function`/`instance_eval`.

2. **Erro com linha é propriedade do token, não do interpretador.** O lexer de Jinja carrega
   `lineno` em cada token (`_ref/Jinja/src/jinja2/lexer.py:669-784`), o parser propaga
   (`_ref/Jinja/src/jinja2/parser.py:76-88`), e `debug_info` liga linha gerada à linha do
   template (`_ref/Jinja/src/jinja2/compiler.py:942-943`;
   `_ref/Jinja/src/jinja2/environment.py:1476-1485`). Nunjucks e Mustache fazem o mesmo com
   `lineno/colno` (`_ref/Nunjucks/nunjucks/src/parser.js:54-71`;
   `_ref/Mustache/lib/mustache/parser.rb:26-44`). Para template-auy, a exigência "erro em
   compilação sempre que decidível" implica carregar a posição desde o primeiro token e
   nunca perdê-la na transformação.

3. **Declaratividade reduz a superfície decidível.** Mustache mostra que um alfabeto
   fechado de sigils (`_ref/Mustache/lib/mustache/parser.rb:47-52`) mais `fetch` por pontos
   (`_ref/Mustache/lib/mustache/parser.rb:198`) basta para herança de contexto, seções e
   partials. A consequência para uma engine com saída canônica é preferir uma gramática
   pequena cuja semântica caiba no tipo do artefato, em vez de uma linguagem de expressões
   cuja avaliação dependa de escopo.

4. **Escape é uma decisão de fronteira, não um filtro entre outros.** Em Mustache a escolha
   é sintática (`_ref/Mustache/lib/mustache/generator.rb:167-187`); em Liquid ela é
   explícita (`_ref/Liquid/lib/liquid/standardfilters.rb:100-121`); em
   Jinja/Nunjucks/Handlebars a marcação de "seguro" (`Markup`, `SafeString`, `toHTML`)
   viaja com o valor pelo runtime (`_ref/Jinja/src/jinja2/runtime.py:780-789`;
   `_ref/Nunjucks/nunjucks/src/runtime.js:156-217`;
   `_ref/Handlebars/lib/handlebars/safe-string.js:1-10`). Uma engine sem runtime precisa
   que o artefato já codifique a diferença entre dado textual e HTML tipado — o que
   `html-auy` fornece — em vez de carregar uma flag de escape.

5. **Extensões são o ponto onde a decidibilidade se perde.** Em todas as cinco,
   `addExtension`/`register_tag`/`add_type`/`registerHelper` adicionam comportamento ao
   ambiente em tempo de compilação ou execução
   (`_ref/Jinja/src/jinja2/environment.py:660-679`,
   `_ref/Nunjucks/nunjucks/src/parser.js:640-648`,
   `_ref/Liquid/lib/liquid/environment.rb:88-104`,
   `_ref/Mustache/lib/mustache/parser.rb:65-73`,
   `_ref/Handlebars/lib/handlebars/base.js:40-79`). Handlebars chega a adiar a decisão
   helper-vs-caminho para a chamada
   (`_ref/Handlebars/lib/handlebars/compiler/compiler.js:366-399`). Para template-auy,
   extensão precisa ser uma macro ou um tipo, não um registro mutável consultado durante a
   renderização.

## Por que o modelo de runtime deve ser rejeitado sob AIOA/html-auy

O contrato do projeto é explícito: Rust 1.100, `no_std` + alloc por padrão, sem runtime,
sem `unsafe`, saída canônica determinística e erro em compilação sempre que decidível
(em `README.md`). A tese AIOA e `html-auy`/`css-auy` são as fontes de verdade para forma
de trabalho e fronteira de artefato (em `README.md`). Quatro razões estruturais:

- **Ausência de runtime.** Os cinco sistemas terminam em um executor: `compile()` Python
  (`_ref/Jinja/src/jinja2/environment.py:702-708`), `new Function`
  (`_ref/Nunjucks/nunjucks/src/environment.js:553-566`), `render` de nodos
  (`_ref/Liquid/lib/liquid/template.rb:4-10`), `instance_eval`
  (`_ref/Mustache/lib/mustache/template.rb:34-45`) ou a função template com
  `container`/`depths` (`_ref/Handlebars/lib/handlebars/runtime.js:215-259`). Adotar
  qualquer um desses modelos reintroduziria exatamente a camada que o projeto exclui. O
  que pode ser preservado é a frente estática: lexer, parser, AST e geração de saída
  canônica.

- **Dado sem tipo contradiz "artefato validado".** Em nenhuma das engines o template
  declara o tipo do que recebe; a resolução é `context.vars`, `depths`, pilha de escopos
  ou `to_hash`/método (`_ref/Jinja/src/jinja2/compiler.py:867-872`;
  `_ref/Handlebars/lib/handlebars/runtime.js:143-159`;
  `_ref/Mustache/lib/mustache/context.rb:111-170`). Sob html-auy, o valor interpolado já
  é um artefato HTML/CSS tipado; a engine deve *exigi-lo* no tipo, não descobri-lo no
  runtime.

- **Erro adiado contradiz "erro em compilação sempre que decidível".** Mesmo Jinja, que
  checa filtros no compiler, admite casos decididos em runtime quando o nó está sob `If`
  ou `CondExpr` (`_ref/Jinja/src/jinja2/compiler.py:534-544`), e empurra `required` block
  e `extends` duplo para `TemplateRuntimeError`/`CompilerExit` em código gerado
  (`_ref/Jinja/src/jinja2/compiler.py:963-970`;
  `_ref/Jinja/src/jinja2/compiler.py:1002-1015`). Nunjucks e Handlebars resolvem
  ambiguidade no runtime (`_ref/Nunjucks/nunjucks/src/runtime.js:259-265`;
  `_ref/Handlebars/lib/handlebars/compiler/compiler.js:366-399`). template-auy deve
  inverter isso: se a decisão depende só do template e dos tipos, ela acontece na
  compilação; só depende de runtime o que é genuinamente externo (dados).

- **Autoridade do conteúdo.** A pergunta 3 do projeto — "quem autoriza interpolação,
  escape e inclusão de arquivos?" (em `README.md`) — tem respostas diferentes nas cinco
  engines: `select_autoescape` escolhe pelo nome do arquivo
  (`_ref/Jinja/src/jinja2/utils.py:581-634`), `include`/`import` buscam no ambiente
  (`_ref/Jinja/src/jinja2/compiler.py:1019-1025`), helpers e partials são registráveis
  (`_ref/Handlebars/lib/handlebars/base.js:40-79`). Nenhuma delas trata o template como
  dado passivo cujos verbos vêm do tipo do artefato. Em template-auy, nenhum texto de
  template escolhe verbo, caminho ou permissão; a inclusão é uma referência tipada
  resolvida na compilação.

Síntese: a contribuição reaproveitável é a *semântica observada* — fronteira de escape por
posição sintática, erro com linha rastreada, composição por blocos/macros/partials e uma
gramática pequena. O modelo de execução (contexto mutável, SafeString, helper registrado,
`eval`/`new Function`) deve ser recusado: ele troca a garantia de compilação por
flexibilidade de runtime, exatamente o oposto do contrato AIOA/html-auy.

## Limites

- `não verificado`: execução das engines, benchmarks e testes; comparação feita somente
  sobre o código pinado lido.
- `não verificado`: `AIOA-thesis/tese/`, `html-auy` e `css-auy` — as afirmações sobre
  essas fronteiras citam apenas `README.md` deste repositório, não os repositórios das
  teses/artefatos.
- `não verificado`: `@handlebars/parser` e a spec canônica de Mustache (ausentes neste
  checkout); a coluna de erro de Handlebars cobre `Exception`/`checkRevision` visível em
  `compiler.js`/`runtime.js`, não a gramática.
- `não verificado`: detalhes de `MiniJinja`, `Askama`, `Tera`, `Liquid-Rust` e demais
  sistemas do corpus — a tabela cobre estritamente os cinco sistemas solicitados.
