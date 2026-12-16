# F7 — Release, minificação medida e paridade

> **Entrada:** F6 verde. **Saída:** ferramenta de build fora do workspace, manifesto determinístico,
> minificação opcional medida e modo `parity` para migração incremental.
> Decisões: D8, D9 em [`../design/02-decisoes.md`](../design/02-decisoes.md).

## Objetivo

Otimizar transporte sem tocar na verdade canônica. HTML canônico é a fonte; compactação é build;
minificação só entra quando medição mostrar ganho e equivalência DOM/AIOA for provada. Ofuscação
não existe.

## Ferramenta, não quarto crate

```text
tools/template-auy-release/     # binário de build, fora de [workspace]
  Cargo.toml                    # pacote isolado da ferramenta, fora de [workspace]
  manifesto.toml                # hashes, ordem, SRI — sem timestamp/path absoluto/id aleatório
  minify.rs                    # opcional, perfil "minified"
  compress.rs                  # .br/.gz determinísticos
```

A ferramenta não tem `token` em `MODULE.md`, não entra em `[workspace].members`, não é dependência
de `template-auy`, nunca roda em request e nunca decide cache de página. Ela lê golden canônico e
emite artefatos versionados.

## Perfis

| Perfil | Regra | Gate |
|---|---|---|
| `canonical` | default; bytes do golden, ETag `sha256` | `template.canonical_bytes` |
| `minified` | opcional; só no build; equivalência DOM/AIOA provada; ETag próprio estável | `parity.dom` + `response.canonical` |
| `compressed` | `.br`/`.gz` no build; `Vary: Accept-Encoding` no adaptador | `cache.canonical` |
| `obfuscated` | removido do escopo (D9) | nenhum |

Nenhum perfil é escolhido por request, sessão, locale ou relógio. Minificação por request fragmenta
ETag/FPC e esconde defeito: não existe.

## Modo `parity` (demanda r-frotas)

`parity` é extensão do consumidor com fixtures congeladas, não promessa do crate:

1. ler DTOs Rust existentes sem exigir `Display`/`Serialize` novo em cada struct;
2. preservar nomes de template por módulo e migrar uma rota por vez;
3. `parity.bytes` reproduz fixtures escolhidas quando o baseline é estável;
4. `parity.dom` compara DOM normalizado em shadow render ao lado de Askama;
5. `JsonForScript<T>` substitui `|json|safe`, `CsrfField` substitui token solto, tipo confiável
   único substitui `|safe`;
6. `pt-BR`, `America/Sao_Paulo`, decimais, datas e ordem de coluna são dados do consumidor, não
   regra do crate;
7. auditoria por rota conta `<script>` inline, `style=`, `|safe`, `on*`, `javascript:` e `write!`;
   o relatório é evidência, não gate de produto.

Se whitespace legado, `style=` inline ou `<script>` inline impedirem bytes idênticos, o modo `parity`
limita-se a DOM normalizado com ADR — `template.canonical_bytes` não é relaxado.

## Manifesto

```toml
# tools/template-auy-release/manifesto.toml (gerado; nunca editado à mão)
[assets]
"app.entry" = { url = "/assets/app.9f3c1a.js", sha384 = "...", order = 1, crossorigin = "anonymous" }
[html]
canonical = { sha256 = "...", bytes = 48123 }
minified = { sha256 = "...", bytes = 39770, parity = "dom" }
```

Sem timestamp, caminho absoluto, id aleatório, bucket flutuante ou `latest`. Regeneração é
explícita; diff de manifesto sem diff de fonte é erro.

## Testes

- `release.rs`: duas execuções da ferramenta produzem manifesto byte-idêntico.
- `minify.rs`: golden canônico e minificado; DOM normalizado equivalente; `<pre>`/`<textarea>`
  preservados.
- `compress.rs`: `.br`/`.gz` determinísticos para o mesmo input.
- `parity.rs`: fixtures escolhidas do baseline; byte parity quando possível, DOM parity quando ADR.
- `budget.rs`: orçamento de bytes é teste de tamanho, não benchmark de tempo de parede.
- `no_runtime.rs`: nenhuma dependência de release tool em `[dependencies]` das três crates.

## Gates

| Gate | Condição de falha | Status | Ativação |
|---|---|---|---|
| `response.canonical` | minificação muda ETag por request ou golden diverge | candidato → ativo | promovido nesta fase com perfil medido |
| `build.deterministic` | manifesto muda entre execuções | derivado | ativo em F7 |
| `parity.dom` | DOM normalizado diverge do baseline na rota migrada | candidato | ativo por ADR de rota, nunca global |
| `parity.bytes` | bytes divergem quando a ADR prometeu byte parity | candidato | ativo por ADR de rota |
| `minify.measured` | perfil entra sem medição de ganho e equivalência | candidato | ativo só se `minified` for produzido; caso contrário permanece candidato |
| `no.obfuscation` | perfil `obfuscated` reaparece | derivado | ativo em F7 |

## Teste de remoção

| Gate | Remoção | Diferença esperada |
|---|---|---|
| `build.deterministic` | inserir timestamp no manifesto | diff entre execuções; teste falha |
| `parity.dom` | desligar comparação de DOM | divergência de markup legado passa despercebida |
| `response.canonical` | minificar no adaptador por request | ETag muda por request; golden perde estabilidade |
| `no.obfuscation` | criar perfil que renomeia classes/ids | teste de API falha; A11y e cache fragmentam |

## DoD

- [ ] Ferramenta de release fora do workspace, sem dependência das três crates.
- [ ] Manifesto byte-idêntico em duas execuções; sem timestamp/path/id/flutuante.
- [ ] Perfil `minified` só com medição e equivalência DOM/AIOA anexadas; ausência de ofuscação.
- [ ] `parity` por rota, com ADR e fixtures; nenhum relaxamento de `template.canonical_bytes`.
- [ ] Gates candidatos permanecem candidatos até ADR de rota; `response.canonical` promovido;
      `minify.measured` só ativo se o perfil `minified` for produzido e medido.

## Próxima etapa

[`09-aceite.md`](09-aceite.md) — aceite final do protótipo com verificação dupla e evidência humana
quando necessário.
