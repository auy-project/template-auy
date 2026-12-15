# Thymeleaf e Twig: DOM processado versus classe PHP gerada

## Fontes

- `thymeleaf/thymeleaf` @ `b721edd42673cf87b41a32362d47655428831da4` (2026-11-26).
- `twigphp/Twig` @ `c7a9e141452aac46d7dabc7afabc5e2c00f63ad0` (2026-12-13).
- Thymeleaf: `_ref/Thymeleaf/lib/thymeleaf/src/main/java/org/thymeleaf/TemplateEngine.java` (seções 193-229, 1057-1157; 1242 linhas); `_ref/Thymeleaf/lib/thymeleaf/src/main/java/org/thymeleaf/engine/TemplateManager.java` (seções 86-111, 544-680, 683-810; 1024 linhas); `_ref/Thymeleaf/lib/thymeleaf/src/main/java/org/thymeleaf/templateparser/markup/HTMLTemplateParser.java` (arquivo inteiro, 66 linhas); `_ref/Thymeleaf/lib/thymeleaf/src/main/java/org/thymeleaf/engine/OutputTemplateHandler.java` (seção 60-82; 232 linhas); `_ref/Thymeleaf/lib/thymeleaf/src/main/java/org/thymeleaf/standard/processor/StandardTextTagProcessor.java` (seção 54-131; 134 linhas); `_ref/Thymeleaf/lib/thymeleaf/src/main/java/org/thymeleaf/standard/processor/StandardUtextTagProcessor.java` (seção 59-131; 181 linhas); `_ref/Thymeleaf/lib/thymeleaf/src/main/java/org/thymeleaf/standard/inline/AbstractStandardInliner.java` (seções 91-144; 564 linhas); `_ref/Thymeleaf/lib/thymeleaf/src/main/java/org/thymeleaf/exceptions/TemplateProcessingException.java` (seção 34-111; 162 linhas).
- Twig: `_ref/Twig/src/Environment.php` (seções 329-340, 412-456, 575-624; 1005 linhas); `_ref/Twig/src/Lexer.php` (seção 374; 680 linhas); `_ref/Twig/src/Parser.php` (seções 338, 495; 701 linhas); `_ref/Twig/src/Node/ModuleNode.php` (seções 89-132, 177-220; 548 linhas); `_ref/Twig/src/Compiler.php` (seção 67-90; 262 linhas); `_ref/Twig/src/Extension/EscaperExtension.php` (seção 59-61; 228 linhas); `_ref/Twig/src/Error/Error.php` (seção 36-67; 205 linhas).

## Thymeleaf: HTML válido como template, parsed uma vez e processado por eventos

`TemplateEngine.process()` delega a `templateManager.parseAndProcess(templateSpec, context, writer)` e encapsula erros de runtime em `TemplateProcessingException` (`_ref/Thymeleaf/lib/thymeleaf/src/main/java/org/thymeleaf/TemplateEngine.java:1086-1157`). O `TemplateManager` monta uma chave de cache (nome, seletores, modo, atributos de resolução), reusa um `TemplateModel` em cache e aplica uma cadeia de handlers — pré-processadores, `ProcessorTemplateHandler`, pós-processadores e saída para o `Writer` (`_ref/Thymeleaf/lib/thymeleaf/src/main/java/org/thymeleaf/engine/TemplateManager.java:544-600`). Em cache miss, resolve e lê a fonte, escolhe o parser pelo modo, constroi o modelo com `ModelBuilderTemplateHandler`, guarda-o e o processa; sem cache, o parser alimenta diretamente a cadeia de processamento (`_ref/Thymeleaf/lib/thymeleaf/src/main/java/org/thymeleaf/engine/TemplateManager.java:606-671`). Trecho literal de 6 linhas, de `_ref/Thymeleaf/lib/thymeleaf/src/main/java/org/thymeleaf/TemplateEngine.java:1105`:

```java
            final long startNanos = System.nanoTime();

            final TemplateManager templateManager = this.configuration.getTemplateManager();
            templateManager.parseAndProcess(templateSpec, context, writer);

            final long endNanos = System.nanoTime();
```

O parser HTML usa configuração `htmlConfiguration()` com `AUTO_CLOSE`, case insensitive, sem exigir fechamentos não casados, sem exigir aspas XML bem formadas e sem validar prólogo: a template pode ser um documento HTML comum, não uma gramática própria (`_ref/Thymeleaf/lib/thymeleaf/src/main/java/org/thymeleaf/templateparser/markup/HTMLTemplateParser.java:33-55`). A saída é escrita por handlers que recebem eventos de texto, comentário, CDATA, tags e doctype e chamam `write()` no `Writer` (`_ref/Thymeleaf/lib/thymeleaf/src/main/java/org/thymeleaf/engine/OutputTemplateHandler.java:60-82`). `TemplateProcessingException` carrega nome da template, linha e coluna (`_ref/Thymeleaf/lib/thymeleaf/src/main/java/org/thymeleaf/exceptions/TemplateProcessingException.java:99-111`).

O escape depende do modo de template e do atributo: `th:text` chama `HtmlEscape.escapeHtml4Xml` em HTML/TEXT, `XmlEscape.escapeXml10` em XML e usa `LazyEscapingCharSequence` para textos longos ou saída JS/CSS (`_ref/Thymeleaf/lib/thymeleaf/src/main/java/org/thymeleaf/standard/processor/StandardTextTagProcessor.java:76-108`, `_ref/Thymeleaf/lib/thymeleaf/src/main/java/org/thymeleaf/standard/processor/StandardTextTagProcessor.java:113-129`). `th:utext` insere o resultado sem escapar; se há pós-processadores e o texto pode conter estrutura, ele é parseado como fragmento — os comentários do código explicam que o conteúdo inserido nunca é "processável" para proteger contra injeção (`_ref/Thymeleaf/lib/thymeleaf/src/main/java/org/thymeleaf/standard/processor/StandardUtextTagProcessor.java:98-131`). Inlining `[[...]]` em texto é transformado em expressões processadas no modo correspondente (`_ref/Thymeleaf/lib/thymeleaf/src/main/java/org/thymeleaf/standard/inline/AbstractStandardInliner.java:105-142`).

## Twig: lexer → nós → classe PHP → cache

`Environment::compileSource()` é o pipeline completo: `compile(parse(tokenize(source)))`, com conversão de exceções em `SyntaxError` e anexação do `SourceContext` (`_ref/Twig/src/Environment.php:614-624`). `Environment` delega `tokenize()`, `parse()` e `compile()` a `Lexer`, `Parser` e `Compiler` (`_ref/Twig/src/Environment.php:558-606`). Os erros de lexer carregam linha, coluna e fonte (`_ref/Twig/src/Lexer.php:374`, `_ref/Twig/src/Error/Error.php:36-67`); o parser rejeita, por exemplo, bloco redefinido e `extends` múltiplo (`_ref/Twig/src/Parser.php:338`, `_ref/Twig/src/Parser.php:495`).

`ModuleNode::compile()` emite `<?php`, cabeçalho de classe, construtor, `getParent`, `display`, blocos, macros, metadata e rodapé (`_ref/Twig/src/Node/ModuleNode.php:89-132`). A classe gerada estende `Template`, tem nome `__TwigTemplate_<hash>` derivado de loader + assinatura de extensões + opções + estratégia de autoescape (`_ref/Twig/src/Environment.php:329-340`, `_ref/Twig/src/Node/ModuleNode.php:177-220`). `Compiler::compile()` delega ao `Node::compile()` e registra aviso se o nó ainda usa `echo` em vez de `yield` (`_ref/Twig/src/Compiler.php:67-90`). `loadTemplate()` primeiro tenta carregar a classe do cache; se não existe, compila a fonte, grava no cache, carrega e, como última defesa, avalia o PHP com `eval('?>'.$content)`; cache corrompido gera `RuntimeError` (`_ref/Twig/src/Environment.php:412-456`).

O escape é uma decisão da compilação: `EscaperExtension` registra os filtros `escape`/`e` e `raw` com `is_safe`/`node_class` (`_ref/Twig/src/Extension/EscaperExtension.php:59-61`); os nós de impressão compilam para `yield` da expressão já decorada (`_ref/Twig/src/Compiler.php:67-90`). A estratégia `html` usa `htmlspecialchars(..., ENT_QUOTES | ENT_SUBSTITUTE, ...)` com suporte a vários charsets (`_ref/Twig/src/Runtime/EscaperRuntime.php:158-169`), e a chave da classe inclui a estratégia padrão para que uma mudança de autoescape invalide o cache (`_ref/Twig/src/Environment.php:329-340`).

## Limites

- Não verificado: implementação completa de `TemplateManager::createTemplateProcessingHandlerChain`, `ProcessorTemplateHandler`, `ITemplateParser::parseStandalone`, `Dialect` e expressões OGNL/SpEL; apenas as seções citadas foram lidas.
- Não verificado: código gerado por Twig para um template real, `Environment::render`, `Template`, `EscaperRuntime` além da seção 158-169 e `Lexer::tokenize` além da linha 374; `Parser` foi lido apenas nas linhas 338 e 495.
