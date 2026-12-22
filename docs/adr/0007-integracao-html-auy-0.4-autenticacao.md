# ADR 0007 — Integração com html-auy 0.4.0: autenticação de campo e `status_id`

- **Status:** aceito
- **Dono:** st-all-one
- **Data:** 2026-12-22

## Contexto

O `html-auy 0.4.0` (spec `2.3.0`) entrega `FieldState` com builders tipados de autenticação
(`inputmode`, `enterkeyhint`, `spellcheck`, `autocapitalize`, `autocorrect` e `autofocus`), passa a
suprimir `value` em `InputType::Password`, adiciona `ShellData::status_id(Id)` e a regra de saída
`autofocus_unique` no `audit`. `template-auy` valida `view!` contra a spec de `html-auy`, mas ainda
declarava dependência `0.3.0` e o prelude não reexportava os novos enums de campo; um consumidor
escrevendo login/OTP/passkey precisaria importar dois caminhos ou perderia os builders.

## Decisão

- Subir a dependência para `html-auy 0.4.0` em todas as crates e no workspace de exemplos; versão
  do workspace `template-auy` sobe para `0.4.0` na mesma minor.
- Reexportar no prelude `Autocapitalize`, `Autocorrect`, `EnterKeyHint` e `InputMode`, mantendo
  `FieldState` e `Autocomplete` já existentes; o prelude continua sendo o caminho normal para
  escrever a view.
- Não criar lista de atributos própria em `template-auy`: o `view!` continua lendo `GLOBALS` e a
  spec de `html-auy`, então os novos atributos globais são validados e emitidos pelo mesmo
  codegen; `FieldState` produz os atributos via builders tipados.
- Fixar o contrato com testes: `tests/auth.rs` cobre builders de OTP/senha, atributos globais
  literais válidos, senha sem `value` e `autofocus`; `tests/page.rs` cobre `status_id` passando por
  `TemplatePage`; o `audit` de `html-auy` permanece a autoridade para `autofocus_unique`.
- Documentar em `docs/usage/README.md`, `USAGE.md`, `SKILL.md`, `llms*.txt` e `CHANGELOG.md` que
  login, MFA e cerimônia WebAuthn continuam no adaptador/composition root; a view só transporta
  campos e atributos tipados.

## Alternativas

1. Manter `html-auy 0.3.0` e deixar o consumidor chamar `html_auy::FieldState` por fora: rejeitada;
   a view continuaria compilando sem os novos atributos globais e o prelude prometeria um
   vocabulário incompleto.
2. Copiar a lista de atributos de autenticação para `template-auy-macros-core`: rejeitada; vira
   segunda autoridade da spec e pode divergir do validador do `html!`.
3. Reexportar os tipos na raiz de `template-auy` em vez do prelude: rejeitada; amplia a superfície
   pública sem necessidade e quebra o padrão de prelude já usado para `Autocomplete`/`FieldState`.

## Consequências

Consumidores ganham login/OTP/passkey com um único `use template_auy::prelude::*`, senha não volta
ao HTML e `TemplatePage`/`ShellData` podem endereçar a região viva sem colidir `id="status"`. O
custo é o bump minor `0.4.0` das três crates e a dependência `html-auy 0.4.0` (que já quebra dados
canônicos da região viva por incluir `id="status"`). Nenhum emissor de HTML novo nasce no
`template-auy`.

## Revisão

Reabrir se o `html-auy` mudar a assinatura dos builders de `FieldState`, se o `view!` precisar de
regra própria para autenticação/MFA ou se o prelude deixar de reexportar uma parte do vocabulário
usada por formulários.
