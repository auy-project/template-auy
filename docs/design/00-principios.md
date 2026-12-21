# 00 — Princípios de forma

> Direção aprovada no planejamento e já prototipada em código; o aceite humano segue pendente. Toda decisão que entra aqui precisa de registro em
> [`../adr/`](../adr/README.md) e de uma prova ligada ao diff. Fonte de forma:
> `MAIA-manifest/manifesto/` e `project-guidelines/` no workspace AUY.

## A frase de forma

`template-auy` transforma uma descrição declarativa de página em uma expressão Rust tipada,
validada em compilação e emitida como bytes canônicos. O **conteúdo** do template é dado
compilado, não fonte interpretada em runtime; o resultado é um artefato, não uma árvore mutável.

## O que a engine é

- Uma sintaxe de página inspirada em JSX (declaratividade) e Askama (integração Rust).
- Um núcleo de parser/AST/gerador testável sem `proc_macro`.
- Uma macro `view!` como açúcar, com span e erro estruturado.
- Um contrato de interpolação: quem pode virar texto, atributo, elemento ou markup é escolhido
  pelo tipo, nunca pelo conteúdo da string.

## O que a engine não é

- Não é template engine de runtime: não há `render(context)` com dados dinâmicos.
- Não é VDOM, hidratação, framework HTTP, roteador ou gerador de site.
- Não substitui `html-auy`: o vocabulário HTML, o escape e `Page` continuam lá.
- Não substitui `css-auy`: classes e folhas continuam tipadas no crate de CSS.
- Não abre arquivo, URL, shell ou caminho a partir do template.

## Fronteiras com a família auy

```text
template-auy ──▶ html-auy         (emite expressões do vocabulário tipado; inclui Class/ClassList)
template-auy ──✗──▶ css-auy       (artefatos CSS resolvidos no composition root; ADR 0002)
template-auy ──✗──▶ runtime       (nenhum interpretador na árvore de dependências)
html-auy     ──✗──▶ template-auy  (o artefato HTML não depende da sintaxe autoral)
```

## Invariantes de forma

1. **Um dono, um token, uma fronteira** por crate publicado.
2. Nenhum `unsafe`; lints proíbem `unwrap`, `expect`, `panic`, indexação e aritmética não
   verificada no código de biblioteca.
3. `no_std` + `alloc` no crate público, sem dependências normais além de `html-auy` (CSS é resolvido fora da template; ADR 0002);
4. Saída canônica: nenhuma ordenação dependente de `HashMap`, locale ou ordem de escrita.
5. Toda regra é erro de compilação, teste que falha ou gate explícito. Não existe camada
   advisory.
6. `SemanticNode` é a base de significado; não existe projeção `a11y` paralela.
7. Conteúdo do template é dado: inclusão, interpolação e autoridade são decididas pelo contrato e
   pelo código chamador, não por texto dentro do template.

## Perguntas de exclusão

| Camada | Quem poderia ser excluído | Resposta de contrato |
|---|---|---|
| Sintaxe | quem escreve HTML dinâmico com valores arbitrários | a macro exige tipo; o escape não depende do autor lembrar |
| Compilação | quem não vê o erro até executar a página | erros carregam `code`, `message`, `reproduce`, `hint?` e span |
| Produto | quem usa leitor de tela, teclado, voz ou escala de texto | conteúdo com significado nasce como `SemanticNode`, não como texto solto |

## Limites não provados

Esta engine não prova correção de domínio, contraste composto, uso real por populações diversas
nem resistência a ataque. Humanos e gates do consumidor continuam responsáveis.
