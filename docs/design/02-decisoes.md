# 02 — Decisões históricas

> Registro histórico D1…D20 do desenho. Decisões novas e gates vigentes ficam em
> [`../adr/README.md`](../adr/README.md); em divergência, `MODULE.md` e a ADR vigente prevalecem.
> Uma decisão nova não reescreve a entrada histórica.
> Formato: **D**ecisão, **C**ontexto, **A**lternativas, **C**onsequências, **R**evisitar.
> Status: protótipo executável; decisões revisadas contra o código e o aceite humano pendente.

---

## D1 — Três crates, núcleo sem proc_macro

- **Status:** aceita como direção (depende de protótipo para virar contrato de código).
- **Decisão:** `macros-core` → `macros` → `template-auy`, replicando a separação que já
  provou seu valor em `html-auy` e `css-auy`.
- **Contexto:** parser, AST e codegen precisam de teste unitário e golden sem envolver
  `proc_macro`.
- **Alternativas:** crate único (rejeitado: mistura regra linguística com ponte de compilação);
  dois crates (possível, mas a macro fica grande demais).
- **Consequências:** três publicações em ordem; MSRV e licença independentes mas coordenados.
- **Revisitar:** se o núcleo não justificar a separação no primeiro caso de uso real.

## D2 — Compilação em tempo de compilação, sem interpretador

- **Status:** aceita como direção (depende de protótipo para virar contrato de código).
- **Decisão:** a engine gera código Rust e não possui caminho de `render()` em runtime.
- **Contexto:** MAIA e a família auy tratam artefato como contrato; runtime de template
  introduz dados dinâmicos, erro tardio e dependência extra.
- **Alternativas:** AST interpretada como Jinja/Tera (rejeitada: erro e escape tardios);
  híbrido com cache (rejeitado: dois caminhos para a mesma verdade).
- **Consequências:** páginas são estáticas por construção; dados do consumidor entram como
  valores tipados na expressão gerada, não como contexto de render.
- **Revisitar:** só se surgir requisito provado de conteúdo desconhecido em compilação, com
  ADR nova e fronteira explícita.

## D3 — JSX como inspiração declarativa, não como modelo de dados

- **Status:** aceita como direção (depende de protótipo para virar contrato de código).
- **Decisão:** copiar a legibilidade de marcação aninhada e a distinção texto/expressão;
  rejeitar VDOM, hidratação, children opacos e spreads.
- **Contexto:** JSX otimiza árvores mutáveis de UI; a familía auy otimiza bytes determinísticos.
- **Alternativas:** JSX literal (rejeitado: exige runtime React); sintaxe pura de funções
  (mantida como escape, não como sintaxe principal).
- **Consequências:** a macro mapeia marcação diretamente para `html!`, sem intermediate
  runtime.
- **Revisitar:** se medição mostrar que a sintaxe declarativa não reduz custo frente a funções.

## D4 — Askama como inspiração de integração, não de escopo

- **Status:** aceita como direção (depende de protótipo para virar contrato de código).
- **Decisão:** adotar a separação template → código Rust → `Display`/escrita de bytes e o
  diagnóstico com span; rejeitar herança de arquivos, macros e include com caminho livre.
- **Contexto:** Askama prova que compilação AOT com tipos Rust é viável; sua fronteira de
  arquivo e herança abre autoridade que a tese proíbe.
- **Alternativas:** herança estilo Django (rejeitada: resolves caminho e composição em tempo
  de compilação sem contrato de autoridade); composição só por funções e componentes Rust
  (escolhida).
- **Consequências:** reutilização acontece em código Rust; Page/layout é composição explícita.
- **Revisitar:** se a repetição estrutural em páginas reais justificar um mecanismo de
  composição registrado e com dono.

## D5 — Escape por tipo, sem escape hatch

- **Status:** aceita como direção (depende de protótipo para virar contrato de código).
- **Decisão:** nenhum `Raw`, `|safe`, `raw!` ou construtor público a partir de `String`.
- **Contexto:** html-auy já garante isso no artefato final; uma macro que permitisse markup cru
  esvaziaria a garantia.
- **Alternativas:** escape hatch auditado (rejeitado por ora: criaria duas verdades de escape);
  componente tipado (escolhido).
- **Consequências:** conteúdo exótico mora no consumidor, com tipo próprio e auditoria própria.
- **Revisitar:** se houver caso real que o tipo não cubra; a decisão nova precisa de orçamento
  e sítio de escape explícito.

## D6 — Erro estruturado com span

- **Status:** aceita como direção (depende de protótipo para virar contrato de código).
- **Decisão:** todo erro de compilação carrega `code`, `message`, `reproduce`, `hint?`,
  `retryable?` e o span do nó da AST; o diagnóstico é acumulado em ordem fixa.
- **Contexto:** diagnóstico é parte do custo de contexto por decisão correta; erro que não
  aponta o trecho correto empurra o agente para tentativa e erro.
- **Alternativas:** primeiro erro apenas (rejeitado: aumenta iterações); logs em stderr
  (rejeitado: não é dado estruturado).
- **Consequências:** `trybuild` cobre o formato e o span; a macro não esconde erro do rustc.
- **Revisitar:** se a quantidade de erros acumulados poluir a saída; nesse caso, orçar no
  contrato, não silenciar.

## D7 — AST selada como fonte única de geração

- **Status:** aceita como direção (depende de protótipo para virar contrato de código).
- **Decisão:** parser produz `template-ast/1` imutável; um único `walk()` alimenta gerador de
  tokens, diagnóstico e golden. Um `kind` sem projetor falha `ast.exhaustive`.
- **Contexto:** a tese exige dado estruturado antes de valor quando há várias saídas ou
  auditoria; sem AST, cada saída reconstrói a regra.
- **Alternativas:** gerar tokens direto do parser (rejeitado: sem diagnóstico estruturado nem
  golden confiável); AST mutável com visitas (rejeitado: incerteza sobre qual passe alterou
  o nó).
- **Consequências:** custo de um contrato versionado e de uma bateria de testes de exaustividade.
- **Revisitar:** se a AST não tiver mais de uma saída nem necessidade de replay; nesse caso,
  gerar direto e registrar a saída da AST com decisão nova.

---

Referências de apoio: `../ref/`. Cada decisão aceita deve ganhar uma citação ao código de uma
engine quando aplicável, no texto da decisão, antes de sair do status `proposta`.

---

## D8 — Otimização de transporte é etapa de release, não da macro

- **Status:** aceita como direção (depende de protótipo e medição).
- **Decisão:** HTML canônico é a verdade; compressão no build sempre, minificação estável apenas
  quando medição mostrar ganho e equivalência DOM/MAIA for provada. Nenhuma minificação acontece
  em runtime.
- **Contexto:** `html-auy` proíbe minificação em runtime por `ETag` instável e perda de depuração;
  ADR-022 do Maxima também a descarta (bug histórico com comentários `//`) e confia em
  brotli/gzip. `ETag` é `sha256` dos bytes finais.
- **Alternativas:** minificar na macro (rejeitado: mistura contrato de artefato com transporte);
  minificar por request (rejeitado: fragmenta cache e esconde defeito); só gzip no edge
  (insuficiente: não cobre manifesto nem SRI).
- **Consequências:** ferramenta `template-auy-release`, golden de canônico e de minificado quando
  o perfil existir, teste de equivalência; custo adicional de build só no perfil medido.
- **Revisitar:** se medição mostrar que minificação não reduz bytes de forma relevante — nesse
  caso o perfil não entra em produção.

## D9 — Ofuscação removida do escopo

- **Status:** aceita.
- **Decisão:** não existe perfil `obfuscated`. Minificação estável no build, compressão
  determinística e cache por hash são suficientes; nenhum identificador HTML é renomeado.
- **Contexto:** HTML é contrato lido por navegador, tecnologia assistiva, CSS e auditoria.
  Renomear tag, atributo, classe, id, `data-*` ou ARIA degrada acessibilidade e fragmenta
  cache sem entregar sigilo de código entregue ao cliente. É engenharia desnecessária hoje.
- **Alternativas:** perfil de ofuscação (rejeitado: custo sem benefício de segurança real);
  minificação em runtime (rejeitado: quebra `ETag`); compressão no build (adotada).
- **Consequências:** uma menos decisão de release e nenhum risco de dupla semântica entre
  HTML original e ofuscado.
- **Revisitar:** somente se uma ameaça concreta e mensurável justificar reabrir o tema; a
  decisão default permanece "não ofuscar".

## D10 — Assets versionados são resolvidos no composition root do servidor

- **Status:** aceita como direção (a costura do resolver exige ADR no primeiro uso).
- **Decisão:** AST declara `AssetKey`; o composition root do servidor resolve contra manifesto
  fechado e produz URL versionada, ordem, SRI e prioridade antes do HTML final. O navegador
  recebe apenas o plano de assets já decidido; não há runtime de template no cliente.
- **Contexto:** o Maxima resolve locale, preset, preferências A11y, tema e assets de Suporte
  no servidor; `Vary` permanece `Accept-Encoding`, e o corpo continua determinístico por request.
  A decisão de asset precisa antecipar a renderização para preservar `ETag` e cache de borda.
- **Alternativas:** URL crua no template (rejeitada: caminho livre e 404 silencioso); resolver
  no cliente (rejeitada: quebra determinismo, CSP e cache e adiciona runtime proibido); resolver
  dentro da macro (rejeitada: macro não conhece manifesto de deployment).
- **Consequências:** `AssetResolver` é a terceira costura; chave desconhecida falha com
  `asset.missing` e opções válidas. O plano de assets entra na chave de cache apenas por valores
  fechados, nunca por sessão.
- **Revisitar:** se o manifesto precisar mudar por request fora das dimensões fechadas; nesse
  caso, decisão nova com risco de fragmentação de cache.

---

## D11 — Costura de assets: flexível com versão rigorosa sempre disponível

- **Status:** aceita; contrato de assets implementado em `html-auy` em P1a, com promoção do gate em F5.
- **Decisão:** manter `AssetKey` fechado como via rigorosa e usar `AssetPlan` de `html-auy` no composition root, permitindo contexto rico (locale, preset, tenant, features, bucket) sem transformar a template em runtime. `strict()` existe só no plano estrito; `policy`/`dynamic` são reduzidos por `resolve()` antes da emissão. O modo estrito é o default para HTML público/cacheável.
- **Contexto:** O Maxima resolve assets por dados de configuração, tema, Suporte e preset; exigir enum fechado desde o primeiro dia pode ser rígido demais para um projeto novo. Mas abrir URL livre no template destrói CSP, SRI, cache e `ETag`.
- **Alternativas:** só enum fechado (rejeitado: impede configuração realista); URL livre no template (rejeitado: caminho livre); resolver no cliente (rejeitado: quebra determinismo e CSP).
- **Consequências:** `html-auy` passa a ser dono de `AssetPolicy`/`AssetPlan`, com `same_origin`/`immutable` derivados; `Asset`/`Assets` permanecem. `css-auy` não reexporta `Asset` e não ganha dependência normal.
- **Revisitar:** se o plano flexível virar único caminho em código real; nesse caso, reforçar o modo estrito ou rever a costura com ADR nova.

## D12 — HTML de terceiros entra por porta isolada, não por markup confiável aberto

- **Status:** aceita como direção; exige ADR de ameaça antes da implementação.
- **Decisão:** criar `ExternalHtml` como tipo de conteúdo hostil, processado por porta nomeada. A recomendação padrão é renderizá-lo em `<iframe>` estrito (sandbox mínimo, `referrerpolicy`, CSP própria, origem separada quando possível). Injetar diretamente no DOM só com tipo `TrustedMarkup` produzido por renderizador registrado e auditoria explícita.
- **Contexto:** `html-auy` proíbe `Raw` e `From<String>`; o Maxima tem 45 linhas com `{!! !!}` e widgets/provedores que emitem HTML. Um projeto novo precisa absorver terceiros sem transformar dado em autoridade.
- **Alternativas:** nenhuma porta (rejeitado: impede integrações reais); `{!! !!}` irrestrito (rejeitado: anula escape); iframe por valor (rejeitado: quebra layout/cache se usado em conteúdo SEO).
- **Consequências:** `ExternalHtml` nunca participa de `SemanticNode`, golden de conteúdo público nem SRI; renderer registrado precisa declarar política, dono e gatilho de reavaliação.
- **Revisitar:** se houver terceiro confiável com contrato de sanitização verificável; nesse caso, decisão nova com política de integridade.

---

## D13 — Flexibilidade controlada: rigor na saída, flexibilidade na origem

- **Status:** aceita como direção transversal.
- **Decisão:** usar a escada `strict → policy → dynamic` em assets, classes/Tailwind, conteúdo e CSS do consumidor. `strict` é default e obrigatório para HTML público/cacheável; `policy` exige nome, dono, allowlist e erro estruturado; `dynamic` fica só no composition root, com ADR, e deve reduzir a um plano estrito antes da emissão.
- **Contexto:** html-auy D33/D34 e css-auy D39 já mostraram que flexibilidade de HTML válido, controle de assets/root e álgebra de valores são possíveis sem `Raw`, `String` crua ou lista fechada infinita. O que impede o SSR pleno não é a garantia, mas aplicá-la no ponto errado.
- **Alternativas:** rigor absoluto em toda superfície (rejeitado: impede configuração real de preset/tema/tenant); abrir `Raw`/`String`/URL livre (rejeitado: destrói escape, CSP, SRI e `ETag`).
- **Consequências:** tarefas F1–F6 em `13-flexibilidade-controlada.md`; nenhuma regra de determinismo, a11y ou autoridade é relaxada.
- **Revisitar:** se o modo `policy` virar único caminho em código real ou se um erro de política ambíguo aparecer; nesse caso, reforçar o modo estrito ou criar decisão nova.

---

## D14 — Interatividade por formulário, operação tipada e partial nomeado

- **Status:** aceita como direção; depende de protótipo e medição.
- **Decisão:** interação entra por `<form>` nativo, `Action`/`ServerFn<In, Out>` tipada ou partial GET nomeado; o fragmento é gerado pela mesma AST do documento, com `Swap` fechado e `PartialId` registrado. Cliente mínimo aplica apenas operações geradas; nenhuma expressão arbitrária em atributo e nenhum HTML cru por valor.
- **Contexto:** Hono/HTMX mostram o valor de fragmentos e headers inspecionáveis, mas também `raw()`, nonce por request e `hx-on`/`js:` com `new Function`. Alpine demonstra o custo de segurança de `new AsyncFunction` em atributo e DOM mutável; Leptos demonstra `ServerFn` tipada, ilhas explícitas e escape antes do runtime.
- **Alternativas:** HTMX/Alpine puros (rejeitados: avaliação e mutação no cliente); hidratação global Leptos (rejeitada: runtime e bundle obrigatórios); nenhuma interatividade (rejeitada: páginas reais precisam de formulários e ações).
- **Consequências:** registro fechado de `Operation`, `PartialId`, `Swap`, `Trigger`; POST com CSRF e `303`; partials GET cacheáveis; CSP sem inline e Trusted Types no swap. Ver `14-interatividade-ssr.md`.
- **Revisitar:** se medição mostrar que partials não reduzem TTFB/INP ou se surgir caso legítimo de estado reativo no cliente; nesse caso, ADR nova com ameaça e orçamento de bundle.

---

## D15 — Interatividade é costura de primeira classe no protótipo

- **Status:** aceita como revisão de prioridade.
- **Decisão:** `Partial`, `Action`, `Target` e `Swap` entram no contrato da AST antes da flexibilidade `policy/dynamic` e da minificação medida; a quarta costura (cliente-servidor) é registrada com ADR no primeiro uso.
- **Contexto:** o Maxima real tem formulários, busca e listagens; Hono/HTMX/Alpine/Leptos mostraram que a metade interativa é onde moram `new Function`, `raw()`, nonce por request, hidratação global e mutação insegura do DOM.
- **Alternativas:** tratar interatividade como plugin posterior (rejeitado: obriga duas engines de template e quebra `ETag`); adotar HTMX/Alpine/Leptos inteiros (rejeitados; ver D14).
- **Consequências:** ordem revisada do protótipo e sete gates novos em `15-revisao-plano-interatividade.md`.
- **Revisitar:** se medição mostrar que partials não melhoram TTFB/INP ou se o projeto novo não tiver formulários; nesse caso, rebaixar a prioridade com ADR.

---

## D16 — A engine não implementa middleware nem roteamento

- **Status:** aceita como limite de escopo.
- **Decisão:** `template-auy` fornece metadados de `Operation`, `ServerFn<In, Out>`, regeneração canônica de partials e plano determinístico de cache; autenticação, autorização, CSRF, validação de request, sessão, roteamento e headers finais pertencem ao consumidor.
- **Contexto:** o objetivo é template com alta segurança, acessibilidade de ponta e otimização para edge/CDN, não framework HTTP. O Maxima já possui middleware maduro; um projeto novo pode usar qualquer adaptador desde que a engine continue a produzir bytes determinísticos.
- **Alternativas:** embutir router/middleware (rejeitado: inverte fronteira e acopla autoridade à AST); detectar operação por regex no HTML (rejeitado: frágil e quebra cache).
- **Consequências:** API pública sem `Request`, `Response`, `Session`, `Principal`, `Router` ou `Middleware`; fronteira documentada em `17-fronteira-middleware-roteamento.md`.
- **Revisitar:** somente com produto novo que exija integração de primeira classe; ainda assim, a integração continua fora do núcleo compilado.

---

## D17 — MODULE.md é a fonte normativa única

- **Status:** aceita; emenda registrada nesta rodada (substitui a redação anterior).
- **Decisão:** `../MODULE.md` é o contrato do módulo. `20-especificacao-consolidada.md` é
  consolidação histórica e `21-panorama-final.md` é panorama; em divergência, o `MODULE.md`
  prevalece. `../implementation/` contém a ordem executável, não uma segunda especificação.
- **Contexto:** a proposta original exigia `MODULE.md` como fonte e gate; o corpus tinha 20
  documentos com dois árbitros, incluindo `20` como norma. Isso criava risco de fork de contrato.
- **Alternativas:** manter `20` como norma (rejeitado: contrato duplo); fundir tudo em um único
  arquivo (rejeitado: perde rastreabilidade das decisões D1–D16).
- **Consequências:** toda mudança de contrato atualiza `MODULE.md`, a decisão correspondente e o
  plano de implementação no mesmo diff.
- **Revisitar:** só se um protótipo provar que o contrato escrito é inexequível; a emenda precisa
  de evidência ligada ao diff.

---

## D18 — Expressividade SSR sem interpretação nem segunda engine

- **Status:** aceita como direção de autoria; entra em código em F3.
- **Decisão:** a sintaxe aceita elementos conhecidos, atributos calculados e enumerados, texto
  tipado, `@if`/`@else`/`@for`/`@match`, componentes com props e com filhos, slots nomeados,
  `Field`/`SemanticNode`, `Operation`, `PartialId` e `AssetKey`. Não aceita nome interpolado,
  spread livre, `include`/`extends`/`import` por string, `Raw`/`|safe`, URL arbitrária, efeito no
  template, VDOM ou estado serializado no cliente.
- **Contexto:** uma engine central para SSR precisa escrever páginas reais (listas, formulários,
  estados condicionais e partials) sem empurrar o autor para `String`. A alternativa de só oferecer
  funções é menor, mas não cobre o custo de composição observado no Maxima e no r-frotas.
- **Alternativas:** Askama/maud como motores (rejeitados: segundo emissor e diagnóstico fora da
  AST); sintaxe com `raw`/`SafeString` (rejeitada: anula escape); blocos arbitrários Rust
  (rejeitados: I/O e não determinismo entram na view).
- **Consequências:** o parser e os validadores viram o coração do protótipo; cada forma de autoria
  precisa de caso `trybuild`, golden e invariant em `MODULE.md`.
- **Revisitar:** se uma forma nova aparecer em consumo real; entra com ADR, população, medição e
  teste de remoção, nunca por preferência estética.

## D19 — TrustedMarkup é um único produtor auditado

- **Status:** aceita; corrige a coexistência entre `SanitizedHtml` da proposta e `TrustedMarkup`
  do corpus.
- **Decisão:** existe um único tipo opaco de markup confiável. Ele nasce de renderer registrado no
  composition root, com `RenderPolicy` nomeada, dono e allowlist versionada. Terceiro hostil entra
  por `ExternalFrame` com sandbox mínimo. Não há `From<String>`, `Raw`, `|safe` ou construtor
  público.
- **Contexto:** dois tipos confiáveis com produtores diferentes criam dois sinks e deixam um deles
  fora do gate `template.no_raw_html`.
- **Alternativas:** manter `SanitizedHtml` e `TrustedMarkup` separados (rejeitado: dois produtores);
  sanitizar dentro do crate (rejeitado: traz DOM/ammonia e decide ameaça no núcleo `no_std`).
- **Consequências:** a política de terceiros vira ADR de ameaça antes de F5; o tipo único entra no
  golden e no teste de remoção.
- **Revisitar:** se um renderer registrado precisar de política nova; muda a allowlist e a ADR, não
  o tipo.

## D20 — Rigor de lint e gates precede qualquer código

- **Status:** aceita; alinhada a [`html-auy/docs/design/22-rigor.md`](https://github.com/auy-project/html-auy/blob/main/docs/design/22-rigor.md).
- **Decisão:** antes do primeiro módulo de domínio existem `Cargo.toml` com `resolver = "3"`,
  `rust-toolchain.toml` (pin `1.100`), `clippy.toml` (MSRV `1.92`), `rustfmt.toml`, `deny.toml`,
  CI com `check`/`supply-chain`/`msrv`/`miri`/`fuzz`, e matriz de gates candidatos. Nenhum gate
  específico entra em `verify` sem sinal, medição, ADR, população e teste de remoção.
- **Contexto:** parser e codegen falham mal com `unwrap`/`panic`; ordem não determinística em
  `HashMap` gera golden instável e `ETag` instável.
- **Alternativas:** começar pela macro e limpar lint depois (rejeitado: débito e exceções zumbis);
  copiar lints de `sniff-css` sem ajustar para parser (rejeitado: limiares e domínio diferentes).
- **Consequências:** o primeiro commit é workspace vazio e verde duas vezes; exceção usa
  `#[expect(..., reason)]`, nunca `#[allow]` sem justificativa.
- **Revisitar:** quando uma lint provar falso positivo com caso real; a exceção é local e ligada ao
  diff, não uma mudança de workspace.