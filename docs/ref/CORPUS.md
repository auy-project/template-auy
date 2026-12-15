# Corpus de referência — template-auy

Repositórios clonados em `_ref/` (shallow, `HEAD` pinado abaixo). Fontes de verdade para o dossiê:
o código nesses commits, não documentação de contexto ou versões publicadas posteriormente.

| Sistema | Origem | HEAD | Licença (detectada) | Arquivos |
|---|---|---|---|---|
| `HonoJS` | https://github.com/honojs/hono | `aa9467bcdbb4fc82e2b94c12d6d7cf2692c432d6` | MIT | 589 |
| `HTMX4` | https://github.com/bigskysoftware/htmx | `51c3e67bcedc5568b2a968b079888f13aedf4eb7` | 0BSD | 706 |
| `AlpineJS` | https://github.com/alpinejs/alpine | `5e024b4aa33a39cbbc3cafbf5d52cf2e3be2d040` | MIT | 340 |
| `Leptos` | https://github.com/leptos-rs/leptos | `d559fe37e6d66e9b7827191eb2cab04466654531` | MIT | 1676 |
| `EtaJS` | https://github.com/eta-dev/eta | `f1119dee575a28bc52a181d274cfe0e9e4a5f878` | MIT | 151 |
| `Askama` | https://github.com/askama-rs/askama | `a466e7f08c6cac48c211b36646421ff0bb14e889` | Apache-2.0 | 817 |
| `Blade` | https://github.com/laravel/framework | `3fa59abbd943a7a4746773738417ffdf5bcd3ecd` | MIT | 3573 |
| `GoTemplates` | https://github.com/golang/go | `0cb6e5d5691142178862b65e7ee4e0982c6dc0d5` | LICENSE | 16831 |
| `Handlebars` | https://github.com/handlebars-lang/handlebars.js | `13a7a679910d2adbfe7f6fad61ce8f98426b0378` | MIT | 173 |
| `Handlebars-Rust` | https://github.com/sunng87/handlebars-rus | `83f5d88746d96304c6ff6a5d1e289ffdc5f83c27` | MIT | 127 |
| `JSX-React` | https://github.com/facebook/reac | `fa6237977fa3684a9429f70b83694f3b63dbc0c7` | MIT | 7375 |
| `Jinja` | https://github.com/pallets/jinja | `5ef70112a1ff19c05324ff889dd30405b1002044` | LICENSE.txt | 136 |
| `Liquid` | https://github.com/Shopify/liquid | `3710c29d2c8b163fa4802b72b3c6425ff61c04d6` | MIT | 239 |
| `Liquid-Rust` | https://github.com/cobalt-org/liquid-rus | `e9ca373802c65476809cc0a96ab1fe4b0a45e51d` | MIT | 251 |
| `MiniJinja` | https://github.com/mitsuhiko/minijinja | `f42734b6e4458aa3bfc8c7b8a05ea4eb84f474db` | Apache-2.0 | 1247 |
| `Mustache` | https://github.com/mustache/mustache | `b015f866942a6eb45ce4d34009f2ba6ff16ce4c1` | MIT | 128 |
| `Nunjucks` | https://github.com/mozilla/nunjucks | `a3e90a92a1e38217bd9631f4cf60b010780d41a7` | LICENSE | 380 |
| `Pongo2` | https://github.com/flosch/pongo2 | `e6f088ea91bc2a4ea5af1d7e10717234108e1263` | MIT | 275 |
| `Pug` | https://github.com/pugjs/pu | `c323ed3e630b931bc04790efb509d34ac5927040` | ? | 948 |
| `Razor` | https://github.com/dotnet/aspnetcore | `cb0bd920bbe87d74d143dc42a1323f194ee75b17` | MIT | 17882 |
| `Tera` | https://github.com/Keats/tera | `4ad3cd3f078e73f091dedd0272539e6497a89059` | MIT | 701 |
| `Thymeleaf` | https://github.com/thymeleaf/thymeleaf | `b721edd42673cf87b41a32362d47655428831da4` | Apache-2.0 | 6179 |
| `Twig` | https://github.com/twigphp/Tw | `c7a9e141452aac46d7dabc7afabc5e2c00f63ad0` | LICENSE | 1305 |
| `Vento` | https://github.com/ventojs/vento | `98b7e65621ad8925f409f3da2759a529d346076b` | MIT | 146 |

## Critérios de seleção

1. **Mecanismo de compilação**: macro/parser → AST → código (Rust, JS, C#) versus interpretador de runtime.
2. **Fronteira de escape**: como cada sistema representa HTML cru, interpolação e extensões.
3. **Erro e diagnóstico**: momento em que o erro aparece e o que ele sabe sobre o template.
4. **Modelo de dados**: tipado estático, tipado dinâmico ou schema aberto.
5. **Adequação à família auy**: o que pode ser traduzido para `no_std`, determinismo, ausência de runtime e erro em compilação.

Escolhas fora do corpus: frameworks de UI com VDOM/hidratação e engines cuja contribuição se repete nas selecionadas.
