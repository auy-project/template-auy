# template-auy

> **Estado:** protótipo executável; o contrato está em [`MODULE.md`](MODULE.md) e o uso em
> [`USAGE.md`](USAGE.md). A sequência de implementação e o aceite executável estão em
> [`docs/implementation/`](docs/implementation/README.md).

Renderização SSR compilada para a família `auy`: uma descrição declarativa vira uma expressão Rust
tipada, é validada antes do deploy e produz `html_auy::Markup` com metadados determinísticos para o
adaptador HTTP. O template é código-fonte; não existe `render(template, context)` em produção.

## Leia nesta ordem

1. [`MODULE.md`](MODULE.md) — fonte de verdade: contrato, invariantes, fronteiras.
2. [`USAGE.md`](USAGE.md) e [`docs/usage/README.md`](docs/usage/README.md) — uso público, exemplos e limites.
3. [`docs/adr/README.md`](docs/adr/README.md) — decisões vigentes; desenho histórico em [`docs/design/`](docs/design/README.md).
4. [`docs/implementation/README.md`](docs/implementation/README.md) — sequência F-1…F8, DoD e gates.
5. [`docs/implementation/00-rigor-e-gates.md`](docs/implementation/00-rigor-e-gates.md) — padrão de lint e disciplina de gates.
6. [`SKILL.md`](SKILL.md) — guia operacional para agentes; [`llms.txt`](llms.txt) / [`llms-full.txt`](llms-full.txt) — contexto resumido/completo.
7. [`CHANGELOG.md`](CHANGELOG.md), [`docs/ops/README.md`](docs/ops/README.md) e [`docs/evidence/README.md`](docs/evidence/README.md).
8. [`docs/ref/`](docs/ref/README.md) — dossiê das engines consultadas, evidência externa não contratual.

## Estado atual

Protótipo executável com aceite interno coberto por `./repo verify module=template-auy --strict`.
A publicação dos três crates é feita em ordem pelo workflow de release
`template-auy-macros-core → template-auy-macros → template-auy`; o importador de legado é ferramenta
não publicável. Evidência de navegador real, leitor de tela e contraste composto é manual e
pertence ao consumidor.

## Forma curta

```text
middleware/roteador decide → view!/AST renderiza → adaptador publica
```

- **Entra:** DTOs tipados, `Msg`/`Text`/`SemanticNode`, `Href`/`Alt`/`Class`, `Field`, `Operation`,
  `PartialId`, `AssetKey`, valores de configuração resolvidos no root.
- **Sai:** `html_auy::Markup`, `CachePlan`, `AssetPlan`, `SeoData`, `PartialResponse`, `TemplateDiag`.
- **Não entra:** `Request`/`Response`/`Session`, VDOM, hidratação, ilhas com estado, `Raw`/`|safe`,
  URL livre, arquivo/include por string, nonce em HTML cacheável, segundo emissor de HTML/CSS.

## Três crates, não quatro

```text
template-auy-macros-core   parser, AST template-ast/1, validadores, codegen; sem proc_macro
        ▲
template-auy-macros        ponte proc_macro ↔ AST; converte span, não contém regra de linguagem
        ▲
template-auy               contrato público; no_std + alloc; depende de html-auy (CSS no root, ADR 0002)
```

Minificação medida, compressão e manifesto são ferramenta de build (`template-auy-release`), fora
do workspace e fora do caminho de request. Askama e maud são inspiração/interop opcional, nunca o
motor padrão: a AST própria é o que permite span do autor, golden de código gerado e bytes canônicos.

## Qualidade medida

O workspace fixa pin `1.100`, MSRV `1.92`, `resolver = "3"`, `unsafe_code = "forbid"` e
`clippy.toml`/`rustfmt.toml`/`deny.toml` equivalentes aos de
[`html-auy`](https://github.com/st-all-one/html-auy). Format, clippy com
`-D warnings`, testes, `deny`, `audit`, docs e MSRV rodam no CI. Gate novo entra com sinal,
medição, ADR e teste de remoção; até lá ele é candidato, nunca obrigatório em `verify`.

O sinal do módulo é `./repo verify module=template-auy --strict`. O fallback de desenvolvimento
continua disponível: `cargo test --workspace --all-features --locked` mais
`cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`.

## Limites

O protótipo está implementado e verificado pelos gates internos; a publicação dos três crates
(`template-auy-macros-core → template-auy-macros → template-auy`) é feita pelo release quando a
tag correspondente for criada. Comparações com outras engines descrevem mecanismos lidos no
dossiê, não desempenho de campo. Conformidade de A11y, teclado, leitor de tela e resistência a
ataque continuam sob verificação humana.
