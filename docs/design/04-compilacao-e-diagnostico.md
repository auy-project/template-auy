# 04 — Compilação e diagnóstico

> Direção aprovada no planejamento. O diagnóstico é produto da AST, não efeito colateral da geração.

## Erro canônico

Todo erro da macro e do núcleo é um valor estruturado:

```json
{
  "code": "attribute.unknown",
  "message": "Atributo 'onclick' não existe no vocabulário de html-auy.",
  "span": "12:7-12:16",
  "reproduce": "cargo test -p template-auy-macros-core --test unknown_attribute",
  "hint": "Use um componente tipado; este crate não emite manipuladores de evento.",
  "retryable": false
}
```

`code` vem de conjunto fechado; `reproduce` aponta comando que existe; `hint` dá a próxima
ação sem repetir conteúdo sensível. `span` é obrigatório quando o erro vem de um nó.

## Códigos (conjunto fechado)

| Código | Causa |
|---|---|
| `template.parse` | sintaxe inválida |
| `element.unknown` | elemento fora da spec |
| `attribute.unknown` | atributo fora da spec ou inválido para o elemento |
| `children.invalid` | conteúdo-modelo violado |
| `escape.text.invalid` | valor sem tipo de texto |
| `escape.url.invalid` | URL fora do contrato |
| `escape.class.invalid` | classe fora do vocabulário tipado |
| `effect.present` | I/O, relógio, id, caminho ou aleatoriedade no template |
| `ast.version` | schema desconhecido no replay |
| `ast.exhaustive` | nó sem projetor |
| `api.removed` | uso de escape proibido |

Falham em ordem fixa, acumuladas. O gerador não continua depois de `template.parse` ou
`ast.version`.

## Ordem dos gates de compilação

1. parse → AST (`template-ast/1`);
2. validação estrutural (`element.*`, `children.*`);
3. validação de contexto (`escape.*`);
4. validação de efeito (`effect.present`);
5. codegen → tokens Rust;
6. rustc verifica tipos do código gerado;
7. `trybuild` congela diagnósticos de erro; golden congela código gerado normalizado.

## Span e proveniência

A macro preserva o `Span` do `proc_macro` no nó da AST; o núcleo, sem `proc_macro`, carrega
uma coordenada lógica `(linha, coluna)` e um rótulo de origem. A macro converte a coordenada
em `Span` ao emitir o diagnóstico. Assim o núcleo continua testável e o erro aponta o trecho
que o autor escreveu.

## Determinismo do golden

O golden do gerador é normalizado: sem caminhos absolutos, timestamps, ids aleatórios ou
nomes de variáveis gerados a partir de contador não estável. Nomes sintéticos seguem ordem
de traversada da AST, nunca `HashMap`. O sidecar segue o formato `golden.meta/1` da tese MAIA.

## Prova planejada

- `trybuild` por código de erro acima, com o span no trecho correto.
- Teste de acumulação: dois erros independentes aparecem na ordem fixa.
- Teste de exaustividade: um `kind` novo sem projetor falha `ast.exhaustive`.
- `repo verify module=template-auy --strict` duas vezes seguidas, mesmo golden.
