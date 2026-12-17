# 22 — Importador de legado

> Ferramenta de migração, não núcleo. O crate `template-auy-import` é `publish = false`;
> nenhuma regra daqui muda o contrato público de `template-auy`.

## 1. Problema

Uma página legada chega como HTML capturado, com tags desconhecidas, atributos
arbitrários, inline e estrutura corrigida pelo parser do navegador. O núcleo não pode
aceitar esse material: `Markup` não nasce de `String` e o vocabulário é fechado
([00-principios](00-principios.md), [12-conteudo-terceiros](12-conteudo-terceiros.md)).

O importador existe para fazer a única coisa que o núcleo não faz: **traduzir** o
legado para os tipos do `html-auy`, registrando tudo o que não foi possível traduzir.

## 2. Fronteira

```text
HTML legado (dado hostil)
        │
        ▼
template-auy-import  ──▶  View (Markup tipado) + ImportReport
        │
        ▼
template-auy / html-auy  ──▶  Page / Rendered
```

- O importador é o único crate que conhece o parser HTML de terceiro.
- A saída de markup é sempre `html_auy::Markup`, construída por `html!`.
- Nunca há `Raw`, `From<String>` para `Markup` nem reemissão de tag desconhecida.
- O crate não abre rede, arquivo, ambiente ou relógio.

## 3. Invariantes

1. **Allowlist fechada.** Só elementos e atributos mapeados explicitamente são emitidos.
2. **Sem default perigoso.** `img` sem `alt` não vira decorativa: é descartada e reportada.
3. **URL tipada.** `href`/`src` passam por `Href`, `LUrl` ou `Src`; `javascript:` e `data:`
   nunca entram.
4. **Inline é política.** `<script>`/`<style>` só entram com `LegacyPolicy`; sem ela são
   descartados com aviso e nunca executados pelo importador.
5. **Limites explícitos.** Profundidade e número de nós têm teto; o excesso trunca e
   reporta, nunca estoura a pilha.
6. **Determinismo.** A ordem é a do documento; não há `HashMap`, relógio ou aleatoriedade.
7. **Relatório rico.** Cada descarte tem código, elemento, ação e próximo passo; avisos
   repetidos são agregados, contagens permanecem.
8. **Saída selada.** `Imported` não tem construtor público; só o importador o produz.

## 4. Superfície

```rust
Importer::new()
    .policy(ImportPolicy::new())
    .legacy(LegacyPolicy::hash(...)?)
    .import(&html)?  // Imported

imported.view();      // View
imported.metadata();  // ImportMetadata (dados, não markup)
imported.report();    // ImportReport
```

`ImportPolicy` controla desconhecidos (`Unwrap` padrão, `Drop`, `Error`), profundidade
e orçamento de nós. `ImportMetadata` guarda `title`, `lang`, `description` e `canonical`
como dados validados; o consumidor os converte em `Text`, `Lang` ou `Href`.

## 5. Garantias de compilação

- `html!` valida elemento, atributo e tipo em cada braço do mapeamento; listas dinâmicas usam
  `html_auy::List`, que é dono das tags.
- `Markup`, `View`, `AssetPlan`, `CachePlan` e `SeoData` são os únicos tipos de saída.
- `trybuild` prova que `Imported` não é construível fora do crate e que `Markup` não é
  `String` nem aceita `String` como fonte.
- O parser de terceiro fica no importador; `template-auy` não o ganha e `html-auy` o mantém
  apenas na feature `audit`.

## 6. Bateria de testes

| Camada | Prova |
|---|---|
| unidade | cada elemento, atributo, URL, inline e metadado |
| golden | documento representativo → bytes exatos + relatório |
| propriedade | qualquer `String` não entra em pânico; a saída reparseia; sem `script`/`style` por padrão |
| determinismo | duas execuções → mesmos bytes e mesmos avisos |
| limites | aninhamento profundo e orçamento pequeno truncam sem estourar |
| segurança | `javascript:`, `data:`, `img` sem `alt`, tag desconhecida |
| compilação | `trybuild` para construtor selado, `Markup` ≠ `String`, fonte não-`Markup` |

## 7. Não objetivos

- Não é sanitizador de conteúdo hostil em produção; é ferramenta de migração com
  allowlist versionada.
- Não preserva identidade byte a byte do HTML original.
- Não implementa formulários, tabelas complexas, SVG/MathML ou scripts de terceiro.
- Não substitui auditoria humana nem o `audit` do `html-auy` no documento final.

## 8. Riscos residuais

| Risco | Mitigação | Limite |
|---|---|---|
| texto legado com semântica ruim | importador preserva texto e reporta estrutura | julgamento humano continua |
| atributos perdidos | relatório agregado por nome | consumidor decide o que declarar de novo |
| inline mantido | `LegacyPolicy` + CSP no relatório | hash/nonce correto é responsabilidade do chamador |
| parser html5ever como dependência | só no crate de ferramenta, nunca no núcleo | atualização exige revisão de CVE |
