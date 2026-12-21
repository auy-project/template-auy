# 08 — Demandas do Maxima v7 para um novo projeto viável

> Documento de demanda, lido do projeto real em `../../maxima/v7/public-v7/`.
> **Este projeto não se propõe a substituir o public-v7.** O Maxima é a referência de nível a
> alcançar: um novo projeto escrito com `template-auy` precisa entregar os mesmos contratos
> observáveis. Nenhuma linha do Maxima foi alterada.

## 1. O que está em produção hoje

Medição feita sobre os arquivos do checkout atual (comandos em `docs/ref/MAXIMA-AUDIT.md`):

| Sinal | Valor | Consequência para o novo projeto |
|---|---:|---|
| templates Blade em `src/` | 555 | o novo projeto precisa de reuso por componentes, não de 555 reescritas manuais |
| arquivos PHP com `view(`/`->render(` | 587 | a fronteira de chamada precisa ser uma API simples e estável |
| `@if` | 2.607 | controle de fluxo é o corpo do trabalho, não os 3 erros de sintaxe |
| `@foreach` | 732 | listas e tabelas são o caso de uso dominante |
| blocos `@php` | 561 | lógica misturada na view é o principal passivo |
| `{!! ... !!}` | 45 linhas | markup cru existe e precisa de política explícita |
| `<x-ui::icon>` | 756 | o componente mais reutilizado é ícone/svg |
| `<x-cms::form-group>` | 688 | formulário é a segunda superfície mais repetida |

Os dois shells já implementam o que a engine precisa preservar:

- `src/layout/Components/portal.blade.php` resolve preset, atributos A11y, assets de Suporte,
  preload de fonte, SEO (`portal::partials.metadata`), analytics opt-in e slots ordenados.
- `src/layout/Components/cms.blade.php` resolve shell por dados, navegação por permissão,
  locale do painel e estado de rail sem JS inline.
- `src/layout/Components/slot.blade.php` e `widget.blade.php` implementam pilha ordenada de
  widgets/provedores e evitam wrapper vazio; são o "include" real do sistema.
- `src/core/Internal/Http/Middleware/PublicResponseCache.php`: `ETag = sha256(corpo)` em GET,
  página com `<form method=post>` vira privada, sem CSRF em HTML cacheável.
- `src/core/Internal/Http/Middleware/PublicPageCache.php` + `FpcVersion.php`: FPC por host,
  caminho, locale, preferências a11y, filtros allowlisted e escopo de módulo, com invalidação
  cirúrgica (`invalidate('noticias')`) e sem `Cache::flush()` global.
- `src/services/Seo/Actions/BuildSeoGraph.php`: `@graph` determinístico, ordem fixa de nós.
- `wiki/adr/ADR-022-cache-resposta-etag-csrf.md`: `Vary: Accept-Encoding` e zero CDN **no deploy atual**;
  CSP sem nonce, sem minificação em runtime. A compatibilidade com CDN/edge é meta do novo contrato.
- `wiki/adr/ADR-027-seo-service-dados-estruturados.md`: SEO component-driven, JSON-LD,
  arquivos de raiz dinâmicos, 404 real/301, hreflang por rota existente.

**Conclusão:** a demanda não é "trocar Blade"; é conseguir expressar, em um novo projeto,
os contratos de composição, cache e SEO que o Maxima já provou em produção.

## 2. Contrato exigido de um novo projeto

Um novo projeto escrito com `template-auy` precisa produzir os mesmos contratos observáveis
que hoje são produzidos pelo Blade + middleware do Maxima:

| Contrato atual do Maxima | Contrato `template-auy` |
|---|---|
| `view('mod::index', $data)` | `View::new(...)` gerada por `view!`, com dados tipados |
| `<x-layout::portal> ... </x-layout::portal>` | componente Rust `PortalShell` com props tipadas e slots nomeados |
| `<x-cms::button :label="...">` | componente Rust `CmsButton` com props tipadas |
| `@include('portal::partials.metadata')` | chamada de função/componente, sem caminho de arquivo |
| `@php ... @endphp` dentro da view | regra pura em módulo Rust; na view só expressão tipada |
| `{!! $html !!}` de widget válido | tipo explícito `TrustedMarkup` produzido por renderizador registrado, nunca `String` |
| `Blade::render(...)` em slots | composição de funções; nenhuma string de template em runtime |
| `ETag sha256` no middleware | mesmo contrato, agora com bytes canônicos também verificáveis no build |
| FPC por módulo | chave de cache derivada de `CacheKey` tipada, com a mesma invalidação por escopo |
| `@graph` do service Seo | nó SEO tipado; ordem canônica e serialização determinística |

Rejeição explícita: **não existe parser de Blade em Rust nem fonte de template em runtime**.
Um novo projeto é escrito diretamente nos componentes tipados, não por tradução automática
de `@php`/`{!! !!}`.

## 3. Uso simples e reutilização

Três formas de usar, todas com a mesma garantia de compilação:

1. **Template individual**: view local de uma página, com dados tipados; não precisa de
   registro global, arquivo de layout ou nome mágico.
2. **Componente**: struct com props tipadas que implementa `Render`; usado por `view!` como
   qualquer função Rust. Nomes vêm do módulo, não de convenção de diretório.
3. **Composição de página**: shell + slots nomeados (`head`, `main.left`, `main.right`, `footer`)
   herdando a pilha ordenada de widgets. Slot vazio não emite wrapper, como no Maxima atual.

```rust
// Forma alvo, ilustrativa: a sintaxe exata ainda depende do protótipo.
let page = view! {
    PortalShell(title: M::Title, canonical: canonical, seo: seo_graph) {
        slot(head) { SeoTags::new(&seo) }
        slot(main.left) { WidgetStack::resolve(Region::MainLeft, &ctx)? }
        slot(main) { Article::new(facts) }
    }
};
```

Cada chamada acima é checada pelo rustc. Nenhuma string de nome de componente, caminho de
include ou array associativo de props cruza a fronteira.

## 4. Configurabilidade sem dinamismo

O que é configuração no Maxima entra como **dado tipado resolvido no composition root**, antes
da renderização:

- preset de layout (`Enum` fechado), regiões presentes, posição da sidebar, rail, idioma;
- preferências A11y (contraste, movimento, escala, fonte) enumeradas e sem sessão em HTML público;
- perfil de widgets do slot, com ordem explícita e invalidação por escopo;
- assets de Suporte versionados, por grupo e posição (`head`/`footer`).

Nada disso vira `#[cfg]`, feature de crate ou condicional que mude a API pública. A
configuração escolhe **valores**, nunca estrutura de código: a estrutura já foi compilada.

## 5. Server-side sempre; "dinâmico" com outro significado

A palavra "dinâmico" aqui significa **dados diferentes por request**, não template diferente por
request:

- o template é código compilado no binário;
- o que muda é o conteúdo tipado (notícia, dataset, usuário, locale, filtro allowlisted);
- efeitos (DB, sessão, relógio, id, cache) ficam no composition root e no adaptador;
- a view não faz I/O e não decide autoridade.

Isso preserva ADR-001 do Maxima (determinístico, previsível, padronizado) e a regra da tese
MAIA: contrato nomeia a operação; adaptador valida; destino autoriza.

## 6. Critérios de viabilidade para um novo projeto

| Camada | O que o novo projeto precisa entregar | Critério de viabilidade |
|---|---|---|
| Shell | `portal`/`cms` com regiões, skip links, preload e assets | HTML determinístico por request; axe/sniff verdes |
| Componentes | ícone, form-group, botão, cartão, select, alerta com props tipadas | Golden + `trybuild`; nenhuma prop por array cru |
| Páginas públicas | conteúdo com FPC e `304` | FPC MISS/HIT com o mesmo corpo; invalidação por módulo |
| Formulários/private | CSRF fora do HTML cacheável | Nenhum `no-store` em página navegável; equivalência A11y |
| SEO/edge | `@graph`, canonical/hreflang, arquivos de raiz | Ordem canônica; `ETag` estável; sem PII na borda |

Regra de parada: o novo projeto só é considerado viável quando o equivalente a
`make check E2E=1` ficar verde duas vezes seguidas com o mesmo golden. Nenhuma camada
reescreve `{!! !!}` sem tipo de confiança explícito.


## 7. Riscos para a viabilidade do novo projeto
1. **Passivo de 561 `@php`**: lógica na view não é automaticamente regra pura; cada bloco
   precisa de dono e teste. Onde não houver decisão, fica como função Rust explícita — não
   como expressão opaca na macro. O número é o de `../ref/MAXIMA-AUDIT.md` (2026-12-15).
2. **Rust 1.100 + PHP 8.5**: é o stack observado no Maxima, não a toolchain da template
   (pin `1.100`, MSRV `1.92`). Definir como o novo serviço SSR se integra ao ecossistema
   existente (HTTP/FFI/processo) é decisão de infraestrutura, fora desta engine.
3. **Widgets de terceiros/provedores**: `{!! $provider->render() !!}` vira `TrustedMarkup`
   somente se o renderizador for registrado e auditado; nunca acessível por dado de request.
4. **SEO em componente**: `@graph` é hoje service headless; a engine deve renderizar o JSON-LD
   determinístico sem virar dono da regra de negócio do SEO.

## Limites

- Nenhuma medição de desempenho foi feita nesta reflexão; números de tabela são contagens de
  arquivo/diretiva do checkout lido.
- Nenhuma linha do Maxima foi editada; este é levantamento de demanda, não plano de substituição.
- A API Rust ilustrativa ainda depende do protótipo e da decisão de integração do novo projeto.
