# 12 — Conteúdo de terceiros: absorver sem autorizar

> A engine precisa de ao menos uma forma de integrar HTML de terceiros. A forma padrão é
> `<iframe>` estrito; markup cru é exceção com tipo, dono e auditoria.

## 1. Princípio

Conteúdo de terceiros é **dado hostil**, mesmo quando confiável:

```text
bytes recebidos  →  ExternalHtml  →  política de renderização  →  saída isolada
```

Nada nesse caminho pode:

- escolher verbo, rota, asset, permissão ou cache;
- virar `SemanticNode` sem reexecução de auditoria;
- entrar em golden de conteúdo público;
- herdar CSP do documento pai quando puder ser isolado;
- ser reescado como "seguro porque veio de fonte conhecida".

## 2. Forma padrão: iframe estrito

`ExternalFrame` é um primitivo de `html-auy` (tarefa H7):

```rust
ExternalFrame::new(
    Src::trusted_url(...),
    Title::new(M::ThirdPartyWidget),
    Sandbox::minimal(),
    ReferrerPolicy::NoReferrer,
)
```

Contrato mínimo:

| Atributo/política | Regra |
|---|---|
| `sandbox` | o menor conjunto possível; nunca `allow-scripts` + `allow-same-origin` juntos |
| `title` | obrigatório e descritivo; acessibilidade não depende de texto fora do frame |
| `referrerpolicy` | `no-referrer` por padrão |
| origem | separada quando possível; self-host apenas se o terceiro permitir e a política for estável |
| altura | explicitamente reservada para evitar CLS |
| cache | herda decisão da página, nunca resposta opaca cacheada cegamente |
| comunicação | nenhum script sem contrato nomeado e allowlist |

O iframe é a recomendação padrão porque limita dano sem exigir que a engine confie em parser de
HTML hostil nem reimplemente sanitizador.

## 3. Forma alternativa: renderer registrado

Quando o conteúdo precisa participar do layout e não pode ser isolado:

```rust
let policy = RenderPolicy::new(
    "editor-basic",
    "richtext",
    "editor-basic/1",
    "mudança de schema ou sanitizador",
)?;
let registry = RenderRegistry::new().register(policy, render_editor)?;
let trusted = registry.render("editor-basic", ExternalHtml::new(bytes))?;
```

- `registry` é injetado pelo composition root; a macro não o conhece.
- `TrustedMarkup` só é construído por renderer registrado, nunca por `From<String>`.
- `RenderPolicy` é struct fechada com nome, dono, versão de allowlist e gatilho de reavaliação; `RenderRegistry` é a única porta que produz `TrustedMarkup`.
- O renderer roda antes da emissão do HTML e falha com erro estruturado, não com warning.
- O resultado entra em `view!` como tipo explícito, distinto de `Msg`/`Text`.

## 4. O que é proibido

- `Raw`, `|safe`, `From<String>` para markup.
- `{!! !!}` automático traduzido de Blade.
- Confiança por origem, domínio ou presença de HTTPS.
- Sanitização implícita no gerador de template.
- Injeção de `<script>` inline para conversar com o frame.
- Cache de resposta opaca sem CORS legível e política nomeada.

## 5. Riscos residuais

| Risco | Mitigação | Limite |
|---|---|---|
| quebra visual do iframe | altura reservada, `title`, fallback textual | não elimina diferença de layout |
| comunicação postMessage | allowlist de origem e formato de mensagem | continua dado hostil |
| markup sanitizado incompleto | allowlist versionada e testes com fixtures hostis | nenhum sanitizador é prova de segurança |
| SEO do conteúdo terceiro | não participa de `@graph` nem canonical | se precisar indexar, publique conteúdo próprio |
| PII no terceiro | `referrerpolicy`, sem cookies por padrão | destino ainda é responsabilidade do consumidor |

## 6. Prova planejada

- `trybuild`: `ExternalHtml` direto em posição de texto falha.
- `trybuild`: `TrustedMarkup` sem renderer registrado falha.
- Golden: `ExternalFrame` emite `sandbox`, `title` e `referrerpolicy` na ordem canônica.
- Teste de política: `allow-scripts` + `allow-same-origin` juntos falham.
- Teste de cache: página com frame não ganha nonce, sessão ou identificador aleatório.
- ADR de ameaça antes de qualquer `RenderPolicy` nova.

## Limites

- Nenhum renderer, sanitizador ou iframe foi implementado neste planejamento.
- Iframe estrito é recomendação de arquitetura, não prova de resistência a ataque real.
- Este documento não autoriza mudança no public-v7; descreve a porta necessária a um novo projeto.
