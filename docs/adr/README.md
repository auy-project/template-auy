# ADR — template-auy

Decisões operacionais e de contrato vigentes. O registro histórico do desenho (D1…D20) continua em
[`../design/02-decisoes.md`](../design/02-decisoes.md). Em divergência, prevalescem
[`../../MODULE.md`](../../MODULE.md) e a ADR vigente.

| ADR | Decisão | Status |
|---|---|---|
| [`0001-gate-report-runner.md`](0001-gate-report-runner.md) | runner `repo` emite `gate-report/1` e não oculta pendências | aceito |
| [`0002-css-fora-da-superficie.md`](0002-css-fora-da-superficie.md) | `css-auy` fora da superfície; classes via `html_auy::Class` | aceito |
| [`0003-release-e-pacotes.md`](0003-release-e-pacotes.md) | publicação ordenada e tarballs com licença/changelog | aceito |
| [`0004-file-length-baseline.md`](0004-file-length-baseline.md) | dívida legada rastreada de arquivos > 500 linhas | aceito |
| [`0005-composicao-tipada-de-pagina.md`](0005-composicao-tipada-de-pagina.md) | `TemplatePage` compõe regiões tipadas com assets e `h1` validados | aceito |
| [`0006-upload-nostore-e-reexports.md`](0006-upload-nostore-e-reexports.md) | Upload multipart, `CacheClass::NoStore` e reexports de `Accept`/`UploadMethod`/mídia | aceito |
| [`0007-integracao-html-auy-0.4-autenticacao.md`](0007-integracao-html-auy-0.4-autenticacao.md) | Integração com `html-auy` 0.4.0: autenticação de campo, `status_id` e reexports do prelude | aceito |
| [`0008-reexports-e-atributos-literais.md`](0008-reexports-e-atributos-literais.md) | Reexport de `html_auy`, prelude completo, literais em `href`/`src` e atributos hifenizados em `view!` | aceito |

## Regras de ADR

- Mudança de gate, contrato público, superfície, feature, release ou adoção entra nesta pasta no
  mesmo diff que a decisão.
- Cada ADR registra dono, data, status, contexto, decisão, alternativas, consequências e gatilho de
  revisão; nenhuma ADR autoriza relaxar lint de segurança sem motivo ligado ao diff.
- `python3 tools/check_adr.py` falha se uma ADR versionada não estiver indexada aqui.
