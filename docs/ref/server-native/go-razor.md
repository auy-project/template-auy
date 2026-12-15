# Go templates e Razor: AST, execução/compilação, contexto e diagnóstico

## Fontes

- `golang/go` @ `0cb6e5d5691142178862b65e7ee4e0982c6dc0d5` (2026-12-10).
- `dotnet/aspnetcore` @ `cb0bd920bbe87d74d143dc42a1323f194ee75b17` (2026-12-15).
- Go: `_ref/GoTemplates/src/text/template/parse/parse.go` (seções 1-95, 174-290 lidas; arquivo com 875 linhas); `_ref/GoTemplates/src/text/template/template.go` (seções 200-238; 238 linhas); `_ref/GoTemplates/src/text/template/exec.go` (seções 200-312, 500-515; 1161 linhas); `_ref/GoTemplates/src/html/template/template.go` (seções 1-112, 180-200; 541 linhas); `_ref/GoTemplates/src/html/template/escape.go` (seções 19-48, 170-260, 923-952; 1013 linhas); `_ref/GoTemplates/src/html/template/context.go` (seções 1-80; 311 linhas); `_ref/GoTemplates/src/html/template/error.go` (seções 1-70; 251 linhas).
- Razor: `_ref/Razor/src/Middleware/tools/RazorPageGenerator/Program.cs` (seções 16-140; 221 linhas); `_ref/Razor/src/Mvc/Mvc.Razor.RuntimeCompilation/src/RuntimeViewCompiler.cs` (seções 23-105, 312-379; 449 linhas); `_ref/Razor/src/Mvc/Mvc.Razor.RuntimeCompilation/src/CompilationFailedExceptionFactory.cs` (seção 1-80); `_ref/Razor/src/Mvc/Mvc.Razor.RuntimeCompilation/src/ChecksumValidator.cs` (seção 26-64); `_ref/Razor/src/Mvc/Mvc.Razor/src/RazorPage.cs` (seção 13-183); `_ref/Razor/src/Mvc/Mvc.Razor/src/RazorPageOfT.cs` (arquivo inteiro, 25 linhas); `_ref/Razor/src/Mvc/Mvc.Razor/src/RazorPageBase.cs` (seções 25-131, 430-455); `_ref/Razor/src/Mvc/Mvc.Razor/src/RazorView.cs` (seções 80-95, 169-190, 207-259); `_ref/Razor/src/Mvc/test/WebSites/RazorBuildWebSite.Views/Pages/Rzc/Page.cs` (arquivo inteiro, 41 linhas); `_ref/Razor/src/Mvc/test/WebSites/RazorBuildWebSite/Pages/Rzc/Page.cshtml` (linhas 1-2).

## Go: parse → árvore → execução interpretada

`parse.Parse()` cria um mapa de nome → `*Tree`; `Tree` guarda `Root *ListNode`, modo, texto original e estado temporário de parsing (`_ref/GoTemplates/src/text/template/parse/parse.go:19-39`, `_ref/GoTemplates/src/text/template/parse/parse.go:75-85`). `Template.Parse()` chama `parse.Parse()` e registra cada árvore com `AddParseTree()`, permitindo redefinir templates em chamadas sucessivas (`_ref/GoTemplates/src/text/template/template.go:200-224`). Erros de parse usam `template: <ParseName>:<linha>:` e terminam com panic recuperado em `Parse` (`_ref/GoTemplates/src/text/template/parse/parse.go:174-186`, `_ref/GoTemplates/src/text/template/parse/parse.go:222-236`). Há limite de profundidade de estruturas aninhadas (`_ref/GoTemplates/src/text/template/parse/parse.go:49-58`, `_ref/GoTemplates/src/text/template/parse/parse.go:556`).

`text/template` não gera código: `Execute` cria um `state` com `dot` refletido e chama `state.walk(value, t.Root)`, despachando por tipo de nó (`ActionNode`, `IfNode`, `RangeNode`, `TemplateNode`, `TextNode`, …) (`_ref/GoTemplates/src/text/template/exec.go:203-226`, `_ref/GoTemplates/src/text/template/exec.go:256-292`). A saída é escrita num `io.Writer`; erros de execução param o processamento, mas parte da saída pode já ter sido escrita (`_ref/GoTemplates/src/html/template/template.go:112-121`, `_ref/GoTemplates/src/text/template/exec.go:203-218`). Não há schemas: acesso a campo inexistente, tipo errado ou chamada inválida falha em execução (`_ref/GoTemplates/src/text/template/exec.go:764`, `_ref/GoTemplates/src/text/template/exec.go:791-797`, `_ref/GoTemplates/src/text/template/exec.go:934`). `missingkey` é opção explícita com quatro comportamentos (`_ref/GoTemplates/src/text/template/template.go:50-75`).

## Go: escape contextual em `html/template`

`html/template.Template` mantém um `text/template` por baixo e um namespace compartilhado com um `escaper`; `Execute()` chama `escape()` antes de delegar ao `text/template` (`_ref/GoTemplates/src/html/template/template.go:18-39`, `_ref/GoTemplates/src/html/template/template.go:95-121`). A reescrita percorre a árvore com um `context` que rastreia estado HTML (texto, tag, atributo, JS, CSS, URL, RCDATA), delimitador, parte de URL e contexto JS (`_ref/GoTemplates/src/html/template/context.go:11-33`). Cada ação recebe uma lista de filtros conforme o estado: URL, `jsvalescaper`, `jsstrescaper`, `cssvaluefilter`, `htmlescaper`, `rcdataescaper` etc.; escapers predefinidos escritos à mão são rejeitados, e contextos ambíguos geram erro (`_ref/GoTemplates/src/html/template/escape.go:173-260`). A aplicação é feita em `commit()`: funções são anexadas aos pipelines, chamadas a `template` são renomeadas com o contexto e templates derivados são registrados (`_ref/GoTemplates/src/html/template/escape.go:923-952`). Se a análise falha, a árvore é anulada para impedir execução insegura (`_ref/GoTemplates/src/html/template/escape.go:19-41`). Trecho literal de 23 linhas (com linhas em branco), de `_ref/GoTemplates/src/html/template/escape.go:19`:

```go
// escapeTemplate rewrites the named template, which must be
// associated with t, to guarantee that the output of any of the named
// templates is properly escaped. If no error is returned, then the named templates have
// been modified. Otherwise the named templates have been rendered
// unusable.
func escapeTemplate(tmpl *Template, node parse.Node, name string) error {
	c, _ := tmpl.esc.escapeTree(context{}, node, name, 0)
	var err error
	if c.err != nil {
		err, c.err.Name = c.err, name
	} else if c.state != stateText {
		err = &Error{ErrEndContext, nil, name, 0, fmt.Sprintf("ends in a non-text context: %v", c)}
	}
	if err != nil {
		// Prevent execution of unsafe templates.
		if t := tmpl.set[name]; t != nil {
			t.escapeErr = err
			t.text.Tree = nil
			t.Tree = nil
		}
		delete(tmpl.esc.output, name)
		return err
	}
```

`Error` carrega código, nó, nome, linha e descrição; a documentação dos códigos mostra exemplos como `javascript:` em URL e contextos ambíguos (`_ref/GoTemplates/src/html/template/error.go:11-25`, `_ref/GoTemplates/src/html/template/error.go:26-70`). `Parse` é proibido depois de `Execute` (`_ref/GoTemplates/src/html/template/template.go:89-92`).

## Razor: `.cshtml` → documento → C# → assembly

O gerador `RazorPageGenerator` cria um `RazorProjectEngine`, chama `projectEngine.Process(projectItem)`, obtém `GetCSharpDocument()` e escreve `cSharpDocument.GeneratedCode` em `.Designer.cs`; diagnósticos de parse são impressos sem parar a geração (`_ref/Razor/src/Middleware/tools/RazorPageGenerator/Program.cs:53-84`, `_ref/Razor/src/Middleware/tools/RazorPageGenerator/Program.cs:120-140`). A configuração do engine fixa namespace, tipo base, nome da classe e registra `SectionDirective` (`_ref/Razor/src/Middleware/tools/RazorPageGenerator/Program.cs:56-82`). O produto é C# com `WriteLiteral`, `BeginContext`, `RazorCompiledItemAttribute`, `RazorSourceChecksumAttribute`, `#pragma checksum`, propriedades injetadas e herança de `RazorPage<T>` (`_ref/Razor/src/Mvc/test/WebSites/RazorBuildWebSite.Views/Pages/Rzc/Page.cs:1-39`).

`RuntimeViewCompiler::CompileAndEmit()` repete o caminho em runtime: `GetItem` → `Process` → `GetCSharpDocument`, rejeita o resultado se houver `RazorDiagnostic`, compila o C# com Roslyn, carrega o assembly e lê o `RazorCompiledItem` (`_ref/Razor/src/Mvc/Mvc.Razor.RuntimeCompilation/src/RuntimeViewCompiler.cs:312-370`). Trecho literal de 20 linhas, de `_ref/Razor/src/Mvc/Mvc.Razor.RuntimeCompilation/src/RuntimeViewCompiler.cs:312`:

```csharp
    protected virtual CompiledViewDescriptor CompileAndEmit(string relativePath)
    {
        var projectItem = _projectEngine.FileSystem.GetItem(relativePath, fileKind: null);
        var codeDocument = _projectEngine.Process(projectItem);
        var cSharpDocument = codeDocument.GetCSharpDocument();

        if (cSharpDocument.Diagnostics.Count > 0)
        {
            throw CompilationFailedExceptionFactory.Create(
                codeDocument,
                cSharpDocument.Diagnostics);
        }

        var assembly = CompileAndEmit(codeDocument, cSharpDocument.GeneratedCode);

        // Anything we compile from source will use Razor 2.1 and so should have the new metadata.
        var loader = new RazorCompiledItemLoader();
        var item = loader.LoadItems(assembly).Single();
        return new CompiledViewDescriptor(item);
```

O cache de `CompileAsync()` é uma memória de `Task<CompiledViewDescriptor>` por caminho normalizado (`_ref/Razor/src/Mvc/Mvc.Razor.RuntimeCompilation/src/RuntimeViewCompiler.cs:85-105`). A validação de views pré-compiladas compara o checksum do arquivo principal com o registrado no item (`_ref/Razor/src/Mvc/Mvc.Razor.RuntimeCompilation/src/ChecksumValidator.cs:26-64`).

## Razor: layout/seções, modelo tipado, escape e erro

`@model` vira `RazorPage<TModel>`: `Model` lê `ViewData.Model` e `ViewData` é `ViewDataDictionary<TModel>` (`_ref/Razor/src/Mvc/Mvc.Razor/src/RazorPageOfT.cs:13-24`; diretiva em `_ref/Razor/src/Mvc/test/WebSites/RazorBuildWebSite/Pages/Rzc/Page.cshtml:1-2`). No código gerado, o tipo aparece em `IHtmlHelper<Page_Model>` e `ViewDataDictionary<Page_Model>`; quando não há `@model`, gera-se `RazorPage<dynamic>` (`_ref/Razor/src/Mvc/Mvc.Razor/src/RazorPageOfT.cs:13-24`, `_ref/Razor/src/Mvc/test/WebSites/RazorBuildWebSite.Views/Views/Rzc/View.cs:17-37`). Layout é executado depois do corpo da página; `RazorView` resolve `Layout` a partir de `_ViewStart`, detecta ciclo e garante que seções foram renderizadas ou `RenderBody()` chamado (`_ref/Razor/src/Mvc/Mvc.Razor/src/RazorView.cs:169-190`, `_ref/Razor/src/Mvc/Mvc.Razor/src/RazorView.cs:207-259`). `DefineSection()` registra um delegado e rejeita nome duplicado; `RenderSectionAsyncCore()` rejeita seção já renderizada e, quando `required`, falha se ausente (`_ref/Razor/src/Mvc/Mvc.Razor/src/RazorPage.cs:55-65`, `_ref/Razor/src/Mvc/Mvc.Razor/src/RazorPage.cs:153-185`).

O escape não é uma análise de contexto HTML como em Go: `Write(string?)` chama `HtmlEncoder.Encode` e `WriteLiteral` passa o texto sem codificar, cabendo ao código gerado escolher um ou outro (`_ref/Razor/src/Mvc/Mvc.Razor/src/RazorPageBase.cs:433-455`, `_ref/Razor/src/Mvc/Mvc.Razor/src/RazorPageBase.cs:455-469`). `HtmlEncoder` é injetado na página (`_ref/Razor/src/Mvc/Mvc.Razor/src/RazorPageBase.cs:121-131`), e escopos de Tag Helper podem substituí-lo temporariamente (`_ref/Razor/src/Mvc/Mvc.Razor/src/RazorPageBase.cs:209-235`). Diagnósticos de Razor e erros do compilador C# são agrupados por arquivo e convertidos em `CompilationFailedException` com conteúdo e mensagens (`_ref/Razor/src/Mvc/Mvc.Razor.RuntimeCompilation/src/CompilationFailedExceptionFactory.cs:20-45`, `_ref/Razor/src/Mvc/Mvc.Razor.RuntimeCompilation/src/CompilationFailedExceptionFactory.cs:47-80`).

## Contrastando os dois modelos

Go mantém uma árvore e a transforma uma vez por namespace antes de executá-la; o erro de escape é detectado antes da saída e desativa a template (`_ref/GoTemplates/src/html/template/template.go:95-121`, `_ref/GoTemplates/src/html/template/escape.go:19-41`). Razor transforma a template em C# e depende do compilador C# para erros de tipo, com possibilidade de pré-compilação ou compilação em runtime (`_ref/Razor/src/Middleware/tools/RazorPageGenerator/Program.cs:120-140`, `_ref/Razor/src/Mvc/Mvc.Razor.RuntimeCompilation/src/RuntimeViewCompiler.cs:333-370`). Nenhum dos dois valida a validade estrutural do HTML: Go aceita fragmentos e infere contexto a partir deles (`_ref/GoTemplates/src/html/template/context.go:11-23`); Razor gera escritas literais a partir de marcação (`_ref/Razor/src/Mvc/test/WebSites/RazorBuildWebSite.Views/Pages/Rzc/Page.cs:20-25`).

## Limites

- Não verificado: implementação de `RazorProjectEngine.Process`, `RazorSyntaxTree`, fases de parser/code generation do compilador Razor e `RazorCompiledItemLoader`; o clone contém consumidores e código gerado, não o código-fonte do compilador Razor.
- Não verificado: `state.evalPipeline`/reflection completa, funções `_html_template_urlfilter` e demais filtros, `TemplateManager` do Go e detalhes de `errorf` além dos trechos citados.
- Não verificado: `_ViewImports`, geração de `@section` em arquivos `.Designer.cs`, `RazorInject`, tag helpers e testes de runtime; afirmações sobre esses pontos ficam restritas às citações acima.
