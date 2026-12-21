# Dossiê de referência

Repositórios pinados em `_ref/`, inventário em [`CORPUS.md`](CORPUS.md). As trilhas abaixo
descrevem mecanismos observados no código, não recomendações isoladas:

- `rust-compiled/` — Askama, Tera, MiniJinja, Handlebars-Rust, Liquid-Rust.
- `js-compiled/` — JSX/React, EtaJS, Vento, Pug.
- `dynamic-interpreted/` — Jinja, Nunjucks, Liquid, Mustache, Handlebars.
- `server-native/` — Blade, Go templates, Razor, Thymeleaf, Twig.
- `interactivity/` — HonoJS, HTMX4, AlpineJS, Leptos: formulários, partials, reatividade e segurança.
- [`91-nucleo-minimo.md`](91-nucleo-minimo.md) — fechamento: modelos aceitos e rejeitados,
  teste de suficiência e orçamento da spec.
- [`92-sintese.md`](92-sintese.md) — eixos 1–6 e matriz final de adoção, ligando o dossiê ao `docs/design/`.
- [`MAXIMA-AUDIT.md`](MAXIMA-AUDIT.md) — contagens reproduzíveis do checkout public-v7 que originou a demanda.
Verificação mecânica (evidência externa; não é gate de contrato do módulo
nem roda no CI sem o corpus `_ref/`), da raiz do repositório:

```bash
python3 docs/ref/verify_dossier.py
```

O verificador confere cabeçalho, seção `## Limites`, resolução de toda citação
`_ref/<sistema>/<arquivo>:linha`, intervalo da linha, presença do sistema no corpus e
literalidade dos trechos de código que seguem uma citação.

## Limites

Nenhuma afirmação de mecanismo está neste índice; cada trilha registra suas próprias lacunas.
