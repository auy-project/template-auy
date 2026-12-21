# Evidência — template-auy

`template-auy` é uma biblioteca de composição SSR, não uma superfície de produto com população
final. Por isso o catálogo de `repo verify` não inclui `evidence.semantic`/`agent.measure`: não há
amostragem de exclusão nem razão de custo de agente publicável para uma biblioteca sem UI final.
Isso é uma decisão explícita registrada em
[`../adr/0001-gate-report-runner.md`](../adr/0001-gate-report-runner.md), não um `skip` oculto.

## O que é evidência interna

- Testes unitários/integração/golden e `trybuild` em `crates/*/tests/` (executados por
  `cargo test` e por `repo verify`).
- O dossiê de referência em `docs/ref/` descreve mecanismos lidos no corpus externo `_ref/`; ele
  é evidência e não contrato. Sem `_ref/` o verificador fica `pending` e não é gate do módulo.

## O que é evidência humana do consumidor

- Navegador real, teclado, foco, leitor de tela, escala de texto, contraste composto e
  `prefers-reduced-motion`.
- Auditoria final do documento com `html_auy::audit` no app e testes de produto.
- Se um app consumidor precisar declarar exclusão/amostragem, o registro e o dono ficam no
  repositório do app, com population, facilitador e plano de revalidação.

O crate fornece tipos e metadados determinísticos; não promete acessibilidade composta sem medição
humana.
