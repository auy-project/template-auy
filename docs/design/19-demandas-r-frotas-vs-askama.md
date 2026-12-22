# 19 — O que template-auy precisaria para ser mais adequado que Askama no r-frotas

> Análise de demanda, não proposta de migração. O projeto `r-frotas` está em fase de paridade com
> baseline congelado; qualquer mudança de engine exigiria ADR e fixtures novas. Os números abaixo
> foram lidos do workspace em 2026-12-15 e não são benchmarks.

## 1. O que o r-frotas usa hoje

O consumidor real tem:

- `askama 0.16.1` com `features = ["serde_json"]` em `crates/web/Cargo.toml`;
- 76 arquivos `.html` em `crates/web/templates/`;
- 65 structs com `#[template(...)]` e 140 referências a `askama::Template` em código;
- ~150 chamadas `.render()` e 1.249 usos de `{{ }}`/`{% %}` nos templates;
- 94 `<form>`, 39 `method="post"`, 184 referências a `csrf_token`;
- 1.061 aberturas de `<script>` e 426 atributos `style=`;
- 550 referências a DataTables/Select2/typeahead;
- 8 usos de `|safe`, incluindo JSON em `<script>` e HTML sanitizado em `<textarea>`;
- CSP em `Report-Only` com nonce por resposta (`security_headers.rs`);
- páginas privadas com `no-store` hoje no r-frotas e páginas públicas sem `ETag` de corpo;
- manifesto de 1.799 estáticos com SHA-256 (`static-manifest.json`);
- 50 páginas marcadas como diferentes no `.STAGING.md`, comparadas por DOM com `tools/ui-parity`.

Conclusão: o projeto não usa Askama apenas como "formatador de HTML". Ele usa Askama como costura de um legado DashLite/jQuery com dados Rust, CSRF, JSON em script e paridade DOM.

## 2. O que Askama já resolve bem

Askama hoje entrega:

- erro de compilação para struct/template e escape padrão de variáveis;
- integração Rust natural com DTOs existentes;
- herança (`extends`), `include`, `block` e filtro `json|safe`;
- custo de runtime pequeno e compilação AOT;
- manutenção de 76 templates por equipe que já domina o formato.

Qualquer substituição tem que manter essas propriedades. Se `template-auy` for apenas "mais tipado", não compensa: o custo de migração de 76 templates é alto.

## 3. Onde Askama não entrega vantagem suficiente para o r-frotas

| Dor observada | Askama hoje | O que template-auy precisaria fazer melhor |
|---|---|---|
| `\|safe` em JSON/HTML | permissão explícita e local, mas sem contrato global | `JsonForScript<T>` e um único `TrustedMarkup` opaco; nenhum `\|safe` textual |
| nonce CSP por resposta | nonce no middleware, não influi no corpo | `Script::external(...)` com hash e sem nonce; body cacheável |
| `ETag`/`304` de página pública | não há ETag de corpo | `ETag sha256` derivado do AST canônico |
| FPC/CDN | hoje há `no-store` e `Cache-Control` esparso | `CachePlan` por `Operation`, com tudo declarado e estável |
| inline script/style (1.061 tag) | aceito como texto | política de asset externo; `Style` restrito e versionado |
| partial/fragmento | `{% include %}` e HTML manual | `PartialId` com mesmo AST do documento, `Swap` fechado |
| formulário e CSRF | token em meta/input, repetido 184 vezes | `Form<Op>` gera campo e declara mutação; middleware lê metadado |
| a11y | depende de autor lembrar `<label>`, `<th>`, foco | `Field`, `Table`, `Focus` como nós tipados |
| paridade DOM | golden HTML/fixtures já compensam | golden AST + golden HTML + `trybuild`; comparar com `tools/ui-parity` |
| build de 1.799 assets | manifesto externo verificado em runtime de servidor | `AssetPlan` compilado, hash automático e ausência em runtime |

O ponto decisivo: Askama compila **texto**, não **contrato de página**. No r-frotas, o HTML final depende de sessão, CSRF, scripts legados e middleware; a engine atual não sabe distinguir isso.

## 4. Requisitos concretos para superar Askama

### 4.1 Compatibilidade primeiro

1. Ler DTOs Rust existentes sem exigir `Display`/`Serialize` novo em cada struct.
2. Manter nomes de template por módulo e permitir migração incremental: uma rota por vez.
3. Produzir HTML **byte a byte idêntico** no modo `parity`, para as fixtures congeladas.
4. Manter `pt-BR`, `America/Sao_Paulo`, decimais `0.0000`, datas Joda e a ordem de colunas DataTables.
5. Rodar ao lado de Askama em modo shadow: renderizar ambos e comparar DOM normalizado antes de trocar.

### 4.2 Segurança e cache com contrato

1. `CsrfField` gerado por `Form<Operation>`; nenhum `csrf_token` solto em struct.
2. `JsonForScript<T>` serializa com escaping de `</` e `<`, substituindo `|json|safe`.
3. `TrustedMarkup` apenas para HTML sanitizado por renderer registrado (ex.: objeto de contrato); sem string crua.
4. `CachePlan`: `Public` → `public, no-cache` + `ETag sha256`; `Private` → `private, no-cache` + `ETag`; a engine emite metadado, o adaptador aplica. `no-store` é proibido em página navegável pelo contrato canônico da engine; resposta de upload/segredo efêmero usa `CacheClass::NoStore` (sem `304`).
5. Sem nonce no corpo: scripts externos com hash; CSP pode virar `enforce` sem quebrar `304`.
6. `AssetRef` resolve contra `static-manifest.json` em compilação e falha se hash mudar sem atualização.

### 4.3 Acessibilidade e legado

1. `Field`, `Label`, `Table`, `Caption`, `Button`, `FocusRegion` como tipos.
2. `DataTables` vira adapter com contrato: colunas, ordem, escaped JSON; não vira HTML livre.
3. Preservar classes DashLite necessárias à paridade, mas como tokens versionados, não `class="..."` arbitrário.
4. `Style` permitido apenas quando exigido pela fixture, com registrador e ADR.

### 4.4 Ferramental

1. Gerador de golden a partir das fixtures existentes; diff por DOM normalizado, não só string.
2. `trybuild` para erro de partial não registrado, campo fora do DTO, asset ausente e `|safe` proibido.
3. Comando de auditoria: contagem de `<script>` inline, `style=`, `|safe`, `on*` e `javascript:` por rota.
4. Medição antes/depois: tempo de compilação, tamanho do binário, TTFB, bytes HTML e latência de primeira página.

## 5. Onde a vantagem apareceria primeiro no r-frotas

Ordem recomendada, do menor para o maior risco:

1. **Transparência pública** — hoje já distingue `Cache::Publico`/`Privado`; é onde `ETag`, FPC e `CachePlan` pagam o custo.
2. **Login** — substituir o token volátil em meta e `<input>` por `CsrfField`, com menos repetição.
3. **Formulários administrativos** — `Field`, `Table` e `Operation` reduzem erros de label/CSRF.
4. **Relatórios/fragmentos gerados por `write!`** — substituem concatenação manual por AST.
5. **Dashboards/rastreamento** — só depois que `JsonForScript` e assets externos provarem CSP/ETag.

Não começar pelas 50 páginas divergentes: elas ainda estão resolvendo paridade de baseline.

## 6. Veredito

`template-auy` só será "mais adequado que Askama" para o r-frotas se entregar **três coisas que Askama não entrega hoje**:

1. corpo determinístico com `ETag`/cache/CDN e CSP sem nonce;
2. contratos tipados que eliminem `|safe`, `csrf_token` solto e concatenação `write!`;
3. migração incremental com paridade DOM byte a byte contra o baseline congelado.

Sem isso, Askama continua sendo a escolha racional: é menor, maduro e já integrado. Com isso, a diferença deixa de ser sintaxe e passa a ser **garantia de sistema** — exatamente o que o r-frotas precisa para sair do legado sem herdar seus pontos frágeis.

## Limites

- Nenhuma migração, benchmark ou build foi executado nesta análise.
- Números são contagens estáticas do workspace; não medem performance.
- Este documento não autoriza mudança no r-frotas nem no baseline.
