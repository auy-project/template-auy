# Ambiente de prova do template-auy

Servidor HTTP mínimo em `std` (sem framework e sem dependência de rede) que demonstra a
superfície do `template-auy` e da família `auy`. O dado muda por request; a forma compilada não.

```bash
cd examples
make show     # sobe o servidor e tenta abrir o navegador
make serve    # só sobe em http://127.0.0.1:8080
make html     # exporta o HTML final de todas as rotas para out/
make test     # testes de composição das páginas
```

## Rotas e o que cada uma demonstra

| Rota | Aspecto |
|---|---|
| `/` | `view!` básico, elementos, atributos tipados, listas |
| `/spa` | formulários com `Form`, parciais e um cliente mínimo que troca regiões sem VDOM |
| `/multi`, `/multi/about`, `/multi/contact` | múltiplas páginas com a mesma base e base aninhada |
| `/dynamic` | dados em runtime: contador e lista mudam por POST com `303` |
| `/table` | tabela estrutural: `caption`, `scope`, seções, filtro |
| `/form` | `Field`, `FieldState`, CSRF, `ServerFn`, `Operation`, `Path`, `Permission`, `Action` |
| `/assets` | `AssetManifest`, `AssetPlan`, `CachePlan`, ETag, `Vary`, CSP e `Rendered` |
| `/integration` | `JsonForScript`, `ExternalFrame` com sandbox e `Img` com hints modernos |
| `/agent` | confirmação de efeito do agente com CSRF e id opaco |
| `/raw?path=/spa` | o HTML final, como texto |
| `/assets/spa.js`, `/assets/auy-mini.js`, `/assets/app.css` | clientes e folha servidos como assets externos |

`make html` grava `index.html`, `spa.html`, `multi.html`, etc. em `out/`.

## Notas de desenho

- O servidor usa `std::net` e threads; não há runtime async nem framework HTTP.
- Toda resposta `200` leva `ETag` SHA-256 e `Cache-Control: no-cache`; `If-None-Match` responde
  `304` e `HEAD` é aceito sem corpo.
- O estado é `Mutex<AppState>`: itens e contador mudam, a AST não.
- O cliente SPA só faz `fetch` e troca `innerHTML` do alvo; nenhuma expressão é avaliada.
- O formulário usa `Form::open`, então CSRF e método vêm do tipo, não de string solta.
- A tabela usa `Table`/`HeaderCell`/`DataCell` do `html-auy`: legenda obrigatória, `scope` e
  `headers` quando há span.
- A folha é gerada em compilação pelo `css-auy` (`css_static!`) e servida com ETag; `app.css` e
  `spa.js` levam `integrity` SRI calculado dos bytes servidos.
- O workspace é próprio (`[workspace]`), então não entra no workspace da biblioteca.

## Limites

O ambiente é uma prova de superfície, não um produto: não há autenticação real, persistência,
TLS, limite de conexões ou proteção CSRF de servidor. O token é fixo e o servidor escuta só em
`127.0.0.1`.
