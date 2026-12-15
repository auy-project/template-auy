# Pug: sintaxe indentada → lexer/parser → codegen → função

## Fontes

- `_ref/Pug` @ `c323ed3e630b931bc04790efb509d34ac5927040` (packages `pug`, `pug-lexer`, `pug-parser`, `pug-code-gen`, `pug-runtime`, `pug-error`).
- `docs/ref/CORPUS.md` registra o pin e a origem do clone. Nenhuma documentação externa foi usada.

## Pipeline

`exports.compile` chama `compileBody` e transforma o corpo JavaScript em função executável: com `inlineRuntimeFunctions` usa `new Function('', body + ';return template;')()`, sem isso usa `runtimeWrap(body)` (`_ref/Pug/packages/pug/lib/index.js:264-294`). `compileClient` devolve apenas o corpo JS (`_ref/Pug/packages/pug/lib/index.js:313-364`).

```
source → lex (tokens) → stripComments → parse (AST) → filters → link → generateCode → corpo JS → Function
```

`compileBody` mostra todos os estágios e os pontos de plugin: `load.string` com callbacks `lex` e `parse`, `stripComments`, `applyPlugins` em `preLex`/`postLex`/`preParse`/`postParse`/`preLoad`, `handleFilters`, `link`, e `generateCode` (`_ref/Pug/packages/pug/lib/index.js:77-172`, `_ref/Pug/packages/pug/lib/index.js:185-219`). A compilação de cliente usa por padrão `inlineRuntimeFunctions: true` (`_ref/Pug/packages/pug/lib/index.js:323`).

## Lexer: indentação e interpolação

O lexer mantém `lineno`, `colno`, `indentStack = [0]` e `indentRe` (`_ref/Pug/packages/pug-lexer/index.js:39-48`). `scanIndentation` detecta tabs ou espaços na primeira linha indentada e congela o regex escolhido (`_ref/Pug/packages/pug-lexer/index.js:288-311`); `eos` gera `outdent` para cada nível ainda aberto (`_ref/Pug/packages/pug-lexer/index.js:317-330`). A estrutura indentada vira tokens `indent`/`outdent` antes do parser.

`addText` procura `#[]`, `\#[]` e `#{}/!{}` no texto. `#[]` cria um lexer filho com `interpolated: true` e concatena seus tokens (`_ref/Pug/packages/pug-lexer/index.js:499-566`). `#{}/!{}` gera token `interpolated-code` com `mustEscape = (# === '#')`, `buffer = true`, `val = range.src`, e valida a expressão com `assertExpression` (`_ref/Pug/packages/pug-lexer/index.js:581-641`). O `!` é o interpolador não escapado. Trecho literal (16 linhas de `_ref/Pug/packages/pug-lexer/index.js:603-618`):

```javascript
      var rest = matchOfStringInterp[3];
      var range;
      tok = this.tok('interpolated-code');
      this.incrementColumn(2);
      try {
        range = characterParser.parseUntil(rest, '}');
      } catch (ex) {
        if (ex.index !== undefined) {
          this.incrementColumn(ex.index);
        }
        if (ex.code === 'CHARACTER_PARSER:END_OF_STRING_REACHED') {
          this.error(
            'NO_END_BRACKET',
            'End of line was reached with no closing bracket for interpolation.'
          );
        } else if (ex.code === 'CHARACTER_PARSER:MISMATCHED_BRACKET') {
```

## Parser: AST

`parseExpr` despacha para `parseTag`, `parseBlock`, `parseText`, `parseCode` e `parseInterpolation`; token não reconhecido gera `INVALID_TOKEN` com o `loc` do token (`_ref/Pug/packages/pug-parser/index.js:219-285`). `parseText` produz nós `Text` e `Code` carregando `line`, `column` e `filename` do token; `interpolated-code` vira nó `Code` com `buffer: tok.buffer` e `mustEscape: tok.mustEscape !== false` (`_ref/Pug/packages/pug-parser/index.js:297-350`). `start-pug-interpolation` chama `parseExpr` e exige `end-pug-interpolation` (`_ref/Pug/packages/pug-parser/index.js:335-342`). O parser reporta erro com `token.loc.start.line`/`.column` (`_ref/Pug/packages/pug-parser/index.js:55-63`).

## Codegen: escape e buffer

`Compiler.compile` devolve `buildRuntime(runtimeFunctionsUsed) + function template(locals) {var pug_html = "", pug_mixins = {}, pug_interp; ...; return pug_html;}` (`_ref/Pug/packages/pug-code-gen/index.js:192-199`). `buffer` concatena texto em `pug_html` com no máximo 100 concatenações seguidas (`_ref/Pug/packages/pug-code-gen/index.js:227-251`); `bufferExpression` tenta constant folding com `isConstant`/`toConstant` antes de gerar código (`_ref/Pug/packages/pug-code-gen/index.js:265-280`). `visitText` apenas faz buffer do texto (`_ref/Pug/packages/pug-code-gen/index.js:740-742`). `visitCode`, quando `code.buffer`, envolve em `pug_interp` e aplica `runtime('escape')` salvo `mustEscape === false` (`_ref/Pug/packages/pug-code-gen/index.js:793-807`).

O runtime de escape usa regex `/["&<>]/` e produz `&quot;`, `&amp;`, `&lt;`, `&gt;` — note que `'` **não** é escapado (`_ref/Pug/packages/pug-runtime/index.js:198-230`). Atributos escapados passam por `pug_escape`; atributo não escapado com aspas duplas é reescrito com aspas simples e `'`→`&#39;` (`_ref/Pug/packages/pug-runtime/index.js:130-160`).

## Erros com linha

`makeError(code, message, {line, column, filename, src})` monta `arquivo:linha:coluna`, recorta até três linhas antes e depois, e desenha `> N| texto` com `----^` na coluna (`_ref/Pug/packages/pug-error/src/index.ts:6-30`). O erro carrega `err.code = "PUG:" + code`, `err.line`, `err.column`, `err.filename`, `err.src` e `toJSON` (`_ref/Pug/packages/pug-error/src/index.ts:31-44`). No lexer, `error()` preenche `line: this.lineno`, `column: this.colno`, `filename` e `src: this.originalInput` (`_ref/Pug/packages/pug-lexer/index.js:61-69`). Erros de expressão JS são convertidos com `incrementLine(ex.loc.line - 1)` e `incrementColumn(ex.loc.column)` (`_ref/Pug/packages/pug-lexer/index.js:81-97`).

## O que é estático e o que fica para runtime

Estático (com linha/coluna): indentação, interpolação não fechada, nomes de tag/include/extends, expressões JS inválidas e tokens inesperados (`_ref/Pug/packages/pug-lexer/index.js:100-109`, `_ref/Pug/packages/pug-lexer/index.js:317-323`, `_ref/Pug/packages/pug-lexer/index.js:688-693`, `_ref/Pug/packages/pug-parser/index.js:280-284`). Runtime: dados de `locals`, mixins, escape de valores interpolados e resolução de includes — a função gerada recebe `locals` e monta a string durante a chamada (`_ref/Pug/packages/pug-code-gen/index.js:192-199`, `_ref/Pug/packages/pug-runtime/index.js:200-230`). Cache de template por `options.filename` em `exports.cache` (`_ref/Pug/packages/pug/lib/index.js:36-40`, `_ref/Pug/packages/pug/lib/index.js:236-244`).

## Limites

- `não verificado`: `characterParser`, `constantinople`, `stringify`, `isConstant`/`toConstant` e `buildRuntime` — dependências importadas, não abertas neste clone.
- `não verificado`: saída real de `compileClient` para um template concreto; o trecho literal acima é código-fonte do lexer, não saída medida. Nenhum teste foi executado nesta trilha.
- `não verificado`: implementação de `stripComments`, `handleFilters`, `link` e `applyPlugins` (chamadas lidas em `compileBody`, corpos não lidos).
- Trechos inline: apenas o bloco de `pug-lexer/index.js` foi copiado; as demais afirmações são paráfrases com citação de linha.
