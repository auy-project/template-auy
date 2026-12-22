# F-1 — Rigor de compilação e disciplina de gates

> **Fase zero.** Nenhuma linha de domínio é escrita antes deste chão. Padrão absorvido de
> [`html-auy/docs/design/22-rigor.md`](https://github.com/auy-project/html-auy/blob/main/docs/design/22-rigor.md), ajustado para
> um parser/codegen. Registro: [D20](../design/02-decisoes.md). O dossiê só passa com o corpus
> `_ref/` restaurado; sem ele o gate de citações fica `pending`.

## Objetivo

Fazer o workspace vazio falhar quando o rigor falta. Se o primeiro commit compilar sem `deny`,
sem MSRV, sem CI e sem matriz de gates, qualquer regra posterior vira convenção opcional.

## Arquivos do primeiro commit

```text
Cargo.toml                       # [workspace] members = crates/*, resolver = "3", lints
rust-toolchain.toml              # pin 1.100 + clippy + rustfmt
clippy.toml                      # MSRV 1.92 + limiares + allowlists
rustfmt.toml                     # só opções estáveis
deny.toml                        # advisories/yanked deny, licenças permitidas, registry fechado
.github/workflows/ci.yml         # check, supply-chain, msrv, miri, fuzz
tools/check_links.py             # links relativos de docs/ e README/MODULE
crates/template-auy/Cargo.toml   # no_std + alloc, rust-version 1.92, [lints] workspace = true
crates/template-auy/src/lib.rs   # doc de topo; nada mais
crates/template-auy-macros/Cargo.toml
crates/template-auy-macros/src/lib.rs  # proc-macro vazio + doc de topo
crates/template-auy-macros-core/Cargo.toml
crates/template-auy-macros-core/src/lib.rs  # doc de topo; sem proc_macro
```

## Workspace e lints

Níveis ficam em `Cargo.toml`; valores ficam em `clippy.toml`. Cada crate repete
`[lints] workspace = true` — sem isso o gate é ficção.

```toml
[workspace]
members = [
  "crates/template-auy",
  "crates/template-auy-macros",
  "crates/template-auy-macros-core",
]
resolver = "3"

[workspace.package]
edition = "2024"
rust-version = "1.92"          # MSRV (contrato)
license = "MIT OR Apache-2.0"

[workspace.lints.rust]
unsafe_code = "forbid"
missing_docs = "warn"
unused_qualifications = "deny"
trivial_casts = "deny"
let_underscore_drop = "deny"
non_ascii_idents = "deny"

[workspace.lints.clippy]
pedantic = { level = "warn", priority = -1 }
unwrap_used = "deny"
expect_used = "deny"
panic = "deny"
unreachable = "deny"
indexing_slicing = "deny"
arithmetic_side_effects = "deny"
as_conversions = "deny"
print_stdout = "deny"
print_stderr = "deny"
exit = "deny"
todo = "deny"
unimplemented = "deny"
dbg_macro = "deny"
allow_attributes_without_reason = "deny"
wildcard_imports = "deny"
disallowed_types = "deny"
disallowed_methods = "deny"
```

`clippy.toml`: `msrv = "1.92"`, `cognitive-complexity-threshold = 15`,
`type-complexity-threshold = 150`, `too-many-arguments-threshold = 5`,
`excessive-nesting-threshold = 5`, `max-fn-params-bools = 1`,
`enum-variant-size-threshold = 128`, `pass-by-value-size-limit = 128`,
`array-size-threshold = 4096`, `stack-size-threshold = 65536`,
`allow-unwrap-in-tests = true`, `allow-expect-in-tests = true`,
`allow-panic-in-tests = true`, `allow-print-in-tests = true`,
`allow-indexing-slicing-in-tests = true`, `allow-expect-in-consts = false`,
`disallowed-names = ["foo", "baz", "quux", "tmp", "thing", "stuff", "misc", ".."]`,
`absolute-paths-allowed-crates = ["std", "core", "alloc", "crate"]`,
`absolute-paths-max-segments = 3`.

```toml
# clippy.toml — o que é específico deste crate
disallowed-types = [
  "std::collections::HashMap", "std::collections::HashSet",
  "std::collections::LinkedList", "alloc::collections::LinkedList",
]
disallowed-methods = [
  "std::time::SystemTime::now", "std::time::Instant::now",
  "std::env::var", "std::env::var_os", "std::env::vars", "std::env::vars_os",
]
doc-valid-idents = ["html", "HTML", "CSS", "SSR", "DOM", "ARIA", "SVG", "JSON", "ETag", "URL",
                    "URI", "TOML", "MSRV", "AOT", ".."]
```

`rustfmt.toml`: `edition = "2024"`, `style_edition = "2024"`, `max_width = 100`,
`tab_spaces = 4`, `newline_style = "Unix"`, `hex_literal_case = "Lower"`,
`use_field_init_shorthand = true`, `use_try_shorthand = true`. `hex_literal_case = "Lower"` é
contrato de saída: ETag/hash saem em minúsculo.

`deny.toml`: `advisories.yanked = "deny"`, `licenses.allow` com a mesma allowlist permissiva de
`html-auy`, `bans.wildcards = "deny"`, `sources.unknown-registry = "deny"`,
`sources.unknown-git = "deny"`.

## Perfis

```toml
[profile.dev]
overflow-checks = true
debug-assertions = true

[profile.release]
overflow-checks = true
lto = "fat"
codegen-units = 1
panic = "abort"
strip = "symbols"
```

## CI

| Job | Comando | O que pega |
|---|---|---|
| `check` | `fmt --check`, `clippy --all-targets --all-features -- -D warnings`, `test --workspace`, `doc`, `package` | estilo, lint, doc-test, tarball autocontido |
| `msrv` | `cargo build --locked` e `test --workspace --lib --locked` com `RUSTUP_TOOLCHAIN=1.92` | MSRV declarada ser falsa |
| `supply-chain` | `cargo deny check`, `cargo audit`, `cargo machete` | licença, advisory, dependência morta |
| `miri` | `cargo +nightly miri test -p template-auy-macros-core` | UB no núcleo puro |
| `fuzz` | `cargo +nightly fuzz run parser` (smoke 30 s) | `TokenStream` adverso causando pânico |
| `check` | `python3 tools/check_links.py`, `python3 tools/check_manifest.py MODULE.md`, `python3 tools/check_surface.py`, `./repo verify --strict` | link quebrado, contrato/superfície divergentes, gates MAIA |

## Política de exceção

`#[allow]` sem `reason` é `deny`. Prefira `#[expect(..., reason = "...")]` (Edition 2024): quando a
lint para de disparar, a exceção vira erro. Exceção é local à função ou statement; nunca de
workspace, nunca para "limpar CI".

## Gates

| Gate | Condição de falha | Status | Ativação |
|---|---|---|---|
| `lint.rigor` | `fmt`/`clippy`/`test` vermelhos, `unsafe_code` não `forbid`, crate sem `[lints] workspace = true` | derivado | ativo em F-1 |
| `msrv.declared` | `rust-version`, `clippy.msrv` e job `1.92` divergirem | derivado | ativo em F-1 |
| `supply.chain` | licença/advisory/wildcard/registry fora da política | derivado | ativo em F-1 |
| `template.gates.measured` | gate novo sem sinal, medição, ADR, população e teste de remoção | derivado | ativo em F-1 |
| `parser.no_panic` | fuzz do parser encontrar pânico | candidato | ativo quando F1 existir |

## Teste de remoção

| Gate | Como remover | Diferença esperada |
|---|---|---|
| `lint.rigor` | trocar `panic = "deny"` por `allow` em um módulo de teste | `clippy` deixa de acusar o `panic!` introduzido |
| `msrv.declared` | mudar só `clippy.toml` para `1.100` | sugestão de API nova aparece no diff |
| `template.gates.measured` | adicionar gate sem ADR na matriz | CI deve falhar antes de `verify` |
| `parser.no_panic` | desligar o job de fuzz e injetar `TokenStream` vazio | pânico passa a não ser detectado |

## DoD

- [ ] Workspace com três crates vazios compila.
- [ ] `cargo fmt --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`,
      `cargo test --workspace --all-features` e `cargo deny check` verdes **duas vezes**.
- [ ] Nenhum `#![allow]` no workspace; `unsafe_code = "forbid"`.
- [ ] Pin `1.100` e MSRV `1.92` em quatro lugares coerentes (`rust-toolchain.toml`, `Cargo.toml`,
      `clippy.toml`, CI).
- [ ] `tools/check_links.py` verde; `verify_dossier.py` verde com `_ref/` restaurado conforme
      [`../ref/CORPUS.md`](../ref/CORPUS.md); sem corpus o status é `pending`, nunca aprovação.
- [ ] Matriz de gates deste plano copiada para `docs/implementation/README.md` com status explícito.

Adições das skills locais ([`10-skills.md`](10-skills.md) §3): `[workspace.lints.cargo]`, `--locked`
no job `check`, ordem fixa `fmt → clippy → doc-test → test → doc → package` e cooldown de registry
como candidato. Nada disso entra em `verify` sem ADR e teste de remoção.

## Próxima etapa

[`01-nucleo-ast.md`](01-nucleo-ast.md) — escrever `template-ast/1` e os validadores puros sem tocar
na macro.
