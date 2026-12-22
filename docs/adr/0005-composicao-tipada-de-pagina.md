# ADR 0005 — Composição de página em `TemplatePage` com regiões tipadas

- **Status:** aceito
- **Dono:** st-all-one
- **Data:** 2026-12-21

## Contexto

O consumidor podia compor `view!` + `Page`, mas regiões como header/footer vinham como `Markup`
produzido fora da AST de template; scripts externos de concatenação podiam colar markup sem
passar pela validação de `html-auy`. Assets por posição (head vs body) e posse do `h1` do shell
também não tinham um tipo de composição que recusasse conflitos em compilação.

## Decisão

- `TemplatePage` compõe `main` e as quatro regiões (`header`, `before_main`, `after_main`,
  `footer`) como `View` tipadas; a presença de cada região é um parâmetro `const` booleano, então
  definir a mesma região duas vezes não compila.
- `TemplatePage::finish` delega a emissão exclusivamente ao `html_auy::Page`, atualiza assets por
  posição (o plano precisa ser estrito e conter toda chave declarada) e recusa com
  `TemplatePageError` conflito de região, conflito de posição, asset ausente ou `h1` duplicado/em
  região.
- `View` do `template-auy` ganha `h1_count` derivado da AST e `has_single_h1()`. O `h1` do shell só
  é suprimido quando o `main` declara exatamente um `h1`; ausência mantém o `h1` do shell.
- `html-auy` expõe extensões mínimas para o shell: `View::with_own_heading`/`owns_heading`,
  `ShellData::main_id`, `ShellData::body_assets`/`replace_body_assets` e leitura das regiões.

## Alternativas

1. Manter composição por `Markup::concat` no consumidor: rejeitada; sem tipo de região, asset ou
   posse do `h1`, o erro aparece só no HTML final.
2. Criar motor próprio no `template-auy`: rejeitada; duplicaria emissor de documento e quebraria a
   invariante de `html_auy::Markup` como único emissor.
3. Validar regiões só em runtime no adaptador: rejeitada; região duplicada e `h1` inválido devem
   falhar antes de publicar.

## Consequências

Consumidores reais deixam de precisar de scripts de concatenação de HTML; a composição tipada está
coberta por testes positivos, negativos e `trybuild`. Regiões dinâmicas que não nasçam de `view!`
continuam possíveis apenas via `Markup` produzido por `html-auy`, nunca por `String`.

## Revisão

Reabrir se `template-auy` deixar de emitir HTML via `html-auy` ou se o modelo de regiões do shell
mudar.
