# Blade: do `.blade.php` ao PHP interpretado e ao cache de arquivos

## Fontes

- `laravel/framework` @ `3fa59abbd943a7a4746773738417ffdf5bcd3ecd` (2026-12-15).
- `_ref/Blade/src/Illuminate/View/Compilers/BladeCompiler.php` (arquivo inteiro; seções 180-340, 535-695 lidas).
- `_ref/Blade/src/Illuminate/View/Compilers/Compiler.php` (arquivo inteiro; seção 87-135 lida).
- `_ref/Blade/src/Illuminate/View/Engines/CompilerEngine.php` (arquivo inteiro; seção 56-124 lida).
- `_ref/Blade/src/Illuminate/View/Compilers/Concerns/CompilesEchos.php` (arquivo inteiro; seção 57-127 lida).
- `_ref/Blade/src/Illuminate/View/Compilers/Concerns/CompilesIncludes.php` (arquivo inteiro; seção 13-42 lida).
- `_ref/Blade/src/Illuminate/View/Compilers/Concerns/CompilesLayouts.php` (arquivo inteiro; seção 20-132 lida).
- `_ref/Blade/src/Illuminate/View/Compilers/Concerns/CompilesComponents.php` (arquivo inteiro; seção 28-126 lida).
- `_ref/Blade/src/Illuminate/View/Compilers/Concerns/CompilesErrors.php` (arquivo inteiro).
- `_ref/Blade/src/Illuminate/View/Compilers/ComponentTagCompiler.php` (seções 1-90, 221-267, 467-579 lidas).
- `_ref/Blade/src/Illuminate/Support/helpers.php` (seção 118-140 lida).

## Pipeline: fonte → PHP → arquivo compilado → `include`/avaliação

`BladeCompiler::compile($path)` lê a fonte, chama `compileString()`, acrescenta um comentário `/**PATH ... ENDPATH**/` e grava em um caminho derivado de hash no diretório de cache; se o arquivo já existe, compara hash `xxh128` do conteúdo e só reescreve quando muda, e ajusta `mtime` para invalidar por timestamp (`_ref/Blade/src/Illuminate/View/Compilers/BladeCompiler.php:188-224`). O caminho compilado é `cachePath.'/'.hash('xxh128', 'v2'.Str::after($path, $this->basePath)).'.'.$this->compiledExtension` (`_ref/Blade/src/Illuminate/View/Compilers/Compiler.php:93-96`). A validade é decidida por existência e comparação de `lastModified` entre fonte e compilado (`_ref/Blade/src/Illuminate/View/Compilers/Compiler.php:106-134`).

A tradução não usa um AST próprio: prepara strings, guarda blocos crus, compila tags de componente e comentários, roda precompiladores e percorre `token_get_all($value)` do próprio lexer do PHP para produzir texto PHP (`_ref/Blade/src/Illuminate/View/Compilers/BladeCompiler.php:290-316`). Trecho literal de 20 linhas (incluindo linhas em branco e de comentário), de `_ref/Blade/src/Illuminate/View/Compilers/BladeCompiler.php:290`:

```php
    public function compileString($value)
    {
        [$this->footer, $result] = [[], ''];

        foreach ($this->prepareStringsForCompilationUsing as $callback) {
            $value = $callback($value);
        }

        $value = $this->storeUncompiledBlocks($value);

        // First we will compile the Blade component tags. This is a precompile style
        // step which compiles the component Blade tags into @component directives
        // that may be used by Blade. Then we should call any other precompilers.
        $value = $this->compileComponentTags(
            $this->compileComments($value)
        );

        foreach ($this->precompilers as $precompiler) {
            $value = $precompiler($value);
        }
```

`CompilerEngine::get()` recompila se expirado e avalia o arquivo PHP resultante com os dados da view (`_ref/Blade/src/Illuminate/View/Engines/CompilerEngine.php:63-72`). O rodapé com o caminho original existe para mensagens de erro e é anexado por `appendFilePath()` (`_ref/Blade/src/Illuminate/View/Compilers/BladeCompiler.php:233-242`).

## Directives

Directives são `@nome`, reconhecidos por expressão regular e despachados por convenção para `compileNome()`, ou para um callback registrado em `customDirectives`; se nada existir, o texto permanece intacto (`_ref/Blade/src/Illuminate/View/Compilers/BladeCompiler.php:550-595`, `_ref/Blade/src/Illuminate/View/Compilers/BladeCompiler.php:664-677`). O casamento de parênteses é verificado com `token_get_all()` antes de substituir, para não cortar expressões aninhadas (`_ref/Blade/src/Illuminate/View/Compilers/BladeCompiler.php:565-585`, `_ref/Blade/src/Illuminate/View/Compilers/BladeCompiler.php:632-655`). `@include` vira `echo $__env->make(...)->render()` passando as variáveis definidas exceto `__data` e `__path` (`_ref/Blade/src/Illuminate/View/Compilers/Concerns/CompilesIncludes.php:24-29`); `@includeIf` acrescenta `$__env->exists(...)` (`_ref/Blade/src/Illuminate/View/Compilers/Concerns/CompilesIncludes.php:37-42`). `@extends` é ADIADO para o rodapé, enquanto `@section` abre `$__env->startSection`, `@yield` chama `yieldContent` e `@show`/`@stop` fecham a seção (`_ref/Blade/src/Illuminate/View/Compilers/Concerns/CompilesLayouts.php:20-29`, `_ref/Blade/src/Illuminate/View/Compilers/Concerns/CompilesLayouts.php:54-59`, `_ref/Blade/src/Illuminate/View/Compilers/Concerns/CompilesLayouts.php:79-121`). `@error` gera PHP que consulta `$errors->getBag(...)`, não uma validação em tempo de compilação (`_ref/Blade/src/Illuminate/View/Compilers/Concerns/CompilesErrors.php:12-19`).

## Components/slots

Tags `<x-...>` são pré-compiladas por `ComponentTagCompiler`, que transforma slots e tags abre/fecha antes do loop de tokens; o resultado usa marcadores `##BEGIN-COMPONENT-CLASS##`/`##END-COMPONENT-CLASS##` removidos ao final (`_ref/Blade/src/Illuminate/View/Compilers/ComponentTagCompiler.php:67-90`, `_ref/Blade/src/Illuminate/View/Compilers/ComponentTagCompiler.php:263-267`, `_ref/Blade/src/Illuminate/View/Compilers/BladeCompiler.php:329-336`). `@component` distingue componentes de classe (com hash `xxh128`, `resolve()`, `withName()`, `shouldRender()`) de componentes anônimos (`startComponent`) (`_ref/Blade/src/Illuminate/View/Compilers/Concerns/CompilesComponents.php:28-45`, `_ref/Blade/src/Illuminate/View/Compilers/Concerns/CompilesComponents.php:64-73`). `@slot` e `@endslot` viram `$__env->slot(...)` e `$__env->endSlot()` (`_ref/Blade/src/Illuminate/View/Compilers/Concerns/CompilesComponents.php:114-126`). O fechamento de classe restaura `$component` e `$attributes` salvos e desfaz o `if` gerado (`_ref/Blade/src/Illuminate/View/Compilers/Concerns/CompilesComponents.php:91-105`).

## Escape

As três formas de saída são delimitadas por `{!! !!}` (cru), `{{ }}` (formato configurável) e `{{{ }}}` (escapado) (`_ref/Blade/src/Illuminate/View/Compilers/BladeCompiler.php:110-124`). `compileRawEchos()` emite `echo` direto; `compileEscapedEchos()` envolve a expressão em `e(...)`; um `@` antes da abertura desativa a compilação daquele trecho (`_ref/Blade/src/Illuminate/View/Compilers/Concerns/CompilesEchos.php:72-84`, `_ref/Blade/src/Illuminate/View/Compilers/Concerns/CompilesEchos.php:114-126`). O helper `e()` resolve valores deferidos, deixa `Htmlable` passar com `toHtml()` e codifica o restante com `EncodedHtmlString::encode($value, $doubleEncode)` (`_ref/Blade/src/Illuminate/Support/helpers.php:123-137`). Não há escape dependente de contexto HTML/JS/CSS: a decisão é do autor da template ao escolher a sintaxe de eco (`_ref/Blade/src/Illuminate/View/Compilers/Concerns/CompilesEchos.php:72-126`).

## Erro

Erros de sintaxe do PHP emitido aparecem na avaliação do arquivo compilado; `CompilerEngine` converte a exceção em `ViewException` e anexa `(View: <caminho real>)` usando a pilha `lastCompiled` (`_ref/Blade/src/Illuminate/View/Engines/CompilerEngine.php:71-85`, `_ref/Blade/src/Illuminate/View/Engines/CompilerEngine.php:102-124`). Não há validação estática de expressões no compilador: `compileStatement()` apenas procura um método `compile<Directive>` ou um callback registrado (`_ref/Blade/src/Illuminate/View/Compilers/BladeCompiler.php:664-677`). Se o arquivo compilado desaparecer, `get()` recompila uma vez e tenta avaliar de novo (`_ref/Blade/src/Illuminate/View/Engines/CompilerEngine.php:73-84`).

## Limites

- Não verificado: implementação de `EncodedHtmlString::encode`, `View::evaluatePath()`, `Factory::startComponent/slot/section`, `ViewServiceProvider` e testes de Blade; afirmações sobre esses pontos ficam restritas ao que as citações acima mostram.
- Não verificado: comportamento de `prepareStringsForCompilationUsing`, `storeUncompiledBlocks`, `restoreRawContent` e `addFooters` além de suas chamadas em `compileString()`.
- Não verificado: tratamento de erros de componentes com atributos `bind:` em casos específicos; lidas apenas as seções indicadas de `ComponentTagCompiler.php`.
