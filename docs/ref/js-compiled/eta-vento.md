# Compilação de template JS para funções: EtaJS e Vento

## Fontes

- `_ref/EtaJS` @ `f1119dee575a28bc52a181d274cfe0e9e4a5f878` (`src/`: `parse.ts`, `compile.ts`, `compile-string.ts`, `config.ts`, `render.ts`, `err.ts`, `utils.ts`, `internal.ts`, `storage.ts`).
- `_ref/Vento` @ `98b7e65621ad8925f409f3da2759a529d346076b` (núcleo, plugins, erros, testes).
- `docs/ref/CORPUS.md`: registra ambos os pins e origens. Nenhuma documentação externa foi usada.
- Comparação com Pug em `pug.md` deste diretório; ambas as trilhas leem código pinado.

## EtaJS: parse → compile → render

Eta mantém um AST **linear**: `AstObject = string | TemplateObject`, com `TemplateObject { t, val, lineNo? }` onde `t` é `"r"` (raw), `"e"` (execute), `"i"` (interpolate) ou um prefixo de tag customizado (`_ref/EtaJS/src/parse.ts:5-11`). Nenhuma árvore de blocos: estruturas de controle são JS arbitrário dentro de nós `"e"`.

```
source → parse() → AstObject[] → compileToString() → texto JS → new Function/AsyncFunction → TemplateFunction(data, options) → string
```

### Parser e whitespace

`parse` aplica plugins `processTemplate`, opcionalmente `rmWhitespace` (regex `[\r\n]+→\n` e `^\s+|\s+$` por linha), e monta regex de abertura/fechamento a partir de `config.tags` (`['<%','%>']`) e dos prefixos `exec`/`interpolate`/`raw`/custom (`_ref/EtaJS/src/parse.ts:33-60`, `_ref/EtaJS/src/parse.ts:89-114`). A regex de fechamento reconhece aspas, template literals e comentários para não confundir `%>` dentro de strings (`_ref/EtaJS/src/parse.ts:111-114`, `_ref/EtaJS/src/parse.ts:155-190`). Cada tag vira `{t, val}`; `lineNo` só é gravado se `config.debug` (`_ref/EtaJS/src/parse.ts:142-153`, `_ref/EtaJS/src/parse.ts:193-200`). Blocos de texto passam por `trimWS`, que combina `config.autoTrim` (padrão `[false, "nl"]`) com os marcadores `-`/`_` da tag: `"nl"` remove só a quebra adjacente, `"slurp"` remove todo whitespace (`_ref/EtaJS/src/utils.ts:7-58`, `_ref/EtaJS/src/parse.ts:67-87`). Trecho literal (12 linhas de `_ref/EtaJS/src/utils.ts:41-52`):

```typescript
  if (leftTrim === "_" || leftTrim === "slurp") {
    // full slurp
    str = str.trimStart();
  } else if (leftTrim === "-" || leftTrim === "nl") {
    // nl trim
    str = str.replace(/^(?:\r\n|\n|\r)/, "");
  }

  if (rightTrim === "_" || rightTrim === "slurp") {
    // full slurp
    str = str.trimEnd();
  } else if (rightTrim === "-" || rightTrim === "nl") {
```

### Codegen e escape

`compileToString` envolve o corpo num preâmbulo que cria `__eta = {res, e: escapeFunction, f: filterFunction, blocks}`, funções `output`, `capture`, `block`/`layout`, e chama `compileBody` (`_ref/EtaJS/src/compile-string.ts:19-64`). `compileBody` percorre o AST: `"r"` concatena direto; `"i"` aplica `autoFilter` e `autoEscape`; `"e"` injeta o código JS; tags custom chamam `config.customTags[type]` (`_ref/EtaJS/src/compile-string.ts:90-139`). Com `useWith` (desligado por padrão), só o corpo roda dentro de `with(it||{})`; helpers ficam fora para dados não sombrearem `__eta`/`options` (`_ref/EtaJS/src/compile-string.ts:44-50`). `autoEscape` é **true por padrão** e `escapeFunction = XMLEscape` mapeia `& < > " '` → `&amp; &lt; &gt; &quot; &#39;` (`_ref/EtaJS/src/config.ts:89-115`, `_ref/EtaJS/src/utils.ts:64-91`). Config adicional: `varName` = `it`, delimitadores `<% %>`, prefixos `exec=""`/`interpolate="="`/`raw="~"`, `debug=false`, `cache=false`, `plugins=[]` (`_ref/EtaJS/src/config.ts:89-115`). Funções de dados não tipadas: `TemplateFunction(this: Eta, data?: object, options?: Partial<Options>) => string` (`_ref/EtaJS/src/compile.ts:5-9`).

### Compile, error e runtime

`compile` escolhe `Function` ou `AsyncFunction` por `options.async`, chama `compileToString` e converte `SyntaxError` em `EtaParseError` com o código gerado anexado (`_ref/EtaJS/src/compile.ts:22-57`). Erros de parse (`unclosed tag`, `unclosed string`, `unclosed comment`) passam por `ParseErr`, que computa linha/coluna do índice e desenha `^` (`_ref/EtaJS/src/err.ts:40-58`, `_ref/EtaJS/src/parse.ts:157-199`). Com `debug=true`, o código gerado registra `__eta.line` por nó e envolve o corpo em `try/catch` que chama `RuntimeErr`, mostrando ±3 linhas do template e o arquivo (`_ref/EtaJS/src/compile-string.ts:26-32`, `_ref/EtaJS/src/compile-string.ts:58-61`, `_ref/EtaJS/src/err.ts:60-93`). `render` resolve o caminho, chama `handleCache`, e executa `templateFn.call(this, data, options)`; `renderAsync` usa o store assíncrono e `Promise.resolve` (`_ref/EtaJS/src/render.ts:46-113`). Cache: `templatesSync`/`templatesAsync` são `Cacher<TemplateFunction>` indexados por caminho/nome; `handleCache` só reaproveita se `config.cache` e grava com `define` (`_ref/EtaJS/src/render.ts:10-44`, `_ref/EtaJS/src/internal.ts:55-56`, `_ref/EtaJS/src/storage.ts`). `loadTemplate` permite registrar funções pré-compiladas (`_ref/EtaJS/src/internal.ts:75-95`).

## Vento: pipeline parse → AST → JS codegen/compile

Vento também usa uma **lista de tokens** `[tipo, código, posição]`, não uma árvore (`_ref/Vento/core/tokenizer.ts:3-6`). `Environment.compile` valida `source`, tokeniza, rejeita tag não fechada, chama `compileTokens`, opcionalmente injeta desestruturação de variáveis com `iterateTopLevel`, e cria a função com `new Function` (`_ref/Vento/core/environment.ts:140-229`). O entry point configura `dataVarname = it`, `autoescape` **desligado**, `strict` desligado e registra plugins (`_ref/Vento/mod.ts:14-32`, `_ref/Vento/plugins/mod.ts:17-32`).

Trecho literal (18 linhas de `_ref/Vento/core/environment.ts:198-215`):

```typescript
      const constructor = new Function(
        "__env",
        `return async function __template(${dataVarname}) {
          let __pos=0;
          try {
            ${dataVarname} = Object.assign({}, __template.defaults, ${dataVarname});
            const __exports = { content: "" };
            ${code}
            return __exports;
          } catch (error) {
            throw __env.utils.createError(error, __template, __pos);
          }
        }`,
      );
      const template = constructor(this);
      template.path = path;
      template.code = constructor.toString();
      template.strictCache = Object.create(null);
```

### Tokenização e whitespace

O tokenizer procura `{{`; trechos literais viram `["string", code, position]`, e `{{#` é comentário (`_ref/Vento/core/tokenizer.ts:11-27`). `parseTag` usa `iterateTopLevel` para separar `{{ tag |> filter1 |> filter2 }}` em índices; o `reduce` emite um `tag` seguido de `filter`s com posições (`_ref/Vento/core/tokenizer.ts:100-112`, `_ref/Vento/core/tokenizer.ts:45-69`). O plugin `trim` é preprocessor de tokens: `-` no início/fim de tag, filtro ou comentário apar whitespace dos tokens vizinhos (`_ref/Vento/plugins/trim.ts:13-33`). Diferente de Eta, whitespace é resolvido por mutação da lista de tokens.

### Tags, interpolação, escaping

`compileTokens`: string vira `__exports.content += JSON.stringify(code)`; tag dispara `env.tags` e, se nenhuma aceitar, é expressão interpolada (`_ref/Vento/core/environment.ts:284-340`). `__pos=position` é emitido antes de cada tag (`_ref/Vento/core/environment.ts:314-327`). Tags são `(env, token, output, tokens) => string | undefined`; `for` gera `for (let … of __env.utils.toIterator(...))` com `compileTokens` recursivo (`_ref/Vento/plugins/for.ts:13-103`). `compileFilters` casa `/^(!)?(await\s+)?([\w.]+)(?:\((.*)\))?$/`: `safe` marca `unescaped`, filtros viram `__env.filters.nome.call(...)`, métodos de protótipo viram `__env.utils.callMethod(...)` (`_ref/Vento/core/environment.ts:342-389`). Escape padrão só se `autoescape` e sem `safe`: `__env.filters.escape(output)` (`_ref/Vento/core/environment.ts:384-387`); `escape` mapeia `< > " & '` e preserva `SafeString` (`_ref/Vento/plugins/escape.ts:4-42`, `_ref/Vento/core/environment.ts:438`).

### Runtime, cache e erro

Runtime é a própria `Environment` (`filters`, `tags`, `tokenPreprocessors`, `utils`, `Loader`) com `load`/`resolve` injetados (`_ref/Vento/core/environment.ts:59-71`). `runString(source, data, file)` e `load(file)` usam `cache.get`/`cache.set`, guardando a `Promise` de compilação e deduplicando loads concorrentes (`_ref/Vento/core/environment.ts:118-139`, `_ref/Vento/core/environment.ts:245-282`). `strict` cria `strictCache` por chaves ordenadas de `it` e recompila via `new (async function(){}).constructor` (`_ref/Vento/core/environment.ts:164-181`). `SourceError` carrega `position`/arquivo/fonte; `createError` converte erros do código gerado em `RuntimeError`; `stringifyError` mostra `arquivo:linha:coluna` e o `^` na fonte e/ou no código compilado (`_ref/Vento/core/errors.ts:23-40`, `_ref/Vento/core/errors.ts:180-225`).

## Contraste EtaJS vs. Vento

| Aspecto | EtaJS | Vento |
|---|---|---|
| AST | `AstObject[]` linear com prefixos `r/e/i/custom` (`_ref/EtaJS/src/parse.ts:5-11`) | `Token[]` com tipo `string/tag/filter/comment` (`_ref/Vento/core/tokenizer.ts:3-6`) |
| Whitespace | `autoTrim` + marcadores `-`/`_` em `parse`/`trimWS` (`_ref/EtaJS/src/utils.ts:7-58`) | preprocessor `trim` muta tokens (`_ref/Vento/plugins/trim.ts:13-33`) |
| Escape | `autoEscape=true`, `XMLEscape` (`& < > " '`) (`_ref/EtaJS/src/config.ts:90`, `_ref/EtaJS/src/utils.ts:64-91`) | opt-in (`autoescape ?? false`), `SafeString` (`_ref/Vento/mod.ts:23`) |
| Função | `new Function`/`AsyncFunction(data, options)` (`_ref/EtaJS/src/compile.ts:31-41`) | `new Function → async __template(it)` (`_ref/Vento/core/environment.ts:198-218`) |
| Erro | `ParseErr` com linha/coluna; `RuntimeErr` com ±3 linhas se `debug` (`_ref/EtaJS/src/err.ts:40-93`) | `SourceError`/`RuntimeError` via `__pos` e stack do código gerado (`_ref/Vento/core/errors.ts:180-225`) |
| Cache | `Cacher` por nome/caminho, `config.cache`, `loadTemplate` (`_ref/EtaJS/src/render.ts:10-44`) | `cache` por arquivo + `strictCache` por forma de dados (`_ref/Vento/core/environment.ts:245-282`) |
| Extensão | plugins `processTemplate`/`processAST`/`processFnString` + `customTags`, validados contra prefixos reservados (`_ref/EtaJS/src/config.ts:60-65`, `_ref/EtaJS/src/internal.ts:24-36`) | `env.tags`/`filters`/`tokenPreprocessors` registrados em runtime (`_ref/Vento/core/environment.ts:36-51`) |

Para a engine auy: EtaJS é o mais próximo do modelo desejado entre os dois — escape ligado por padrão, compilação para função com `new Function` e cache explícito — mas ainda compila código JS arbitrário em runtime, tem dados `object` não tipados e telemetry de debug opcional. Vento acrescenta plugins mutáveis e escape opt-in, ambos incompatíveis com erro em compilação e saída canônica.

## Limites

- `não verificado`: implementação de `file-handling.ts` (`readFile`/`resolvePath`) e de `compileToString` plugin loop em execução; lidos por chamada, não executados.
- `não verificado`: saída real de `compileToString` para um template concreto; o trecho literal de EtaJS acima é `utils.ts`, código-fonte, não saída medida. Nenhum teste foi executado nesta trilha.
- `não verificado`: comportamento de `useWith: true` em presença de nomes que sombreiam helpers (a intenção está no comentário de `_ref/EtaJS/src/compile-string.ts:45-47`, sem teste lido).
- `não verificado`: implementação de `iterateTopLevel` (`core/js.ts`) e de `getSourceLineColumn`/`getStackFrames` (`core/errors.ts` de Vento), lidas apenas por chamada.
- `não verificado`: cache de `Promise` rejeitada em Vento (a promessa permanece em `cache` conforme o código, sem teste de recuperação lido).
