# Alpine: expressões no atributo, reatividade de proxy e DOM mutável

## Fontes

- `_ref/AlpineJS`, commit `5e024b4aa33a39cbbc3cafbf5d52cf2e3be2d040` (2026-12-15). Foram lidos: `packages/alpinejs/src/alpine.js`, `packages/alpinejs/src/index.js`, `packages/alpinejs/src/evaluator.js`, `packages/alpinejs/src/reactivity.js`, `packages/alpinejs/src/mutation.js`, `packages/alpinejs/src/lifecycle.js`, `packages/alpinejs/src/directives.js`, `packages/alpinejs/src/scope.js`, `packages/alpinejs/src/utils/error.js`, `packages/alpinejs/src/magics/index.js`, `packages/alpinejs/src/directives/x-data.js`, `x-on.js`, `x-text.js`, `x-html.js`, `x-show.js`, `x-bind.js`, `x-init.js`, `x-for.js`, `packages/csp/src/index.js`, `packages/csp/src/evaluator.js`, `packages/csp/src/parser.js` e `packages/csp/src/directives/x-html.js`.
- Não lido: `packages/alpinejs/src/utils/on.js`, `packages/alpinejs/src/clone.js`, `packages/alpinejs/src/directives/x-model.js`, os plugins `morph`/`persist`/`focus`, testes e benchmarks. Busca por `x-fetch`/`fetch(` em `packages/alpinejs/src/directives` e `packages/alpinejs/src/magics` não encontrou diretiva de requisição.

## 1. O avaliador: JavaScript arbitrário vindo do atributo

Alpine não tem compilador de expressões no build padrão. Cada string de atributo é transformada em uma `AsyncFunction` com `with (scope)`, memória por expressão (`evaluatorMemo`) e captura de erro (`_ref/AlpineJS/packages/alpinejs/src/evaluator.js:92-108`):

```js
    const safeAsyncFunction = () => {
        try {
            let func = new AsyncFunction(
                ["__self", "scope"],
                `with (scope) { __self.result = ${rightSideSafeExpression} }; __self.finished = true; return __self.result;`
            )

            Object.defineProperty(func, "name", {
                value: `[Alpine] ${expression}`,
            })

            return func
        } catch ( error ) {
            handleError( error, el, expression )
            return Promise.resolve()
        }
    }
```

Antes disso, expressões que começam com `if`, `let` ou `const` são reescritas como IIFE assíncrona (`_ref/AlpineJS/packages/alpinejs/src/evaluator.js:81-90`, afirmação pontual). O resultado é ainda autoavaliado quando é função — inclusive de forma assíncrona — e promessas são aguardadas sem bloquear o efeito (`_ref/AlpineJS/packages/alpinejs/src/evaluator.js:150-164`):

```js
export function runIfTypeOfFunction(receiver, value, scope, params, el) {
    if (shouldAutoEvaluateFunctions && typeof value === 'function') {
        let result = value.apply(scope, params)

        if (result instanceof Promise) {
            result.then(i => runIfTypeOfFunction(receiver, i, scope, params)).catch( error => handleError( error, el, value ) )
        } else {
            receiver(result)
        }
    } else if (typeof value === 'object' && value instanceof Promise) {
        value.then(i => receiver(i))
    } else {
        receiver(value)
    }
}
```

O escopo é uma pilha de proxies: `mergeProxies` devolve um `Proxy` cujo `get` procura o nome no primeiro objeto da pilha que o contém (`_ref/AlpineJS/packages/alpinejs/src/scope.js:63-73`):

```js
    get({ objects }, name, thisProxy) {
        if (name == "toJSON") return collapseProxies

        return Reflect.get(
            objects.find((obj) =>
                Reflect.has(obj, name)
            ) || {},
            name,
            thisProxy
        )
    },
```

Isso é o oposto de uma fronteira de autoridade: o HTML transporta o programa, e o programa decide o que ler e escrever no escopo.

## 2. Diretivas: como o atributo vira comportamento

O nome do atributo é dividido em `type`, `value`, `modifiers` e `expression`; o valor igual ao nome é normalizado para string vazia, o que evita que `x-on:click.stop` renderizado por um backend seja interpretado como expressão (`_ref/AlpineJS/packages/alpinejs/src/directives.js:183-202`):

```js
function toParsedDirectives(transformedAttributeMap, originalAttributeOverride) {
    return ({ name, value }) => {
        // This prevents backend frameworks from rendering an empty attribute like
        // x-on:click.stop as -> x-on:click.stop="x-on:click.stop"...
        if (name === value) value = ''

        let typeMatch = name.match(alpineAttributeRegex())
        let valueMatch = name.match(/:([a-zA-Z0-9\-_:]+)/)
        let modifiers = name.match(/\.[^.\]]+(?=[^\]]*$)/g) || []
        let original = originalAttributeOverride || transformedAttributeMap[name] || name

        return {
            type: typeMatch ? typeMatch[1] : null,
            value: valueMatch ? valueMatch[1] : null,
            modifiers: modifiers.map(i => i.replace('.', '')),
            expression: value,
            original,
        }
    }
}
```

A ordem de execução é uma lista fixa — `ignore`, `ref`, `id`, `data`, `bind`, `init`, `for`, `model`, `show`, `if`, `teleport` — com `DEFAULT` no meio (`_ref/AlpineJS/packages/alpinejs/src/directives.js:206-222`, afirmação pontual).

- **`x-data`** avalia a expressão, envolve o resultado em `reactive`, injeta no nó e registra `init`/`destroy` como expressões avaliadas pelo mesmo avaliador (`_ref/AlpineJS/packages/alpinejs/src/directives/x-data.js:52-65`):
```js
    } else {
        reactiveData = reactive(data)
    }

    initInterceptors(reactiveData, cleanup)

    let undo = addScopeToNode(el, reactiveData)

    skipDuringClone(() => {
        reactiveData['init'] && evaluate(el, reactiveData['init'])
    })()

    cleanup(() => {
        reactiveData['destroy'] && evaluate(el, reactiveData['destroy'])
```

- **`x-on`** só guarda um `evaluateLater` e registra um listener; `$event` entra no escopo como variável e também como parâmetro, e o listener é removido no cleanup (`_ref/AlpineJS/packages/alpinejs/src/directives/x-on.js:8-22`):

```js
directive('on', skipDuringClone((el, { value, modifiers, expression }, { cleanup }) => {
    let evaluate = expression ? evaluateLater(el, expression) : () => {}

    // Forward event listeners on portals.
    if (el.tagName.toLowerCase() === 'template') {
        if (! el._x_forwardEvents) el._x_forwardEvents = []
        if (! el._x_forwardEvents.includes(value)) el._x_forwardEvents.push(value)
    }

    let removeListener = on(el, value, modifiers, e => {
        evaluate(() => {}, { scope: { '$event': e }, params: [e] })
    })

    cleanup(() => removeListener())
}))
```

- **`x-text`** escreve o valor avaliado em `textContent` dentro de `mutateDom` (`_ref/AlpineJS/packages/alpinejs/src/directives/x-text.js:4-14`). Como `textContent` não interpreta marcação, este é o caminho seguro; o escape é propriedade da API usada, não do avaliador:

```js
directive('text', (el, { expression }, { effect, evaluateLater }) => {
    let evaluate = evaluateLater(expression)

    effect(() => {
        evaluate(value => {
            mutateDom(() => {
                el.textContent = value
            })
        })
    })
})
```

- **`x-html`** destrói as árvores filhas, atribui `innerHTML` e reinicializa a subárvore com prioridade `structural` (`_ref/AlpineJS/packages/alpinejs/src/directives/x-html.js:5-20`). Aqui a autoridade sobre markup cruza para o cliente:

```js
directive('html', (el, { expression }, { effect, evaluateLater }) => {
    let evaluate = evaluateLater(expression)

    effect(() => {
        evaluate(value => {
            mutateDom(() => {
                Array.from(el.children).forEach(child => destroyTree(child))
                el.innerHTML = value ?? ''

                el._x_ignoreSelf = true
                initTree(el)
                delete el._x_ignoreSelf
            })
        })
    }, { priority: 'structural' })
})
```

- **`x-show`** não remove o nó: alterna `style.display` por meio de funções `_x_doHide`/`_x_doShow` sobrescritáveis por plugins (`_ref/AlpineJS/packages/alpinejs/src/directives/x-show.js:11-25`):

```js
    if (! el._x_doHide) el._x_doHide = () => {
        mutateDom(() => {
            el.style.setProperty('display', 'none', modifiers.includes('important') ? 'important' : undefined)
        })
    }

    if (! el._x_doShow) el._x_doShow = () => {
        mutateDom(() => {
            if (el.style.length === 1 && el.style.display === 'none') {
                el.removeAttribute('style')
            } else {
                el.style.removeProperty('display')
            }
        })
    }
```

- **`x-fetch` não existe** na árvore lida: não há arquivo `x-fetch.js` em `directives/`, nem ocorrência de `fetch(` em `directives/` ou `magics/`. A requisição, em Alpine, é escrita pelo autor dentro de qualquer expressão (`@click="fetch('/api').then(...)"`) e não tem contrato de tipo, codec, erro ou rota gerada.

Outras diretivas lidas seguem o mesmo desenho: `x-bind` mapeia `:` para `bind:` e aplica atributos por efeito (`_ref/AlpineJS/packages/alpinejs/src/directives/x-bind.js:29-43`, afirmação pontual); `x-init` avalia a expressão uma vez (`_ref/AlpineJS/packages/alpinejs/src/directives/x-init.js:7-12`); `x-for` cria um efeito `structural` com chave própria e destrói os filhos no cleanup (`_ref/AlpineJS/packages/alpinejs/src/directives/x-for.js:10-34`).

## 3. Reatividade e mutação do DOM

O motor é injetável, mas o padrão é `@vue/reactivity`: `reactive`, `effect`, `stop` e `toRaw` são registrados no bootstrap (`_ref/AlpineJS/packages/alpinejs/src/index.js:40-53`):
```js
import { reactive, effect, stop, toRaw } from '@vue/reactivity'

Alpine.setReactivityEngine({
    reactive,
    // Since Vue 3.2, the scheduler is called with no arguments, so we wrap
    // the effect to hand Alpine's scheduler the runner it expects to queue.
    effect: (callback, options = {}) => {
        let runner

        runner = effect(callback, {
            scheduler: () => {
                // Defensively preserve Vue 3.1's behavior if an engine ever
                // schedules during its initial run, before returning a runner.
                if (! runner) return
```

Cada elemento ganha um conjunto de efeitos e um callback de liberação; efeitos `structural` recebem ordem explícita no escalonador (`_ref/AlpineJS/packages/alpinejs/src/reactivity.js:31-47`):
export function elementBoundEffect(el) {
    let cleanup = () => {}

    let wrappedEffect = (callback, options) => {
        // Effects run immediately and can create nested structural effects, so
        // reserve the parent's order before invoking the effect callback.
        let priority = options?.priority === 'structural'
            ? nextStructuralEffectOrder++
            : undefined
        let effectReference = effect(callback)

        if (priority !== undefined && effectReference !== undefined) {
            effectReference._x_schedulerPriority = { el, order: priority }
        }

        if (! el._x_effects) {
            el._x_effects = new Set

            // Livewire depends on el._x_runEffects.
            el._x_runEffects = () => { el._x_effects.forEach(i => i()) }
        }
```

A árvore é vigiada por um `MutationObserver` em todo o `document`, com `subtree`, `childList` e `attributes`; o trecho começa na declaração em `_ref/AlpineJS/packages/alpinejs/src/mutation.js:49-57`:
```js
let observer = new MutationObserver(onMutate)

let currentlyObserving = false

export function startObservingMutations() {
    observer.observe(document, { subtree: true, childList: true, attributes: true, attributeOldValue: true })

    currentlyObserving = true
}
```

Para que as próprias escritas não disparem reinicialização, Alpine desliga o observador durante a mutação (`_ref/AlpineJS/packages/alpinejs/src/mutation.js:98-108`):
```js
export function mutateDom(callback) {
    if (! currentlyObserving) return callback()

    stopObservingMutations()

    try {
        return callback()
    } finally {
        startObservingMutations()
    }
}
```

Há ainda lotes por microtask em `flushObserver` e remoção de efeitos/cleanups em `cleanupElement` (`_ref/AlpineJS/packages/alpinejs/src/mutation.js:43-47` e `:69-85`, afirmações pontuais). O DOM é, portanto, o estado observável: ele é lido pelo `MutationObserver`, escrito pelas diretivas e usado como chave de inicialização (`_x_marker`).

## 4. init/cleanup e ciclo de vida

`start()` dispara eventos, liga o observador, registra `initTree`/`destroyTree` para adições e remoções e inicializa os nós já presentes (`_ref/AlpineJS/packages/alpinejs/src/lifecycle.js:20-36`):
```js
    startObservingMutations()

    onElAdded(el => initTree(el, walk))
    onElRemoved(el => destroyTree(el))

    onAttributesAdded((el, attrs) => {
        // Attributes added inside a suspended tree are held and replayed
        // when the tree resumes...
        if (queueAttributesForDeferredTree(el, attrs)) return

        directives(el, attrs).forEach(handle => handle())
    })

    let outNestedComponents = el => ! closestRoot(el.parentElement, true)
    Array.from(document.querySelectorAll(allSelectors().join(',')))
        .filter(outNestedComponents)
        .forEach(el => {
```

`initTree` percorre o subtree, aplica diretivas na ordem e marca cada nó com `_x_marker` para não reinicializar movimentos (`_ref/AlpineJS/packages/alpinejs/src/lifecycle.js:95-118`, afirmação pontual); `destroyTree` chama `cleanupElement`, `cleanupAttributes` e apaga o marcador (`_ref/AlpineJS/packages/alpinejs/src/lifecycle.js:120-126`). No nível de diretiva, `getElementBoundUtilities` cria `cleanup` e um `effect` ligados ao elemento (`_ref/AlpineJS/packages/alpinejs/src/directives.js:105-125`). É um modelo de "efeito com dono no nó", não de propietário estático compilado.

## 5. CSP, escapamento e erro

O build padrão viola `unsafe-eval` por construção: o próprio repositório registra isso no topo do build CSP (`_ref/AlpineJS/packages/csp/src/index.js:1-8`):

```js
/**
 * Alpine CSP Build.
 *
 * Alpine allows you to use JavaScript directly inside your HTML. This is an
 * incredibly powerful features. However, it violates the "unsafe-eval"
 * Content Security Policy. This alternate Alpine build provides a
 * more constrained API for Alpine that is also CSP-friendly...
 */
```

O build alternativo troca o avaliador por um parser/AST próprio, proíbe expressões em `iframe` e `script` (`_ref/AlpineJS/packages/csp/src/evaluator.js:50-57`) e mantém uma lista de palavras-chave perigosas (`_ref/AlpineJS/packages/csp/src/parser.js:20-31`):

```js
const dangerousKeywords = new Set([
    'constructor', 'prototype', '__proto__',
    '__defineGetter__', '__defineSetter__',
    '__lookupGetter__', '__lookupSetter__',
    'setHTML', 'setHTMLUnsafe',
    'insertAdjacentHTML', 'insertAdjacentElement', 'insertAdjacentText',
    'setAttribute', 'setAttributeNS',
    'setAttributeNode', 'setAttributeNodeNS',
    'createElement', 'createElementNS',
    'createDocumentFragment', 'createContextualFragment',
    'appendChild', 'insertBefore', 'replaceChild',
])
```

Mesmo nesse build, `x-html` é desligado com um erro explícito (`_ref/AlpineJS/packages/csp/src/directives/x-html.js:4-6`):

```js
directive('html', (el, { expression }) => {
    handleError(new Error('Using the x-html directive is prohibited in the CSP build'), el)
})
```

Erros de expressão não são erro de build: `tryCatch`/`handleError` anexam `el` e `expression`, avisam no console e relançam com `setTimeout` (`_ref/AlpineJS/packages/alpinejs/src/utils/error.js:19-27`):

```js
export function normalErrorHandler(error , el, expression = undefined) {
    error = Object.assign( 
        error ?? { message: 'No error message given.' }, 
        { el, expression } )

    console.warn(`Alpine Expression Error: ${error.message}\n\n${ expression ? 'Expression: \"' + expression + '\"\n\n' : '' }`, el)

    setTimeout( () => { throw error }, 0 )
}
```

Não há validação de dados nem escape automático no avaliador: a segurança depende da diretiva escolhida (`x-text` vs `x-html`) e do que o autor escreveu na expressão.

## 6. O que é runtime e o que é cacheável

Tudo o que interessa é runtime: parsing de atributos, `new AsyncFunction`, `evaluatorMemo`, pilha de proxies, `MutationObserver`, efeitos e escritas no DOM. O único artefato cacheável é a função gerada por expressão string em `evaluatorMemo` (`_ref/AlpineJS/packages/alpinejs/src/evaluator.js:72-77`, afirmação pontual) e os markers `_x_marker`/`_x_dataStack` no DOM. Não há artefato de servidor, nem saída HTML determinística produzida por Alpine; o HTML é a entrada sobre a qual o runtime atua.

## 7. Perguntas comuns

1. **Como a interação chega ao servidor e volta ao DOM?** Não há caminho proprietário: um `x-on` avalia JS arbitrário, que pode chamar `fetch`; o retorno entra no escopo reativo e uma diretiva (`x-text`, `x-html`, `x-show`, `x-bind`) escreve no DOM (`_ref/AlpineJS/packages/alpinejs/src/directives/x-on.js:17-21`; `_ref/AlpineJS/packages/alpinejs/src/directives/x-html.js:8-19`).
2. **Onde o HTML final é construído e quem é dono da autoridade?** O HTML inicial vem do servidor/arquivo; mutações posteriores acontecem em `el.innerHTML` e `el.textContent` no cliente, sob autoria da expressão (`_ref/AlpineJS/packages/alpinejs/src/directives/x-html.js:10-16`). O avaliador é o dono efetivo da autoridade.
3. **Escape, CSP, validação e erro?** Escape depende da API de destino; CSP padrão exige `unsafe-eval`, o build CSP restringe o AST e proíbe `x-html`; erro é `console.warn` + `setTimeout(throw)`; não há validação de dados (`_ref/AlpineJS/packages/alpinejs/src/utils/error.js:19-27`; `_ref/AlpineJS/packages/csp/src/parser.js:20-31`).
4. **Compilado, runtime, cacheável?** Nada é compilado no build; a memoização é por string de expressão em runtime (`_ref/AlpineJS/packages/alpinejs/src/evaluator.js:72-77`).
5. **Para template-auy?** Adaptar apenas a ideia de escopo por subtree e limpeza ligada ao elemento (`_ref/AlpineJS/packages/alpinejs/src/reactivity.js:31-66`); rejeitar avaliação de string em atributo, DOM mutável por padrão e `innerHTML` como mecanismo de atualização.

## Limites

- Não verificado: `@vue/reactivity` interno (grafos, agendamento, `stop`), testes, benchmarks e números de desempenho de Alpine.
- Não verificado: semântica completa dos modificadores de `x-on` (`utils/on.js`), `x-model`, `x-morph`, `entangle`, `clone`, plugins e a suíte do build CSP; a lista de palavras perigosas foi lida, mas sua eficácia como sandbox não foi auditada nem testada.
- Não verificado: integração de Alpine com qualquer framework de servidor, ETag/caching de resposta ou comportamento real do `MutationObserver` em navegador (nenhuma medição foi executada).
- Não verificado: versão de Alpine declarada em `package.json`; apenas os commits e arquivos acima foram conferidos.
