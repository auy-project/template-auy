# ADR 0006 — Upload multipart, `CacheClass::NoStore` e reexports para storage

- **Status:** aceito
- **Dono:** st-all-one
- **Data:** 2026-12-22

## Contexto

O fluxo de upload do storage precisa de um formulário nativo multipart na view, de uma resposta que
nunca seja armazenada em cache (resultado de upload ou segredo efêmero) e de acesso ao `Accept`
tipado e ao `UploadMethod` sem obrigar o consumidor a importar dois crates. `CacheClass` só tinha
`Public`, `Private`, `PartialGet` e `Mutation`; `Mutation` sugere `303` e não distinguia uma
resposta de upload que precisa de `no-store` sem `304`.

## Decisão

- `CacheClass::NoStore` deriva `Cache-Control: no-store` e `allows_304() == false`, como `Mutation`,
  mas nomeia respostas que não podem ser armazenadas por natureza (upload/segredo efêmero).
- `UploadMethod` é reexportado por `template-auy` (raiz e prelude), e o prelude reexporta `Accept`,
  `MediaSource` e `Mime` de `html-auy`; `Form::upload*` continua delegando bytes e CSRF ao
  `html-auy`.
- A receita de upload em `docs/usage/README.md` fixa a fronteira: formulário nativo vai para rota
  interna; URL assinada e `PUT` de bytes ficam no adaptador/`storage-auy`; a view não recebe URL
  livre, bucket ou `Request`.

## Alternativas

1. Reutilizar `CacheClass::Mutation` para upload: rejeitada; o nome induz o adaptador a tratar a
   resposta como mutação com `303` e não comunica que não pode haver cache algum.
2. Não reexportar `UploadMethod`/`Accept`: rejeitada; aumenta o atrito sem ganhar fronteira, pois
   os tipos já são de `html-auy` e o prelude já reexporta o vocabulário.
3. Criar um tipo `UploadForm` próprio da template: rejeitada; duplicaria `Form`/`Field` e violaria
   a regra de que bytes HTML são emitidos por `html-auy`.

## Consequências

O consumidor pode escrever o formulário de upload usando `template_auy::prelude::*` e escolher
`CacheClass::NoStore` para a resposta; `CacheClass` deixa de ser exaustivo para consumidores que
faziam match externo (bump minor 0.x). A adaptação de URL assinada continua no composition root.

## Revisão

Reabrir se o storage exigir formulário multipart direto contra domínio externo, se `CachePlan`
precisar de campos de upload ou se o prelude passar a esconder uma regra de segurança.
