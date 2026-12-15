# template-auy

> **Status: planejamento.** O dossiê de referência está em `docs/ref/`; as referências
> pinadas em `_ref/` são ignoradas pelo Git e registradas em
> [`docs/ref/CORPUS.md`](docs/ref/CORPUS.md). Nenhuma API pública existe ainda.

Template engine central da família `auy` em Rust 1.100: declarar páginas como artefato
validado em compilação, com saída canônica e sem runtime de template.

## Fonte de verdade

- [`../AIOA-thesis/tese/`](../AIOA-thesis/tese/) — forma de trabalho, gates e verificação.
- `../html-auy/` e `../css-auy/` — fronteira de artefato: o que já é HTML/CSS tipado não vira
  responsabilidade desta engine.
- `docs/ref/` — decisões das engines consultadas, com citação ao código pinado.
- `docs/design/` (a criar) — decisões próprias, uma por arquivo, ligadas ao diff.

## Perguntas que o projeto responde antes da primeira macro

1. **Custo**: esta sintaxe reduz o custo de escrever, decidir ou provar uma página em relação a
   `html!` + funções Rust? A medição entra no diff, não no relatório final.
2. **Exclusão**: quem fica de fora quando a sintaxe aceita só um subconjunto decidível em
   compilação? A resposta altera o contrato e o gerador.
3. **Autoridade**: o conteúdo do template é dado; quem autoriza interpolação, escape e inclusão
   de arquivos? Nenhum texto de template escolhe verbo, caminho ou permissão.

## Próximo passo

Fechar o dossiê, responder as perguntas acima no rascunho de arquitetura e só então escrever
`MODULE.md` e o primeiro caso de uso com prova colocalizada.
