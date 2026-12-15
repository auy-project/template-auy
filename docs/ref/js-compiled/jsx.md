# JSX compilado (React): de sintaxe a chamada de criação

## Fontes

- `_ref/JSX-React` @ `fa6237977fa3684a9429f70b83694f3b63dbc0c7` (`.js`, compiler em Rust e TypeScript, testes/fixtures).
- Não há pacote `babel/types` nem `@babel/plugin-transform-react-jsx` no clone: a busca por `babel-types` e por diretórios `babel` retornou apenas `scripts/babel/`, `compiler/packages/babel-plugin-react-compiler*` e `fixtures/packaging/babel-standalone`. O transformador JSX real é externo ao React, como o próprio teste de integração registra em `_ref/JSX-React/packages/react/src/__tests__/ReactJSXTransformIntegration-test.js:14-24`.

## Fronteira: o React não transforma JSX

A distinção que organiza este arquivo está escrita no teste de integração: "unlike the runtime, the transform is not part of React itself" (`_ref/JSX-React/packages/react/src/__tests__/ReactJSXTransformIntegration-test.js:17-19`). O que o clone contém são (a) os nós AST que o compilador React lê, (b) o HIR e o codegen que **reemitem AST JSX**, (c) o runtime `jsx`/`jsxs`/`jsxDEV` que constrói elementos, e (d) um transform Babel de teste que só reescreve chamadas já geradas (`_ref/JSX-React/scripts/babel/transform-lazy-jsx-import.js:34-61`). A chamada `jsx(...)` é, portanto, produzida pelo transform externo; o codegen do compilador React devolve `Expression::JSXElement`, não uma chamada (`_ref/JSX-React/compiler/crates/react_compiler_reactive_scopes/src/codegen_reactive_function.rs:3072-3095`).

1. Sintaxe → AST → HIR → AST → chamada → objeto. A cadeia verificável no clone termina no objeto: `jsxProd` delega a `ReactElement`, que monta `$$typeof`, `type`, `key`, `props` (`_ref/JSX-React/packages/react/src/jsx/ReactJSXElement.js:291-348`, `_ref/JSX-React/packages/react/src/jsx/ReactJSXElement.js:170-238`).
2. O runtime exporta quatro nomes; `Fragment` é o símbolo `REACT_FRAGMENT_TYPE`, e `jsxs` é, em produção, a mesma função `jsxProd` (`_ref/JSX-React/packages/react/src/jsx/ReactJSX.js:9-28`). A variante de servidor repete a mesma forma (`_ref/JSX-React/packages/react/src/jsx/ReactJSXServer.js:17-28`).
3. O teste de sanidade fixa a forma esperada do transform: o código compilado deve conter `jsxDEV(` em dev e `jsx(` em prod, e **não** `React.createElement` (`_ref/JSX-React/packages/react/src/__tests__/ReactJSXTransformIntegration-test.js:38-49`).

## AST: o que o compilador consegue ver

A estrutura em Rust espelha a forma Babel: `JSXElement` tem `openingElement`, `closingElement` opcional, `children` e `selfClosing`; `JSXFragment` tem abertura, fechamento e filhos (`_ref/JSX-React/compiler/crates/react_compiler_ast/src/jsx.rs:8-34`). Os nomes de tag aceitos são identificador, expressão membro ou nome namespaceado, e os filhos são elemento, fragmento, container de expressão, spread child ou texto (`_ref/JSX-React/compiler/crates/react_compiler_ast/src/jsx.rs:71-87`). Atributos separam `JSXAttribute` de `JSXSpreadAttribute`; valores podem ser literal, container de expressão, elemento ou fragmento (`_ref/JSX-React/compiler/crates/react_compiler_ast/src/jsx.rs:89-125`). `JSXNamespacedName` guarda `namespace` e `name` como dois identificadores (`_ref/JSX-React/compiler/crates/react_compiler_ast/src/jsx.rs:184-190`).

Trecho literal (19 linhas de `_ref/JSX-React/packages/react/src/jsx/ReactJSX.js:8-26`):

```javascript
 */
import {REACT_FRAGMENT_TYPE} from 'shared/ReactSymbols';
import {
  jsxProd,
  jsxProdSignatureRunningInDevWithDynamicChildren,
  jsxProdSignatureRunningInDevWithStaticChildren,
  jsxDEV as _jsxDEV,
} from './ReactJSXElement';

const jsx: any = __DEV__
  ? jsxProdSignatureRunningInDevWithDynamicChildren
  : jsxProd;
// we may want to special case jsxs internally to take advantage of static children.
// for now we can ship identical prod functions
const jsxs: any = __DEV__
  ? jsxProdSignatureRunningInDevWithStaticChildren
  : jsxProd;

const jsxDEV: any = __DEV__ ? _jsxDEV : undefined;
```

## Lowering: children, expressões, spreads e namespaces

`lowerJsxElementName` decide por sintaxe, não por tipo: identificador que começa com minúscula vira `BuiltinTag` (string), maiúscula carrega bind de identificador; expressão membro vira `PropertyLoad`; nome namespaceado vira a string `namespace:name` (`_ref/JSX-React/compiler/packages/babel-plugin-react-compiler/src/HIR/BuildHIR.ts:3412-3458`). A fixture `invalid-jsx-lowercase-localvar` mostra a consequência: uma variável local `invalidTag` é transformada em tag string, não no componente que ela referencia (`_ref/JSX-React/compiler/packages/babel-plugin-react-compiler/src/__tests__/fixtures/compiler/invalid-jsx-lowercase-localvar.jsx:19-27`).

Atributos com spread viram `JsxSpreadAttribute`; atributo sem valor vira `true`; nome namespaceado é recomosto com `:` (`_ref/JSX-React/compiler/packages/babel-plugin-react-compiler/src/HIR/BuildHIR.ts:2274-2322`). Valores só aceitos: elemento, literal string, ou container de expressão com expressão — qualquer outra forma gera `CompilerErrorDetail` com `loc` (`_ref/JSX-React/compiler/packages/babel-plugin-react-compiler/src/HIR/BuildHIR.ts:2323-2359`). Fragmentos e elementos são lowering recursivo dos filhos (`_ref/JSX-React/compiler/packages/babel-plugin-react-compiler/src/HIR/BuildHIR.ts:2428-2455`).

Em filhos, `JSXEmptyExpression` é descartado (`null`); `JSXText` passa por normalização de whitespace; spreads em posição de filho caem no ramo de erro `Todo` e viram `UnsupportedNode` (`_ref/JSX-React/compiler/packages/babel-plugin-react-compiler/src/HIR/BuildHIR.ts:3507-3571`). A normalização segue a regra JSX: remover whitespace no início/fim de linha, remover linhas em branco, condensar quebras internas em um espaço (`_ref/JSX-React/compiler/packages/babel-plugin-react-compiler/src/HIR/BuildHIR.ts:3573-3632`). No codegen, texto que contém `<`, `>`, `&`, `{` ou `}` é reembrulhado em container de expressão (`_ref/JSX-React/compiler/crates/react_compiler_reactive_scopes/src/codegen_reactive_function.rs:3098-3113`, `_ref/JSX-React/compiler/crates/react_compiler_reactive_scopes/src/codegen_reactive_function.rs:3193-3213`). Nomes de atributo com `:` são recompostos como `JSXNamespacedName` na saída (`_ref/JSX-React/compiler/crates/react_compiler_reactive_scopes/src/codegen_reactive_function.rs:3115-3141`).

## Compilação vs. runtime: o que é validado quando

**Na compilação (com span):** formas não suportadas de atributo, valor, expressão e tag são `CompilerErrorDetail`/`CompilerDiagnostic` carregando `loc` (`_ref/JSX-React/compiler/packages/babel-plugin-react-compiler/src/HIR/BuildHIR.ts:2289-2312`, `_ref/JSX-React/compiler/packages/babel-plugin-react-compiler/src/HIR/BuildHIR.ts:3438-3452`). Valores de atributo que não são elemento, literal string ou container de expressão são recusados com `loc: valueExpr.node.loc` (`_ref/JSX-React/compiler/packages/babel-plugin-react-compiler/src/HIR/BuildHIR.ts:2323-2357`). Tipos de props **não** são verificados por este compilador: o teste de validação registra explicitamente que os avisos deveriam ser erros estáticos via Flow em vez de erros dinâmicos (`_ref/JSX-React/packages/react/src/__tests__/ReactJSXElementValidator-test.js:13-16`) e o runtime delega ao renderer a decisão sobre tipos válidos (`_ref/JSX-React/packages/react/src/jsx/ReactJSXElement.js:477-488`).

**No runtime (sem span, só `console.error`/`console.warn`):** chaves ausentes em listas, spread de `key`, acesso a `element.ref` e runtime antigo. `jsxDEVImpl` percorre filhos estáticos com `validateChildKeys` e avisa quando um spread contém `key` (`_ref/JSX-React/packages/react/src/jsx/ReactJSXElement.js:489-537`). `validateChildKeys` apenas marca `_store.validated = 1`; não rejeita nada (`_ref/JSX-React/packages/react/src/jsx/ReactJSXElement.js:864-888`). `createElement` — API legada — ainda resolve `defaultProps` e filtra `__self`/`__source` (`_ref/JSX-React/packages/react/src/jsx/ReactJSXElement.js:610-701`).

**Escapamento:** não acontece na criação do elemento. Texto e atributos são escapados no renderer: `matchHtmlRegExp = /["'&<>]/` e mapeamento de `"`→`&quot;`, `'`→`&#x27;`, `&`→`&amp;`, `<`→`&lt;`, `>`→`&gt;` (`_ref/JSX-React/packages/react-dom-bindings/src/server/escapeTextForBrowser.js:43-99`). Namespace não é deduzido do JSX: as constantes `MATH_NAMESPACE` e `SVG_NAMESPACE` vivem no bindings DOM (`_ref/JSX-React/packages/react-dom-bindings/src/client/DOMNamespaces.js`).

## Como o erro reporta span

`SourceLocation` guarda `start`/`end` com `line`, `column` e `index` (offset de bytes), mais `start_offset`/`end_offset` separados do índice serializado; `GENERATED_SOURCE` é `None` (`_ref/JSX-React/compiler/crates/react_compiler_diagnostics/src/lib.rs:96-123`). Cada detail de erro carrega `loc: Option<SourceLocation>` e opcionalmente `identifier_name` (`_ref/JSX-React/compiler/crates/react_compiler_diagnostics/src/lib.rs:125-140`). A serialização para eventos escreve `categoria: razão. descrição. (linha:coluna)` a partir de `loc.start` (`_ref/JSX-React/compiler/crates/react_compiler_diagnostics/src/lib.rs:355-374`). O frame de código imprime linhas com `>` no gutter e uma linha de `^` alinhada por UTF-16, com a mensagem no último marcador (`_ref/JSX-React/compiler/crates/react_compiler_diagnostics/src/code_frame.rs:205-252`). A largura do marcador em linhas múltiplas usa o comprimento da linha de início para as linhas intermediárias (`_ref/JSX-React/compiler/crates/react_compiler_diagnostics/src/code_frame.rs:163-199`).

## Limites

- `não verificado`: pacotes `babel/types`, `@babel/parser` e `@babel/plugin-transform-react-jsx` — ausentes do clone; a correspondência `JSXElement → jsx()/jsxs()` foi inferida do runtime, do transform de teste e do teste de integração, não lida no código do transform.
- `não verificado`: implementação de `getSourceLocation` e de `checkKeyStringCoercion` (importadas, não abertas).
- `não verificado`: renderização de erro em TypeScript (`CompilerError.ts`); a descrição de span usa apenas o crate Rust de diagnóstico.
- Trechos inline: apenas o bloco de `ReactJSX.js` foi copiado literalmente; as demais afirmações são paráfrases com citação de linha.
