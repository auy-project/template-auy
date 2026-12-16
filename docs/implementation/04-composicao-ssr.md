# F3 — Composição SSR expressiva

> **Entrada:** F2 verde. **Saída:** páginas reais escritas com `view!`: componentes com props e
> filhos, slots nomeados, campos, semântica e configuração resolvida antes da primeira pintura.
> Decisões: D3, D13, D18 em [`../design/02-decisoes.md`](../design/02-decisoes.md).

## Objetivo

Provar que a sintaxe paga o custo: ela deve escrever o que um portal SSR escreve (listas,
formulários, shells, estados condicionais) sem `String`, sem arquivo de template e sem field
paralelo de acessibilidade. Se uma forma nativa faltar, esta fase falha antes de interatividade.

## Contrato de autoria

| Forma | Tipo/contrato | Rejeição |
|---|---|---|
| Elemento | nome literal da spec de `html-auy` | nome interpolado, elemento customizado sem registro |
| Atributo calculado | `(expr)` com `Href`, `Src`, `Alt`, `AttrVal`, `CssIdent` | `String`, `&str`, URL arbitrária |
| Atributo enumerado | `"post"`, `"module"` quando a spec declara enum | literal fora do enum |
| Texto | `Msg`, `Text`, `SemanticNode` | `String`, `Display` livre |
| Fluxo | `@if`, `@else if`, `@else`, `@for`, `@match` | `while`, `loop`, `await`, I/O |
| Componente | `ArticleCard props(title: title, href: href)` | props por array associativo/spread, abreviação |
| Componente com filhos | `Panel props(dense: true) { … }` | filhos como `String`/`Html` cru |
| Slot | `slot(head)`, `slot(main)` | slot dinâmico por nome calculado |
| Campo | `Field`, `Label`, `Caption`, `FocusRegion` | `<label>` escrito à mão sem vínculo |
| Semântica | `SemanticNode` + `ProjectionKind` | `a11y.*` paralelo, modo acessível |

`Page` de `html-auy` continua dona de `<html>`, `<head>`, `<body>`, skip link, região viva e
`<main>`. A macro nunca emite documento completo; ela produz `Markup` para composição.

### Base comum e configuração mutável

O shell é o template-base do sistema: `PageMeta`/`SeoInput` trazem overrides por página e
`SeoDefaults`/`SiteDefaults` trazem o fallback. Valores mudam em runtime **do sistema**, nunca dentro
da macro: admin/deploy publica snapshot versionado, composition root resolve, view recebe dado
imutável. `theme`, `locale` e `config_version` são dimensões fechadas de cache. Blocos pré-moldados
são `BlockId`/`BlockSpec` registrados e validados no root; a AST escolhe variantes compiladas, não
interpretadas. Ver [`../design/22-reflexoes-de-composicao.md`](../design/22-reflexoes-de-composicao.md).
Conteúdo de rich editor entra pelo mesmo caminho: Tiptap/ProseMirror `getJSON()` vira `ContentDoc`
validado no publish e é injetado como `Block::RichText` ou `slot(main)`; nunca `getHTML()` como
markup cru. Ver §5 de [`../design/22-reflexoes-de-composicao.md`](../design/22-reflexoes-de-composicao.md).

## Arquivos

```text
crates/template-auy/src/prelude.rs        # reexports nomeados: Msg, Text, Href, Alt, Field...
crates/template-auy/src/component.rs      # Component/Props, chamada com filhos tipados
crates/template-auy/src/slot.rs           # SlotName, Shell, slot vazio → None
crates/template-auy/src/config.rs         # ViewConfig: locale/tema/preset/preferências como valores
crates/template-auy/tests/composition.rs  # página real composta
crates/template-auy/tests/semantic_exhaustive.rs
crates/template-auy/tests/ui/config_shape.rs
```

## Escada de flexibilidade

`strict → policy → dynamic`:

- `strict` é default e é o único modo em HTML público/cacheável.
- `policy` exige nome, dono, allowlist versionada, erro estruturado e teste de remoção.
- `dynamic` fica só no composition root e deve reduzir a plano estrito antes da emissão.
- Configuração escolhe **valores** (locale, moeda, fuso, tema, preferências, widgets, assets), nunca
  `#[cfg]`, feature ou condicional que mude a API pública ou a estrutura compilada.
- Nenhuma forma flexível introduz nonce, sessão, relógio, id aleatório, `HashMap` ou URL livre na
  decisão de bytes.

## Caso de uso de aceite

Uma página que combine: shell com `slot(head)` e `slot(main)`, título e parágrafo vindos de `Msg`,
lista de artigos com `ArticleCard props(title: title, href: href)`, condicional `@if`, campo com `Field`/`Label`,
`SemanticNode` para o resumo, e `SeoData` determinístico. Ela deve:

1. compilar sem aviso;
2. produzir golden de AST, código e bytes estável;
3. falhar em compilação se `String` aparecer como texto ou `href`;
4. manter a folha `a11y` de `css-auy` intacta;
5. não conter `<script>` inline nem `style=` escrito à mão.

## Testes

- `composition.rs`: caso de uso acima, com `insta`/golden de bytes.
- `semantic_exhaustive.rs`: toda `ProjectionKind` tem projetor; `SemanticNode` é a única base.
- `config.rs`: duas configurações diferentes mudam **valores** no HTML, não a forma compilada; a API
  pública é idêntica.
- `ui/config_shape.rs`: `#[cfg]`/feature para trocar tema não compila como mecanismo de view.
- `ui/slot_wrong.rs`: slot por nome calculado falha com span.
- `ui/parallell_a11y.rs`: campo `a11y.*` paralelo falha `api.removed`.

## Gates

| Gate | Condição de falha | Status | Ativação |
|---|---|---|---|
| `template.semantic_base` | significado projetado fora de `SemanticNode` | derivado | ativo em F3 |
| `template.no_raw_html` | `Raw`/`\|safe`/`From<String>` reaparece | derivado | ativo em F3 |
| `template.config.values_only` | configuração muda estrutura, API ou `#[cfg]` | derivado | ativo em F3 |
| `composition.shell_only` | `<html>`/`<head>`/`<body>` escritos na view | derivado | ativo em F3 |
| `slot.empty_no_wrapper` | slot vazio emite elemento wrapper | derivado | ativo em F3 |
| `a11y.field` | `Field` sem `Label`/legenda/relevância derivada | candidato | ativo em F8 com evidência de auditoria |
| `seo.graph` | `@graph` ausente ou não determinístico | candidato | ativo em F6 com golden de SEO |

## Teste de remoção

| Gate | Remoção | Diferença esperada |
|---|---|---|
| `template.semantic_base` | aceitar `String` como base de projeção | `semantic_exhaustive.rs` perde o caso negativo |
| `template.config.values_only` | trocar `ViewConfig` por `#[cfg(feature = "theme")]` | `ui/config_shape.rs` passa a compilar |
| `composition.shell_only` | permitir `<html>` na macro | golden de página ganha documento duplicado |
| `slot.empty_no_wrapper` | sempre emitir `<div>` de slot | golden muda; DOM ganha wrapper vazio |

## DoD

- [ ] Caso de uso de aceite compila e gera golden estável duas vezes.
- [ ] `Msg`, `Text`, `SemanticNode`, `Href`, `Alt`, `CssIdent`, `Field`, `Label` e `FocusRegion`
      são os únicos caminhos de interpolação e campo.
- [ ] `Page`/`Shell` continuam fora da macro; nenhum documento é emitido por `view!`.
- [ ] Configuração muda só dados; nenhuma feature muda API ou estrutura compilada.
- [ ] Folha `a11y` de `css-auy` não pode ser desligada pelo template.
- [ ] `template.no_raw_html`, `template.semantic_base` e `template.config.values_only` com testes
      positivos e negativos.

Adições das skills locais ([`10-skills.md`](10-skills.md) §3.1): links, campos, mídia e documento
base pertencem a `html-auy`; a template só projeta os tipos existentes. Aqui entram apenas a
rejeição de string/HTML cru e o golden de chamada do shell.

## Próxima etapa

[`05-interatividade-e-partials.md`](05-interatividade-e-partials.md) — formulários, `Operation`,
`ServerFn`, partials e swap fechado, sem segunda engine.
