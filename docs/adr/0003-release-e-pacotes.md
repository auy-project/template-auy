# ADR 0003 — Publicação ordenada, pacotes e CI/release

- **Status:** aceito
- **Dono:** st-all-one
- **Data:** 2026-12-21

## Contexto

O CI antigo empacotava apenas `template-auy-macros-core`, não exercitava o workspace de exemplos,
não tinha workflow de release e os tarballs não incluíam licenças ou changelog. O job de fuzz era
um no-op e a falha do dossiê virava apenas aviso.

## Decisão

- Os três crates publicáveis são `template-auy-macros-core`, `template-auy-macros` e
  `template-auy`, publicados nesta ordem; `template-auy-import` e
  `tools/template-auy-release` não são publicados.
- Cada crate publicável declara `include` com `src/**`, `Cargo.toml`, `README.md`,
  `LICENSE-*` e `CHANGELOG.md`, além de `documentation` e `[package.metadata.docs.rs]`.
  Licenças e changelog são copiados para o diretório do crate para entrarem no tarball.
- O CI usa Rust fixado por `rust-toolchain.toml`/`rustup`, `--locked` em todos os comandos Cargo,
  roda fmt/clippy/test/doc/exemplos, supply-chain e `repo verify --strict`, e falha se o dossiê
  obrigatório de links falhar. O corpus `docs/ref/` é evidência externa não versionada e não é
  gate de contrato; não há aviso silencioso no CI.
- O workflow de release dispara em tag `v*`, confere a versão do workspace, roda os gates e faz
  `cargo publish --dry-run`/`cargo publish --locked` em ordem, aguardando o índice entre etapas.
  Ações de terceiros usam commit fixo; o GitHub Release usa `gh` nativo sem ação móvel.
- O job de fuzz só existe quando houver alvo e corpus versionados; no-op não é gate.

## Consequências

- Tags móveis de actions foram removidas do fluxo principiante (checkout fixado por SHA);
  ferramentas são instaladas pelo runner ou por `cargo install` explícito no workflow.
- `cargo package -p template-auy` só é verificado no release depois de core/macros publicados;
  localmente o gate `pkg.check` valida o tarball autocontido do núcleo.
- Evidência humana (navegador, teclado, leitor de tela, contraste composto) permanece manual.

## Revisão

Reabrir ao adicionar feature, crate publicável, alvo de fuzz real ou mudar a política de supply
chain do workspace.
