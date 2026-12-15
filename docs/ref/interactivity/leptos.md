# Leptos: view tipada, sinais, SSR, hidratação e ServerFn

## Fontes

- `_ref/Leptos`, commit `d559fe37e6d66e9b7827191eb2cab04466654531` (2026-12-15). Foram lidos: `leptos/src/lib.rs`, `leptos/src/mount.rs`, `leptos/src/nonce.rs`, `leptos/src/into_view.rs`, `leptos/src/suspense_component.rs`, `leptos/src/hydration/island_script.js`, `leptos_macro/src/view/mod.rs`, `leptos_macro/src/component.rs`, `reactive_graph/src/signal.rs`, `reactive_graph/src/effect/effect.rs`, `reactive_graph/src/computed/memo.rs`, `server_fn/src/lib.rs`, `server_fn/src/client.rs`, `server_fn/src/codec/mod.rs`, `server_fn/src/codec/post.rs`, `server_fn/src/error.rs`, `server_fn_macro/src/lib.rs`, `leptos_server/src/resource.rs`, `tachys/src/view/mod.rs`, `tachys/src/view/strings.rs`, `tachys/src/ssr/mod.rs`, `tachys/src/html/islands.rs`, `tachys/src/renderer/dom.rs`.
- Não lido: integrações HTTP concretas (`integrations/`), roteador, `leptos_dom`, `leptos_hot_reload`, benchmarks, testes e o restante dos 2220 linhas de `leptos_macro/src/view/mod.rs`.

## 1. Três modos, uma árvore de tipos

A API apresenta SPA, MPA e progressivo como modos do mesmo código, o que explica por que SSR e interatividade compartilham a mesma descrição de view (`_ref/Leptos/leptos/src/lib.rs:3-13`):

```rust
//! # About Leptos
//!
//! Leptos is a full-stack framework for building web applications in Rust. You can use it to build
//! - single-page apps (SPAs) rendered entirely in the browser, using client-side routing and loading
//!   or mutating data via async requests to the server.
//! - multi-page apps (MPAs) rendered on the server, managing navigation, data, and mutations via
//!   web-standard `<a>` and `<form>` tags.
//! - progressively-enhanced single-page apps that are rendered on the server and then hydrated on the client,
//!   enhancing your `<a>` and `<form>` navigations and mutations seamlessly when WASM is available.
//!
//! And you can do all three of these **using the same Leptos code**.
```

`IntoView` exige `Sized + Render + RenderHtml + Send` (`_ref/Leptos/leptos/src/into_view.rs:54-60`, afirmação pontual): a fronteira é o tipo, não uma string.

## 2. `view!` compilado: HTML como tipo e escape decidido no macro

Texto literário é escapado durante a expansão do macro — antes de existir runtime — e atributos literais usam `encode_double_quoted_attribute`; o trecho começa no `match` em `_ref/Leptos/leptos_macro/src/view/mod.rs:399-417`:
```rust
                match current {
                    Node::RawText(raw) => {
                        let text = raw.to_string_best();
                        let text = if escape {
                            html_escape::encode_text(&text)
                        } else {
                            text.into()
                        };
                        html.push_str(&text);
                    }
                    Node::Text(text) => {
                        let text = text.value_string();
                        let text = if escape {
                            html_escape::encode_text(&text)
                        } else {
                            text.into()
                        };
                        html.push_str(&text);
                    }
                }
```

`script` e `style` são exceções explícitas (`escape = el_name != "script" && el_name != "style"`, `_ref/Leptos/leptos_macro/src/view/mod.rs:421`). O gerador também transforma texto estático em `Static::<#str>` sob a feature `nightly` (`_ref/Leptos/leptos_macro/src/view/mod.rs:858-868`, afirmação pontual). Não há avaliação de string em atributo: expressões são tokens Rust dentro de `view!`.

## 3. `RenderHtml`: quem constrói o HTML

Os eixos escape/hidratação/marcadores são separados em `RenderFlags`, com o perfil padrão `HYDRATE` escapando texto e emitindo marcadores (`_ref/Leptos/tachys/src/view/mod.rs:129-146`):

```rust
pub struct RenderFlags {
    /// Whether text content should be HTML-escaped.
    pub escape: bool,
    /// Whether hydration position/boundary markers should be emitted.
    pub hydrate: bool,
    /// Whether branch markers should be emitted, to support libraries that diff HTML pages against
    /// one another by marking sections of the view that branch to different types.
    pub mark_branches: bool,
}

impl RenderFlags {
    /// Standard flags for hydratable server rendering: escape text and emit hydration markers, but
    /// no branch markers.
    pub const HYDRATE: Self = Self {
        escape: true,
        hydrate: true,
        mark_branches: false,
    };
```

`RenderHtml::to_html` aloca um `String` com capacidade estimada por `html_len()` e chama `to_html_with_buf`; o trecho começa na assinatura em `_ref/Leptos/tachys/src/view/mod.rs:242-254`:

```rust
    fn to_html(self) -> String
    where
        Self: Sized,
    {
        let mut buf = String::with_capacity(self.html_len());
        self.to_html_with_buf(
            &mut buf,
            &mut Position::FirstChild,
            RenderFlags::HYDRATE,
            vec![],
        );
        buf
    }
```

A mesma trait oferece variantes in-order e out-of-order sobre `StreamBuilder`, a partir da assinatura em `_ref/Leptos/tachys/src/view/mod.rs:274-286`:

```rust
    fn to_html_stream_in_order(self) -> StreamBuilder
    where
        Self: Sized,
    {
        let mut builder = StreamBuilder::with_capacity(self.html_len(), None);
        self.to_html_async_with_buf::<false>(
            &mut builder,
            &mut Position::FirstChild,
            RenderFlags::HYDRATE,
            vec![],
        );
        builder.finish()
    }
```

Texto dinâmico é escapado no próprio `RenderHtml` da primitiva, com marcador `<!>` para separar nós de texto consecutivos (`_ref/Leptos/tachys/src/view/strings.rs:64-77`):

```rust
        // add a comment node to separate from previous sibling, if any
        if flags.hydrate && matches!(position, Position::NextChildAfterText) {
            buf.push_str("<!>")
        }
        if self.is_empty() && flags.hydrate {
            buf.push(' ');
        } else if flags.escape {
            let escaped = html_escape::encode_text(self);
            buf.push_str(&escaped);
        } else {
            buf.push_str(self);
        }
        *position = Position::NextChildAfterText;
    }
```

O dono do HTML é o sistema de tipos: `to_html` é um método do valor da view, e o buffer é passado explicitamente.

## 4. Sinais, efeitos e memos

Um sinal é a unidade atômica que notifica mudança (`_ref/Leptos/reactive_graph/src/signal.rs:27-37`):

```rust
/// Creates a reference-counted signal.
///
/// A signal is a piece of data that may change over time, and notifies other
/// code when it has changed. This is the atomic unit of reactivity, which begins all other
/// processes of updating.
///
/// Takes the initial value as an argument, and returns a tuple containing an
/// [`ArcReadSignal`] and an [`ArcWriteSignal`].
///
/// This returns reference-counted signals, which are `Clone` but not `Copy`. For arena-allocated
/// `Copy` signals, use [`signal`].
```

Efeitos leem sinais, reexecutam quando eles mudam e param quando o `Owner` é descartado; a documentação desaconselha escrever sinais dentro de efeitos (`_ref/Leptos/reactive_graph/src/effect/effect.rs:19-34`):

```rust
/// Effects run a certain chunk of code whenever the signals they depend on change.
///
/// Creating an effect runs the given function once after any current synchronous work is done.
/// This tracks its reactive values read within it, and reruns the function whenever the value
/// of a dependency changes.
///
/// Effects are intended to run *side-effects* of the system, not to synchronize state
/// *within* the system. In other words: In most cases, you usually should not write to
/// signals inside effects. (If you need to define a signal that depends on the value of
/// other signals, use a derived signal or a [`Memo`](crate::computed::Memo)).
///
/// You can provide an effect function without parameters or one with one parameter.
/// If you provide such a parameter, the effect function is called with an argument containing
/// whatever value it returned the last time it ran. On the initial run, this is `None`.
///
/// Effects stop running when their reactive [`Owner`] is disposed.
```

Memos são derivações com duas garantias explícitas — uma execução por mudança e notificação apenas se o valor mudou — e são lazy (`_ref/Leptos/reactive_graph/src/computed/memo.rs:14-30`; a última linha do trecho está truncada em `lives`):
```rust
/// A memo is an efficient derived reactive value based on other reactive values.
///
/// Unlike a "derived signal," a memo comes with two guarantees:
/// 1. The memo will only run *once* per change, no matter how many times you
///    access its value.
/// 2. The memo will only notify its dependents if the value of the computation changes.
///
/// This makes a memo the perfect tool for expensive computations.
///
/// Memos have a certain overhead compared to derived signals. In most cases, you should
/// create a derived signal. But if the derivation calculation is expensive, you should
/// create a memo.
///
/// Memos are lazy: they do not run at all until they are read for the first time, and they will
/// not re-run the calculation when a source signal changes until they are read again.
///
/// This is an arena-allocated type, which is `Copy` and is disposed when its reactive
/// [`Owner`](crate::owner::Owner) cleans up. For a reference-counted signal that lives as
```

A reatividade é, portanto, um grafo em Rust, não uma inspeção de atributos nem um `MutationObserver`.

## 5. Hidratação e ilhas

`hydrate_body` e `hydrate_lazy` são funções distintas e condicionadas à feature `hydrate` (`_ref/Leptos/leptos/src/mount.rs:21-48`; a linha `{` final de `hydrate_lazy` é omitida):
#[cfg(feature = "hydrate")]
/// Hydrates the app described by the provided function, starting at `<body>`.
pub fn hydrate_body<F, N>(f: F)
where
    F: FnOnce() -> N + 'static,
    N: IntoView,
{
    let owner = hydrate_from(body(), f);
    owner.forget();
}

#[cfg(feature = "hydrate")]
/// Hydrates the app described by the provided function, starting at `<body>`, with support
/// for lazy-loaded routes and components.
pub fn hydrate_lazy<F, N>(f: F)
where
    F: FnOnce() -> N + 'static,
    N: IntoView,
{
```

`hydrate_from` cria um `Owner` com contexto de hidratação e casa a view com o DOM existente via `Cursor`/`PositionState` (`_ref/Leptos/leptos/src/mount.rs:86-103`):
```rust
    // create a new reactive owner and use it as the root node to run the app
    let owner = Owner::new_root(Some(Arc::new(HydrateSharedContext::new())));
    let mountable = owner.with(move || {
        let view = f().into_view();
        view.hydrate::<true>(
            &Cursor::new(parent.unchecked_into()),
            &PositionState::default(),
        )
    });

    if let Some(sc) = Owner::current_shared_context() {
        sc.hydration_complete();
    }

    // returns a handle that owns the owner
    // when this is dropped, it will clean up the reactive system and unmount the view
    UnmountHandle { owner, mountable }
```

A alternativa de ilha é explícita: `Island<View>` é "uma ilha de interatividade em documento HTML inerte" (`_ref/Leptos/tachys/src/html/islands.rs:9-17`, afirmação pontual) e serializa props como JSON em `data-props`, escapando o valor do atributo (`_ref/Leptos/tachys/src/html/islands.rs:48-61`):

```rust
    fn open_tag(component: &'static str, props: &str, buf: &mut String) {
        buf.push('<');
        buf.push_str(ISLAND_TAG);
        buf.push(' ');
        buf.push_str("data-component=\"");
        buf.push_str(component);
        buf.push('"');
        if !props.is_empty() {
            buf.push_str(" data-props=\"");
            buf.push_str(&html_escape::encode_double_quoted_attribute(&props));
            buf.push('"');
        }
        buf.push('>');
    }
```

O macro `#[component(island)]` gera tanto a versão SSR quanto uma função de hidratação com nome derivado de hash e faz `serde_json::to_string` das props (`_ref/Leptos/leptos_macro/src/component.rs:324-340`). No cliente, o script percorre `<leptos-island>` e chama `mod[id]`, com `console.warn` quando a função não existe (`_ref/Leptos/leptos/src/hydration/island_script.js:49-63`); o trecho carregado em `idle` vai de `_ref/Leptos/leptos/src/hydration/island_script.js:64-74`, com as linhas finais omitidas:
```js
	idle(() => {
		import(`${pkg_url}/${output_name}.js`)
			.then(mod => {
				mod.default({module_or_path: `${pkg_url}/${wasm_output_name}.wasm`}).then(() => {
					mod.hydrate();
					hydrateIslands(document.body, mod);
				});

				window.__hydrateIsland = (el, id) => hydrateIsland(el, id, mod);
			});
		});
```

`hydrate_islands` inicia em modo "não hidratando" (`sc.set_is_hydrating(false)`, `_ref/Leptos/leptos/src/mount.rs:257-262`). Na hidratação clássica, porém, o HTML é pré-requisito: `hydrate::<true>` espera nós já construídos e marcadores (`_ref/Leptos/tachys/src/view/strings.rs:95-106`).

## 6. `ServerFn`: contrato tipado de ida e volta

A documentação define restrições que são contrato, não convenção: `async`, `Result<T, ServerFnError>`, endpoint público, sem generics, argumentos e retorno serializáveis (`_ref/Leptos/server_fn/src/lib.rs:56-69`):

```rust
//! If you call this function from the client, it will serialize the function arguments and `POST`
//! them to the server as if they were the URL-encoded inputs in `<form method="post">`.
//!
//! Here’s what you need to remember:
//! - **Server functions must be `async`.** Even if the work being done inside the function body
//!   can run synchronously on the server, from the client’s perspective it involves an asynchronous
//!   function call.
//! - **Server functions must return `Result<T, ServerFnError>`.** Even if the work being done
//!   inside the function body can’t fail, the processes of serialization/deserialization and the
//!   network call are fallible. [`ServerFnError`] can receive generic errors.
//! - **Server functions are part of the public API of your application.** A server function is an
//!   ad hoc HTTP API endpoint, not a magic formula. Any server function can be accessed by any HTTP
//!   client. You should take care to sanitize any data being returned from the function to ensure it
//!   does not leak data that should exist only on the server.
```

A trait associa tipos concretos a caminho, cliente, servidor, protocolo, saída e erros (`_ref/Leptos/server_fn/src/lib.rs:222-234`):

```rust
pub trait ServerFn: Send + Sized {
    /// A unique path for the server function’s API endpoint, relative to the host, including its prefix.
    const PATH: &'static str;

    /// The type of the HTTP client that will send the request from the client side.
    ///
    /// For example, this might be `gloo-net` in the browser, or `reqwest` for a desktop app.
    type Client: Client<Self::Error, Self::InputStreamError, Self::OutputStreamError>;

    /// The type of the HTTP server that will send the response from the server side.
    ///
    /// For example, this might be `axum` or `actix-web`.
    type Server: Server<Self::Error, Self::InputStreamError, Self::OutputStreamError>;
```

O pipeline de codificação é explícito em sete etapas (`_ref/Leptos/server_fn/src/codec/mod.rs:1-15`):

```rust
//! The serialization/deserialization process for server functions consists of a series of steps,
//! each of which is represented by a different trait:
//! 1. [`IntoReq`]: The client serializes the [`ServerFn`] argument type into an HTTP request.
//! 2. The [`Client`] sends the request to the server.
//! 3. [`FromReq`]: The server deserializes the HTTP request back into the [`ServerFn`] type.
//! 4. The server calls [`ServerFn::run_body`] on the data.
//! 5. [`IntoRes`]: The server serializes the [`ServerFn::Output`] type into an HTTP response.
//! 6. The server integration applies any middleware from [`ServerFn::middlewares`] and responds to the request.
//! 7. [`FromRes`]: The client deserializes the response back into the [`ServerFn::Output`] type.
//!
//! Rather than a limited number of encodings, this crate allows you to define server functions that
//! mix and match the input encoding and output encoding. To define a new encoding, you simply implement
//! an input combination ([`IntoReq`] and [`FromReq`]) and/or an output encoding ([`IntoRes`] and [`FromRes`]).
//! This genuinely is an and/or: while some encodings can be used for both input and output (`Json`, `Cbor`, `Rkyv`),
//! others can only be used for input (`GetUrl`, `MultipartData`).
```

`Post<Codec>` codifica argumentos no corpo com `METHOD = POST` e mapeia falha de serialização/deserialização para `ServerFnErrorErr` (`_ref/Leptos/server_fn/src/codec/post.rs:10-33`), e `run_on_server` transforma erro em resposta HTTP (`_ref/Leptos/server_fn/src/lib.rs:302-320`). A macro gera a implementação — `PATH`, tipos associados, middlewares e `run_body` — com `run_body` em `unreachable!()` quando a feature `ssr` está desligada (`_ref/Leptos/server_fn_macro/src/lib.rs:628-662` e `:691-708`). `ServerFnError` distingue `Registration`, `Request`, `Response`, `ServerError`, `MiddlewareError`, `Deserialization`, `Serialization`, `Args` e `MissingArg` (`_ref/Leptos/server_fn/src/error.rs:38-56`). No navegador, o `Client` usa `fetch` com `AbortController` (`_ref/Leptos/server_fn/src/client.rs:101-127`).

`Resource::new(source, fetcher)` completa o caminho de dados: no servidor executa o fetcher e serializa; no cliente desserializa sem reexecutar (`_ref/Leptos/leptos_server/src/resource.rs:541-558`; a cláusula `where` fica fora do trecho):

```rust
    /// Creates a new resource with the encoding [`JsonSerdeCodec`].
    ///
    /// This takes a `source` function and a `fetcher`. The resource memoizes and reactively tracks
    /// the value returned by `source`. Whenever that value changes, it will run the `fetcher` to
    /// generate a new [`Future`] to load data.
    ///
    /// On creation, if you are on the server, this will run the `fetcher` once to generate
    /// a `Future` whose value will be serialized from the server to the client. If you are on
    /// the client, the initial value will be deserialized without re-running that async task.
    #[track_caller]
    pub fn new<S, Fut>(
        source: impl SignalOrFn<Output = S> + Send + Sync + 'static,
        fetcher: impl Fn(S) -> Fut + Send + Sync + 'static,
    ) -> Self
    where
        S: PartialEq + Clone + Send + Sync + 'static,
        T: Send + Sync + 'static,
        Fut: Future<Output = T> + Send + 'static,
```

## 7. Streaming e Suspense

`StreamChunk` separa HTML síncrono, assíncrono in-order e out-of-order (`_ref/Leptos/tachys/src/ssr/mod.rs:259-273`; o trecho inclui o cabeçalho de `OooChunk`):
```rust
/// A chunk of the HTML stream.
pub enum StreamChunk {
    /// Some synchronously-available HTML.
    Sync(String),
    /// The chunk can be rendered asynchronously in order.
    Async {
        /// A collection of in-order chunks.
        chunks: PinnedFuture<VecDeque<StreamChunk>>,
    },
    /// The chunk can be rendered asynchronously out of order.
    OutOfOrder {
        /// A collection of out-of-order chunks
        chunks: PinnedFuture<OooChunk>,
    },
}

/// A chunk of the out-of-order stream.
#[derive(Debug)]
pub struct OooChunk {
```

`Suspense` mostra `fallback` enquanto os recursos carregam (`_ref/Leptos/leptos/src/suspense_component.rs:46-57`) e, no fluxo out-of-order, envia o fallback com marcadores e um futuro que o substitui (`_ref/Leptos/leptos/src/suspense_component.rs:483-501`):
```rust
            None => {
                let id = buf.clone_id();

                // out-of-order streams immediately push fallback,
                // wrapped by suspense markers
                if OUT_OF_ORDER {
                    let mut fallback_position = *position;
                    buf.push_fallback(
                        self.fallback,
                        &mut fallback_position,
                        flags.mark_branches,
                        extra_attrs.clone(),
                    );
                    buf.push_async_out_of_order_with_nonce(
                        fut,
                        position,
                        flags.mark_branches,
                        nonce_or_not(),
                        extra_attrs,
                    );
```

O `OooChunk` escreve `<template id="...f">` e um `<script>` de substituição por `TreeWalker` (`_ref/Leptos/tachys/src/ssr/mod.rs:284-335`). Esse script é inline e precisa de nonce quando CSP é usado: `OooChunk::push_end_with_nonce` insere `nonce="..."` (`_ref/Leptos/tachys/src/ssr/mod.rs:299-313`, afirmação pontual).

## 8. CSP, escape e erro

`Nonce` é gerado na integração de servidor quando a feature `nonce` está ligada e é aplicado a scripts inline de streaming/carregamento de recursos (`_ref/Leptos/leptos/src/nonce.rs:5-14`):

```rust
/// A cryptographic nonce ("number used once") which can be
/// used by Content Security Policy to determine whether or not a given
/// resource will be allowed to load.
///
/// When the `nonce` feature is enabled on one of the server integrations,
/// a nonce is generated during server rendering and added to all inline
/// scripts used for HTML streaming and resource loading.
///
/// The nonce being used during the current server response can be
/// accessed using [`use_nonce`].
```

A mutação de DOM no cliente é finite e explícita: `set_text`, `set_attribute`, `insert_node`, `add_event_listener` com remover (`_ref/Leptos/tachys/src/renderer/dom.rs:111-135` e `:277-311`, afirmações pontuais). Escape acontece nos dois lados: no macro para literais e em `RenderHtml` para valores dinâmicos (`_ref/Leptos/tachys/src/view/strings.rs:70-75`). Erros de `ServerFnError` viram resposta HTTP (`_ref/Leptos/server_fn/src/lib.rs:306-320`); a cadeia de hidratação de ilha usa `console.error`/`console.warn` quando a função WASM não existe (`_ref/Leptos/leptos/src/hydration/island_script.js:20-25`, `:60-62`).

## 9. Compilado, runtime, cacheável

Compilado: `view!` (tokens Rust, literais escapados, `Static::<#str>`), `#[component]` (props, serialização de ilha, função de hidratação) e `#[server]` (struct, `PATH`, protocolo, `run_body`). Runtime cliente: grafo reativo, WASM, `Cursor`/`PositionState`, `add_event_listener` e os scripts de hidratação. Runtime servidor: `to_html`/`StreamBuilder` e `ServerFn::run_on_server`. Cacheável: a árvore de tipos e o HTML por request; `html_len()` orienta a capacidade do buffer para reduzir realocações (`_ref/Leptos/tachys/src/view/mod.rs:232-239`), e `Resource` evita reexecutar o fetcher no cliente (`_ref/Leptos/leptos_server/src/resource.rs:547-550`).

## 10. Perguntas comuns

1. **Interação → servidor → DOM:** `ServerFn` gera endpoint tipado; o cliente faz `fetch`, desserializa em `Output`; um `Resource`/`Action` alimenta sinais; efeitos renderizam e `Rndr::set_text`/`set_attribute` atualizam nós (`_ref/Leptos/server_fn/src/codec/mod.rs:1-9`; `_ref/Leptos/tachys/src/renderer/dom.rs:111-118`).
2. **Onde o HTML nasce:** em `RenderHtml::to_html`/`to_html_with_buf` no servidor, ou em `<template>` no cliente; `View` é tipo, não string (`_ref/Leptos/tachys/src/view/mod.rs:241-254`; `_ref/Leptos/tachys/src/view/mod.rs:196-207`).
3. **Escape/CSP/erro:** escape no macro e no `RenderHtml`; nonce em scripts inline; erro tipado em `ServerFnError` (`_ref/Leptos/leptos_macro/src/view/mod.rs:411-416`; `_ref/Leptos/leptos/src/nonce.rs:5-11`; `_ref/Leptos/server_fn/src/error.rs:38-56`).
4. **Compilado/runtime/cache:** macros e trait no build; grafo reativo e DOM no runtime; HTML por request (`_ref/Leptos/server_fn_macro/src/lib.rs:691-708`).
5. **Para template-auy:** copiar o contrato `ServerFn` (PATH, codec, erro) e ilhas/partials explícitas; rejeitar hidratação obrigatória e grafo reativo no cliente como caminho padrão.

## Limites

- Não verificado: integrações HTTP (`integrations/`), roteador, `leptos_dom`, `leptos_hot_reload`, serializers de `leptos_server`, testes, benchmarks e números de desempenho.
- Não verificado: a implementação completa de `leptos_macro/src/view/mod.rs` (2220 linhas), de `server_fn_macro/src/lib.rs` (1632 linhas) e de `tachys/src/ssr/mod.rs` (816 linhas) — apenas as seções citadas foram lidas.
- Não verificado: validade real do CSP gerado, compatibilidade de navegador dos scripts de streaming, ETag/caching de resposta e comportamento de hidratação em execução; nenhum build, teste ou medição foi feito.
- Não verificado: versão declarada em `Cargo.toml`; apenas o commit e os arquivos acima foram conferidos.
