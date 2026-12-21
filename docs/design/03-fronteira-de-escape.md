# 03 — Fronteira de escape e autoridade

> Direção aprovada no planejamento. A regra de escape nasce do tipo, não da intenção do autor e não
> de uma inspeção de conteúdo no gerador.

## Conjunto fechado de posições

| Posição | Exemplo | Tipo que autoriza | Proibido |
|---|---|---|---|
| Texto de elemento | `p { msg }` | `Msg`, `Text`, `SemanticNode` | `String`, `&str`, marcação crua |
| Atributo comum | `alt=...` | `Alt`, `AttrVal` | string interpolada |
| Atributo de URL | `href=...` | `Href`, `LUrl` validado | URL absoluta arbitrária |
| Classe | `class=...` | `Class`/`ClassList` (html-auy) | lista livre de classes |
| Markup estruturado | `{component}` | componente tipado | `Raw`, `\|safe`, HTML pré-renderizado |
| Bloco Rust | `{ if cond { ... } }` | expressão que devolve valor tipado | I/O, relógio, id, caminho |

## Quem autoriza

```text
conteúdo do template  = dado
tipo do valor         = escolhe o escape
contrato do html-auy  = valida elemento, atributo e conteúdo-modelo
consumidor             = fornece valores e componentes; dono de I/O e efeitos
```

Nenhum texto dentro do template escolhe verbo, caminho, include, permissão ou escape. Um
valor que precisa de outro escape precisa de outro tipo, registrado no contrato.

## Rejeições

- `|safe`, `raw!`, `Raw`, `From<String>` para markup: nenhum deles entra na API.
- Interpolação dentro de nome de elemento ou atributo: erro de compilação com span.
- Caminho de arquivo em diretiva: não existe `include`, `extends` ou `import` por string.
- Detecção heurística de conteúdo "seguro": o gerador não inspeciona valor para decidir escape.

## Pergunta de exclusão

Quem precisa emitir HTML arbitrário vindo de terceiros fica de fora desta macro por decisão:
esse conteúdo precisa ser tratado como dado hostil, com tipo próprio e auditoria explícita no
consumidor. A resposta altera o contrato: não existe porta de markup cru.

## Prova planejada

1. `trybuild` com `String` em texto de elemento: falha com `escape.text.invalid`.
2. `trybuild` com `href` arbitrário: falha com `escape.url.invalid`.
3. `trybuild` com `Raw`: falha com `api.removed`.
4. Teste de golden: o mesmo template com valores diferentes produz escape idêntico por tipo.
5. Gate estático: nenhum `unsafe` e nenhum construtor público a partir de `String`.
