# ADR 0002 — CSS fora da superfície da template

- **Status:** aceito
- **Dono:** st-all-one
- **Data:** 2026-12-21

## Contexto

Documentos de desenho citavam `CssIdent`/`TwClass` e uma feature `document` com dependência de
`css-auy`, mas o crate não declarava essa dependência nem a feature, o prelude não os reexportava e
`html_auy::Class::of` não aceita tokens de `css-auy`. O exemplo normativo não compilava.

## Decisão

- `template-auy` depende apenas de `html-auy` (e das próprias macros) em runtime.
- Classes na view usam `html_auy::Class`, `ClassList` e `ClassToken`; o exemplo passa a usar
  `Class::new("card")` ou um enum do consumidor que implemente `html_auy::ClassToken`.
- `css-auy`, `CssIdent`, `TwClass`, `LayerOrder` e SRI de folhas continuam no crate de CSS e no
  composition root; não são reexportados como contrato da template.
- Uma integração opcional futura exige ADR própria, feature explícita, teste de compilação e
  atualização de `MODULE.md`/`public.contracts`.

## Consequências

- A promessa pública coincide com o código e com `prelude.rs`.
- O consumidor monta a folha em `css-auy`, resolve URL/SRI no root e passa apenas `Class`/`AssetKey`
  para a view.
- O gate `surface.exports` garante que novos reexports não apareçam sem contrato declarado.

## Revisão

Reabrir quando existir um tipo de integração CSS real aprovado pelos dois donos e um caso de uso
medido que justifique a dependência opcional.
