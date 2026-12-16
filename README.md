# template-auy

> **Estado:** planejamento executável — nenhuma crate publicada e nenhuma API implementada.
> O contrato está em [`MODULE.md`](MODULE.md); a ordem de implementação está em
> [`docs/implementation/`](docs/implementation/README.md).

Renderização SSR compilada para a família `auy`: uma descrição declarativa vira uma expressão Rust
tipada, é validada antes do deploy e produz `html_auy::Markup` com metadados determinísticos para o
adaptador HTTP. O template é código-fonte; não existe `render(template, context)` em produção.

## Leia nesta ordem

1. [`MODULE.md`](MODULE.md) — fonte de verdade: contrato, invariantes, fronteiras.
2. [`docs/implementation/README.md`](docs/implementation/README.md) — sequência F-1…F8, DoD e gates.
3. [`docs/implementation/00-rigor-e-gates.md`](docs/implementation/00-rigor-e-gates.md) — padrão de lint e disciplina de gates.
3.1. [`docs/implementation/10-skills.md`](docs/implementation/10-skills.md) — auditoria das 12 skills locais e ações incorporadas por fase.
4. [`docs/design/20-especificacao-consolidada.md`](docs/design/20-especificacao-consolidada.md) — consolidação histórica dos requisitos.
5. [`docs/design/21-panorama-final.md`](docs/design/21-panorama-final.md) — panorama e comparações.
6. [`docs/design/22-reflexoes-de-composicao.md`](docs/design/22-reflexoes-de-composicao.md) — base comum, JS, runtime, dinamismo, Tiptap e casos comuns pendentes.
7. [`docs/ref/`](docs/ref/README.md) — dossiê das engines consultadas, com citação ao código pinado.

## Forma curta

```text
middleware/roteador decide → view!/AST renderiza → adaptador publica
```

- **Entra:** DTOs tipados, `Msg`/`Text`/`SemanticNode`, `Href`/`Alt`/`CssIdent`, `Field`, `Operation`,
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
template-auy               contrato público; no_std + alloc; depende de html-auy
```

Minificação medida, compressão e manifesto são ferramenta de build (`template-auy-release`), fora
do workspace e fora do caminho de request. Askama e maud são inspiração/interop opcional, nunca o
motor padrão: a AST própria é o que permite span do autor, golden de código gerado e bytes canônicos.

## Qualidade antes de código

O primeiro commit é o rigor: pin `1.99`, MSRV `1.92`, `resolver = "3"`, `unsafe_code = "forbid"`,
`clippy.toml`/`rustfmt.toml`/`deny.toml` equivalentes aos de `../html-auy`, e CI com `check`,
`supply-chain`, `msrv`, `miri` e fuzz do parser. Gate novo entra com sinal, medição, ADR e teste de
remoção; até lá ele é candidato, nunca obrigatório em `verify`.

O sinal do módulo é `repo verify module=template-auy --strict`; enquanto o CLI não existir, o
fallback documentado é `cargo test --workspace --all-features` mais `cargo clippy -D warnings`.

## Limites

Nada aqui foi implementado, compilado ou medido nesta rodada. Comparações com outras engines descrevem
mecanismos lidos no dossiê, não desempenho de campo. Conformidade de A11y e resistência a ataque
continuam sob verificação humana.
