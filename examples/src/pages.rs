//! Páginas do tour: cada rota demonstra uma parte da superfície do `template-auy`.

use std::fmt::Write as _;
use std::sync::LazyLock;

use css_auy::css_static;
use html_auy::{
    Action as FormAction, AttrVal, Caption, CrossOrigin, DataCell, Decoding, ExternalUrl,
    FetchPriority, Field, FieldName, FieldState, HeaderCell, HeightPx, Href, Id, Img, Integrity,
    JsonForScript, JsonGraph, JsonGraphError, LUrl, Label, Lang, Markup, Msg, Page, Phrasing,
    Picture, Regions, Render, Row, ShellData, Src, Table, TableBody, TableHead, Text,
    View as HtmlView, WidthPx, html,
};
use template_auy::prelude::*;
use template_auy::{
    Action, AgentStreamEvent, Asset, AssetKey, AssetManifest, AssetPlan, CacheClass, CachePlan,
    ConfirmAgentEffect, ConfirmationId, ConfirmationOutcome, ConfirmationResult, CsrfToken,
    ExternalFrame, Form, Method, Operation, Partial, PartialId, PartialResponse, Path, Permission,
    Rendered, Sandbox, SeoData, Sha256, StrictPlan, Swap,
};

use crate::state::{AppState, Item};

/// Token CSRF fixo do ambiente de prova.
pub const CSRF: &str = "demo-token";

/// Cliente da SPA servido como asset externo.
pub const SPA_JS: &str = include_str!("../assets/spa.js");

/// Folha CSS gerada em compilação pelo `css-auy`.
pub fn site_css() -> &'static str {
    css_static! {
        palette Var {
            ink = oklch(0.22 0.03 250),
            surface = oklch(0.99 0.005 250),
            accent = oklch(0.93 0.05 250),
            md = 1rem,
            lg = 2rem,
            xl = 20rem
        }
        base {
            body { text: (ink, surface); background: surface; font-size: body; line-height: 1.5; }
            h2 { font-size: lg; }
            nav { text: (ink, accent); background: accent; display: flex; flex-wrap: wrap; gap: md; align-items: center; padding: md; padding-block: md; }
            footer { padding: md; }
            pre { background: ink; padding: md; radius: sm; }
            code { text: (surface, ink); font-size: sm; }
            ol { padding: md; }
            table { background: surface; }
            th { text: (ink, accent); background: accent; padding: md; }
            td { padding: md; }
            input { padding: md; }
            button { text: (surface, ink); background: ink; padding: md; radius: sm; }
        }
        components {
            Hero => { text: (ink, accent); background: accent; padding: md; padding-block: md; radius: sm; }
            Eyebrow => { font-size: sm; }
            Headline => { font-size: 2xl; line-height: 1.1; }
            Lead => { font-size: lg; }
            Actions => { display: flex; flex-wrap: wrap; gap: md; align-items: center; padding: md; padding-block: md; }
            Cta => { text: (surface, ink); background: ink; padding: md; radius: sm; }
            Grid => { display: flex; flex-wrap: wrap; gap: md; align-items: start; padding: md; padding-block: md; }
            Card => { text: (ink, accent); background: accent; padding: md; padding-block: md; radius: sm; inline-size: xl; }
            Card:hover => { background: surface; }
            Panel => { text: (ink, accent); background: accent; padding: md; padding-block: md; radius: sm; }
            Stats => { display: flex; flex-wrap: wrap; gap: lg; padding: md; padding-block: md; }
            Brand => { font-size: lg; }
            Section => { padding-block: md; }
            Band => { text: (ink, surface); background: surface; padding-block: md; }
            Tag => { font-size: sm; padding: md; radius: sm; background: surface; }
        }
    }
    .as_str()
}

/// SRI `sha256-…` do texto.
fn sri_text(text: &str) -> String {
    use sha2::{Digest, Sha256 as Hasher};
    let digest = Hasher::digest(text.as_bytes());
    format!("sha256-{}", base64(&digest))
}

/// SRI da folha servida em `/assets/app.css`.
pub fn css_integrity() -> Option<Integrity<'static>> {
    static SRI: LazyLock<String> = LazyLock::new(|| sri_text(site_css()));
    let text: &'static str = SRI.as_str();
    Integrity::parse(text)
}

/// SRI do cliente da SPA.
pub fn js_integrity() -> Option<Integrity<'static>> {
    static SRI: LazyLock<String> = LazyLock::new(|| sri_text(SPA_JS));
    let text: &'static str = SRI.as_str();
    Integrity::parse(text)
}

fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let b0 = u32::from(chunk[0]);
        let b1 = u32::from(*chunk.get(1).unwrap_or(&0));
        let b2 = u32::from(*chunk.get(2).unwrap_or(&0));
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(ALPHABET[((n >> 18) & 0x3f) as usize] as char);
        out.push(ALPHABET[((n >> 12) & 0x3f) as usize] as char);
        if chunk.len() > 1 {
            out.push(ALPHABET[((n >> 6) & 0x3f) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(ALPHABET[(n & 0x3f) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

/// Mensagem de navegação.
#[derive(Clone, Copy)]
struct Nav;

impl Msg for Nav {
    fn as_str(self) -> &'static str {
        "Principal"
    }
}

/// Mensagem de rótulo de campo.
#[derive(Clone, Copy)]
struct FieldLabel;

impl Msg for FieldLabel {
    fn as_str(self) -> &'static str {
        "Campo"
    }
}

fn lang() -> Lang {
    Lang::parse("pt-BR").unwrap_or(Lang::EN)
}

fn csrf() -> Option<CsrfToken<'static>> {
    CsrfToken::new(CSRF)
}

fn form_action(path: &'static str) -> Option<FormAction<'static>> {
    LUrl::new(path).map(FormAction::new)
}

fn internal(path: &'static str) -> Option<Href<'static>> {
    LUrl::new(path).map(Href::internal)
}

/// Operação de gravação de item.
#[derive(Clone, Copy)]
struct SaveItem;

impl Operation for SaveItem {
    fn id(self) -> &'static str {
        "save-item"
    }
}

/// Caminho já registrado pelo consumidor.
struct ItemsPath;

impl Path for ItemsPath {
    fn as_str(&self) -> &'static str {
        "/form"
    }
}

/// Permissão exigida pela operação; quem decide é o middleware.
struct ItemsWrite;

impl Permission for ItemsWrite {
    fn id(self) -> &'static str {
        "items.write"
    }
}

/// Validação executada no servidor, com entrada e saída tipadas.
pub struct ValidateItem;

impl ServerFn<(String, u32), (String, u32)> for ValidateItem {
    type Error = &'static str;

    fn call(input: (String, u32)) -> Result<(String, u32), Self::Error> {
        let (name, qty) = input;
        if name.trim().is_empty() {
            return Err("Informe o nome do item.");
        }
        if qty == 0 {
            return Err("A quantidade deve ser maior que zero.");
        }
        Ok((String::from(name.trim()), qty))
    }
}

/// Validação do formulário, reexportada para o adaptador de exemplo.
pub fn validate_item(name: &str, qty: u32) -> Result<(String, u32), &'static str> {
    ValidateItem::call((String::from(name), qty))
}

fn nav() -> Markup {
    html! {
        nav aria_label=(Label::text(Nav)) {
            strong class="brand" { Text::new("auy") }
            a href="/" { Text::new("Início") }
            a href="/spa" { Text::new("SPA") }
            a href="/multi" { Text::new("Múltiplas páginas") }
            a href="/dynamic" { Text::new("Dinâmico") }
            a href="/table" { Text::new("Tabela") }
            a href="/form" { Text::new("Formulário") }
            a href="/assets" { Text::new("Assets e cache") }
            a href="/integration" { Text::new("Integração") }
            a href="/agent" { Text::new("Agente") }
        }
    }
}

fn footer() -> Markup {
    html! {
        footer {
            p { Text::new("template-auy · ambiente de prova · dado muda, forma não") }
        }
    }
}

/// Link interno tipado: a URL passa por `LUrl` e o `<a>` só existe com `Href` válido.
struct Link {
    to: &'static str,
    children: Markup,
}

impl Component for Link {
    fn render(self) -> Markup {
        match internal(self.to) {
            Some(href) => html! { a href=(href) { (self.children) } },
            None => html! { span { (self.children) } },
        }
    }
}

/// Chamada de ação com classe própria; o destino continua tipado.
struct Cta {
    to: &'static str,
    children: Markup,
}

impl Component for Cta {
    fn render(self) -> Markup {
        match internal(self.to) {
            Some(href) => html! { a class="cta" href=(href) { (self.children) } },
            None => html! { span class="cta" { (self.children) } },
        }
    }
}

/// Shell comum: toda página compartilha a mesma base tipada.
fn base_assets() -> html_auy::Assets {
    let mut assets = html_auy::Assets::new();
    if let Some(css) = Asset::style("/assets/app.css") {
        let css = match css_integrity() {
            Some(integrity) => css.with_integrity(integrity, CrossOrigin::Anonymous),
            None => css,
        };
        assets.extend([css]);
    }
    assets
}

pub fn shell(title: &'static str, heading: &'static str, content: Markup) -> String {
    shell_assets(title, heading, content, base_assets())
}

fn shell_assets(
    title: &'static str,
    heading: &'static str,
    content: Markup,
    assets: html_auy::Assets,
) -> String {
    let data = ShellData::new(Text::new(title), Text::new(heading), lang())
        .skip(Text::new("Pular para o conteúdo"))
        .description(Text::new("Ambiente de prova do template-auy."))
        .assets(assets)
        .regions(Regions::new().header(nav()).footer(footer()));
    let page = Page::new(&data, HtmlView::new(content));
    String::from(page.markup().as_str())
}

/// Página inicial: mapa do tour.
pub fn home() -> String {
    let content = view! {
        section class=(Class::new("hero")) aria_labelledby=(AttrVal::new("hero-title")) {
            p class=(Class::new("eyebrow")) { Text::new("AUY · família SSR compilada") }
            h2 id=(Id::new("hero-title")) class=(Class::new("headline")) {
                Text::new("HTML, CSS e templates tipados. A página é um artefato, não uma árvore mutável.")
            }
            p class=(Class::new("lead")) {
                Text::new("Uma família Rust para construir páginas server-side com contrato: escape por posição, bytes canônicos e metadados de cache, assets e partials no mesmo resultado.")
            }
            div class=(Class::new("actions")) {
                Cta props(to: "/spa") { Text::new("Ver a SPA") }
                Cta props(to: "/table") { Text::new("Ver tabela") }
                Link props(to: "/assets") { Text::new("Metadados e assets") }
            }
        }

        section class=(Class::new("section")) aria_labelledby=(AttrVal::new("crates")) {
            h2 id=(Id::new("crates")) class=(Class::new("headline")) { Text::new("Três crates, uma fronteira") }
            div class=(Class::new("grid")) {
                article class=(Class::new("card")) {
                    h3 { Text::new("html-auy") }
                    span class=(Class::new("tag")) { Text::new("emissor") }
                    p { Text::new("Markup, shell, campos, mídia, tabela estrutural e semântica. O escape é decidido pelo contexto e não existe Raw.") }
                }
                article class=(Class::new("card")) {
                    h3 { Text::new("css-auy") }
                    span class=(Class::new("tag")) { Text::new("folha") }
                    p { Text::new("Tokens, camadas, contraste e auditoria. CSS é artefato validado em compilação, não string solta no handler.") }
                }
                article class=(Class::new("card")) {
                    h3 { Text::new("template-auy") }
                    span class=(Class::new("tag")) { Text::new("composição") }
                    p { Text::new("view! valida a AST, projeta html! e devolve Markup com metadados de operação, asset e partial.") }
                }
            }
        }

        section class=(Class::new("band")) aria_labelledby=(AttrVal::new("flow")) {
            h2 id=(Id::new("flow")) class=(Class::new("headline")) { Text::new("O caminho de uma página") }
            ol {
                li { Text::new("O middleware decide identidade, sessão, rota e autorização.") }
                li { Text::new("A view valida elemento, atributo, posição de escape e efeito antes do codegen.") }
                li { Text::new("O codegen emite html! tipado; nenhum template é interpretado em runtime.") }
                li { Text::new("O adaptador publica os bytes, o ETag, a CSP e o plano de assets.") }
            }
            pre {
                code {
                    Text::new("middleware/roteador decide\n        ↓\nview!/AST valida e projeta\n        ↓\nMarkup canônico + metadados\n        ↓\nadaptador publica headers")
                }
            }
        }

        section class=(Class::new("section")) aria_labelledby=(AttrVal::new("security")) {
            h2 id=(Id::new("security")) class=(Class::new("headline")) { Text::new("Segurança por construção") }
            div class=(Class::new("grid")) {
                article class=(Class::new("card")) {
                    h3 { Text::new("Sem escape hatch") }
                    p { Text::new("Não existe Raw, |safe ou PreEscaped. HTML confiável só nasce de um produtor registrado.") }
                }
                article class=(Class::new("card")) {
                    h3 { Text::new("Escape por posição") }
                    p { Text::new("href aceita Href, class aceita CssIdent, texto aceita Msg, Text ou SemanticNode. String crua não compila.") }
                }
                article class=(Class::new("card")) {
                    h3 { Text::new("CSP estática") }
                    p { Text::new("Sem nonce em HTML cacheável. Script é asset externo versionado; JSON vira dado escapado.") }
                }
                article class=(Class::new("card")) {
                    h3 { Text::new("Terceiro isolado") }
                    p { Text::new("ExternalFrame nasce com sandbox mínimo; markup direto exige TrustedMarkup com política e dono.") }
                }
            }
            pre {
                code {
                    Text::new("// não compila: texto cru no emissor\np { \"usuário\" }\n\n// compila: o tipo escolhe o escape\np { Text::new(&usuario) }")
                }
            }
        }

        section class=(Class::new("band")) aria_labelledby=(AttrVal::new("bytes")) {
            h2 id=(Id::new("bytes")) class=(Class::new("headline")) { Text::new("Bytes canônicos") }
            p { Text::new("A mesma entrada produz os mesmos bytes: atributos seguem a spec, classes são ordenadas e o ETag é o SHA-256 do corpo servido.") }
            pre {
                code {
                    Text::new("view! { p class=(Class::new(\"b a\")) { Text::new(\"x\") } }\n// => <p class=\"a b\">x</p>")
                }
            }
        }

        section class=(Class::new("section")) aria_labelledby=(AttrVal::new("runtime")) {
            h2 id=(Id::new("runtime")) class=(Class::new("headline")) { Text::new("Dado em runtime, forma em compilação") }
            p { Text::new("Blocos @if, @for e @match avaliam valores no request. FieldState carrega valor, erro e ajuda; PartialResponse troca região, foco e anúncio; AssetPlan resolve o que já foi declarado.") }
            pre {
                code {
                    Text::new("@for item in items {\n    li { Text::new(&item.name) }\n}")
                }
            }
            p { Text::new("Não existe render(template, context), nome de elemento interpolado nem estado serializado no cliente.") }
        }

        section class=(Class::new("band")) aria_labelledby=(AttrVal::new("surface")) {
            h2 id=(Id::new("surface")) class=(Class::new("headline")) { Text::new("Tabelas, formulários e assets") }
            div class=(Class::new("grid")) {
                article class=(Class::new("card")) {
                    h3 { Text::new("Tabela estrutural") }
                    p { Text::new("Caption obrigatório, th com scope, span só com headers e região rolável nomeada.") }
                    Link props(to: "/table") { Text::new("Abrir tabela") }
                }
                article class=(Class::new("card")) {
                    h3 { Text::new("Formulário tipado") }
                    p { Text::new("Field, FieldState, CSRF e método fechado; erro de campo liga aria-invalid e aria-describedby.") }
                    Link props(to: "/form") { Text::new("Abrir formulário") }
                }
                article class=(Class::new("card")) {
                    h3 { Text::new("Assets e cache") }
                    p { Text::new("Manifesto, política, prioridade, SRI, ordem, ETag e CSP como metadados que o adaptador publica.") }
                    Link props(to: "/assets") { Text::new("Abrir metadados") }
                }
            }
        }

        section class=(Class::new("section")) aria_labelledby=(AttrVal::new("quality")) {
            h2 id=(Id::new("quality")) class=(Class::new("headline")) { Text::new("Qualidade medida") }
            dl class=(Class::new("stats")) {
                dt { Text::new("Toolchain") }
                dd { Text::new("Rust 1.100") }
                dt { Text::new("MSRV") }
                dd { Text::new("1.92") }
                dt { Text::new("Unsafe") }
                dd { Text::new("forbid") }
                dt { Text::new("Família") }
                dd { Text::new("3 crates") }
            }
            p { Text::new("Os gates rodam no CI: fmt, clippy com -D warnings, testes, deny, audit, docs, MSRV e verify. Teclado, leitor de tela e contraste composto seguem como verificação humana.") }
        }

        section class=(Class::new("band")) aria_labelledby=(AttrVal::new("run")) {
            h2 id=(Id::new("run")) class=(Class::new("headline")) { Text::new("Rodar este ambiente") }
            pre {
                code {
                    Text::new("cd examples\nmake show     # servidor + navegador\nmake html     # HTML final em out/\nmake test")
                }
            }
            p { Text::new("O HTML final de qualquer rota também está em /raw?path=/rota.") }
        }
    }
    .markup;
    shell("Início", "template-auy", content)
}

/// SPA: uma página, várias regiões trocadas por partial.
pub fn spa() -> String {
    let Some(token) = csrf() else {
        return shell("SPA", "SPA", html! { p { Text::new("CSRF indisponível") } });
    };
    let Some(counter_action) = form_action("/partial/counter") else {
        return shell("SPA", "SPA", html! { p { Text::new("ação inválida") } });
    };
    let Some(items_action) = form_action("/partial/items") else {
        return shell("SPA", "SPA", html! { p { Text::new("ação inválida") } });
    };
    let counter_form = Form::open(
        &counter_action,
        Method::Post(token),
        html! { button type="submit" { Text::new("+1 no contador") } },
    );
    let add_form = Form::open(
        &items_action,
        Method::Post(token),
        html! {
            input type="hidden" name="mode" value="add";
            label for="spa-name" { Text::new("Nome") }
            input type="text" id="spa-name" name="name" required=(true);
            button type="submit" { Text::new("Adicionar item") }
        },
    );
    let filter_form = Form::open(
        &items_action,
        Method::Post(token),
        html! {
            input type="hidden" name="mode" value="filter";
            label for="spa-filter" { Text::new("Filtrar") }
            input type="search" id="spa-filter" name="q" placeholder="nome";
            button type="submit" { Text::new("Filtrar") }
        },
    );
    let content = view! {
        section aria_labelledby=(AttrVal::new("spa")) {
            h2 id=(Id::new("spa")) { Text::new("SPA por parciais") }
            p { Text::new("O cliente não interpreta template: ele pede o fragmento e troca o alvo declarado.") }
            div id=(Id::new("status")) aria_live="polite" {}
            div id=(Id::new("counter")) { Text::new("0") }
            (counter_form)
            h3 { Text::new("Itens") }
            div id=(Id::new("items")) { (table_markup(&AppState::new(), "")) }
            div { (add_form) }
            div { (filter_form) }
        }
    }
    .markup;
    let mut assets = base_assets();
    if let Some(script) = Asset::classic_script("/assets/spa.js") {
        let script = match js_integrity() {
            Some(integrity) => script.with_integrity(integrity, CrossOrigin::Anonymous),
            None => script,
        };
        assets.extend([script]);
    }
    shell_assets("SPA", "SPA", content, assets)
}

/// Múltiplas páginas: mesma base, conteúdo diferente.
pub fn multi(page: MultiPage) -> String {
    let (title, heading, content) = match page {
        MultiPage::Home => (
            "Múltiplas páginas",
            "Múltiplas páginas",
            html! {
                section {
                    h2 { Text::new("Uma base, várias páginas") }
                    p { Text::new("Toda rota passa pelo mesmo shell tipado; só o conteúdo muda.") }
                    p { a href="/multi/about" { Text::new("Sobre") } }
                    p { a href="/multi/contact" { Text::new("Contato") } }
                }
            },
        ),
        MultiPage::About => (
            "Sobre",
            "Sobre",
            html! {
                article {
                    h2 { Text::new("Base aninhada") }
                    p { Text::new("Esta página usa um shell interno de artigo dentro do shell comum.") }
                    p { a href="/multi" { Text::new("Voltar") } }
                }
            },
        ),
        MultiPage::Contact => (
            "Contato",
            "Contato",
            html! {
                section {
                    h2 { Text::new("Contato") }
                    p { Text::new("A navegação completa é recarregada: sem estado no cliente.") }
                    p { a href="/multi" { Text::new("Voltar") } }
                }
            },
        ),
    };
    shell(title, heading, content)
}

/// Rotas da seção de múltiplas páginas.
#[derive(Clone, Copy)]
pub enum MultiPage {
    /// Índice.
    Home,
    /// Sobre.
    About,
    /// Contato.
    Contact,
}

/// Página dinâmica: contador e itens mudam por POST com redirect 303.
pub fn dynamic(state: &AppState) -> String {
    let counter = state.counter();
    let items = state.items();
    let Some(action) = form_action("/dynamic/increment") else {
        return shell(
            "Dinâmico",
            "Dinâmico",
            html! { p { Text::new("ação inválida") } },
        );
    };
    let Some(token) = csrf() else {
        return shell(
            "Dinâmico",
            "Dinâmico",
            html! { p { Text::new("CSRF indisponível") } },
        );
    };
    let increment = Form::open(
        &action,
        Method::Post(token),
        html! { button type="submit" { Text::new("Incrementar") } },
    );
    let content = view! {
        section aria_labelledby=(AttrVal::new("dyn")) {
            h2 id=(Id::new("dyn")) { Text::new("Dados em runtime") }
            p { Text::new("O HTML é recomposto a cada request; a forma dos elementos é fixa.") }
            p { Text::new("Contador:") strong { Text::new(&counter.to_string()) } }
            (increment)
            h3 { Text::new("Itens") }
            ul {
                @for item in items {
                    li {
                        Text::new(&item.name)
                        Text::new(if item.active { " (ativo)" } else { " (inativo)" })
                    }
                }
            }
        }
    }
    .markup;
    shell("Dinâmico", "Dinâmico", content)
}

/// Tabela estrutural com filtro de nome.
pub fn table(state: &AppState, filter: &str) -> String {
    let rows = table_markup(state, filter);
    let Some(action) = form_action("/table") else {
        return shell(
            "Tabela",
            "Tabela",
            html! { p { Text::new("ação inválida") } },
        );
    };
    let filter_form = Form::open(
        &action,
        Method::Get,
        html! {
            label for="q" { Text::new("Filtrar por nome") }
            input type="search" id="q" name="q" value=(AttrVal::new(filter));
            button type="submit" { Text::new("Filtrar") }
        },
    );
    let content = view! {
        section aria_labelledby=(AttrVal::new("tab")) {
            h2 id=(Id::new("tab")) { Text::new("Tabela estrutural") }
            (filter_form)
            div id=(Id::new("items")) { (rows) }
        }
    }
    .markup;
    shell("Tabela", "Tabela", content)
}

/// Markup da tabela, usado na página e no partial.
pub fn table_markup(state: &AppState, filter: &str) -> Markup {
    let Some(caption) = Caption::new(Phrasing::text(Text::new("Itens em estoque"))) else {
        return Markup::concat([]);
    };
    let head = TableHead::new(
        Row::new(HeaderCell::column(Phrasing::text(Text::new("Nome"))).into())
            .cell(HeaderCell::column(Phrasing::text(Text::new("Qtd"))).into())
            .cell(HeaderCell::column(Phrasing::text(Text::new("Status"))).into()),
    );
    let filtered: Vec<&Item> = state
        .items()
        .iter()
        .filter(|item| {
            filter.is_empty() || item.name.to_lowercase().contains(&filter.to_lowercase())
        })
        .collect();
    let mut body = TableBody::new();
    for item in filtered {
        let Some(row) = Row::from_cells([
            HeaderCell::row(Phrasing::text(Text::new(&item.name))).into(),
            DataCell::new(Text::new(&item.qty.to_string()).render()).into(),
            DataCell::new(Text::new(if item.active { "ativo" } else { "inativo" }).render()).into(),
        ]) else {
            continue;
        };
        body = body.row(row);
    }
    if body.is_empty()
        && let Some(row) = Row::empty_state(3, Text::new("Nenhum item encontrado").render())
    {
        body = body.row(row);
    }
    Table::new(caption, head, body)
        .scrollable(Label::text(Nav))
        .render()
        .unwrap_or_else(|_| Markup::concat([]))
}

/// Formulário tipado; `error` é dado de runtime que muda o estado do campo.
pub fn form(error: Option<&str>) -> String {
    let Some(action) = form_action("/form") else {
        return shell(
            "Formulário",
            "Formulário",
            html! { p { Text::new("ação inválida") } },
        );
    };
    let Some(token) = csrf() else {
        return shell(
            "Formulário",
            "Formulário",
            html! { p { Text::new("CSRF indisponível") } },
        );
    };
    let Some(partial) = PartialId::new("items") else {
        return shell(
            "Formulário",
            "Formulário",
            html! { p { Text::new("partial inválido") } },
        );
    };
    let operation = SaveItem.id();
    let path = ItemsPath.as_str();
    let permission = ItemsWrite.id();
    let action_meta = Action::new(SaveItem, Method::Post(token)).partial(partial, Swap::Inner);
    let swap = action_meta.swap().as_str();
    let mut state = FieldState::new(AttrVal::new("")).required(true);
    if let Some(error) = error {
        state = state.error(Text::new(error));
    }
    let children = html! {
        (Field::text(FieldName::new("name"), FieldLabel, &state))
        label for="qty" { Text::new("Quantidade") }
        input type="number" id="qty" name="qty" min="1" max="99" value="1";
        button type="submit" { Text::new("Salvar item") }
    };
    let form = Form::open(&action, Method::Post(token), children);
    let content = view! {
        section aria_labelledby=(AttrVal::new("f")) {
            h2 id=(Id::new("f")) { Text::new("Formulário") }
            p { Text::new("O token CSRF e o método vêm do tipo, não de string solta.") }
            (form)
            dl {
                dt { Text::new("Operação") }
                dd { Text::new(operation) }
                dt { Text::new("Caminho") }
                dd { Text::new(path) }
                dt { Text::new("Permissão") }
                dd { Text::new(permission) }
                dt { Text::new("Troca") }
                dd { Text::new(swap) }
            }
            p { Link props(to: "/table") { Text::new("Ver tabela") } }
        }
    }
    .markup;
    shell("Formulário", "Formulário", content)
}

/// Assets e metadados de resposta: ETag, cache, CSP e plano estrito.
pub fn assets() -> String {
    let Some(key) = AssetKey::new("app.css") else {
        return shell(
            "Assets",
            "Assets",
            html! { p { Text::new("chave inválida") } },
        );
    };
    let Some(asset) = Asset::style("/assets/app.css") else {
        return shell(
            "Assets",
            "Assets",
            html! { p { Text::new("asset inválido") } },
        );
    };
    let Ok(manifest) = AssetManifest::new().insert(key, asset) else {
        return shell(
            "Assets",
            "Assets",
            html! { p { Text::new("manifesto inválido") } },
        );
    };
    let Ok(plan) = manifest.plan(&[key]) else {
        return shell(
            "Assets",
            "Assets",
            html! { p { Text::new("plano inválido") } },
        );
    };
    let Some(etag) =
        Sha256::parse("1111111111111111111111111111111111111111111111111111111111111111")
    else {
        return shell(
            "Assets",
            "Assets",
            html! { p { Text::new("etag inválida") } },
        );
    };
    let view = view! {
        ul {
            @for asset in plan_strict(&plan) {
                li { Text::new(asset.href()) }
            }
        }
    };
    let rendered = Rendered::new(
        view.markup,
        CachePlan::new(CacheClass::Public, etag),
        plan,
        SeoData::new().graph_version("demo/1"),
    );
    let cache = rendered.cache();
    let etag = cache.etag().as_str();
    let vary = cache.vary_header();
    let csp = cache.csp_plan().header();
    let content = view! {
        section aria_labelledby=(AttrVal::new("a")) {
            h2 id=(Id::new("a")) { Text::new("Assets e metadados") }
            p { Text::new("O adaptador publica headers; a view não escreve HTTP.") }
            dl {
                dt { Text::new("Cache-Control") }
                dd { Text::new(cache.class().cache_control()) }
                dt { Text::new("ETag") }
                dd { Text::new(etag) }
                dt { Text::new("Vary") }
                dd { Text::new(&vary) }
                dt { Text::new("CSP") }
                dd { Text::new(&csp) }
            }
            (rendered.markup())
        }
    }
    .markup;
    shell("Assets", "Assets", content)
}

fn plan_strict(plan: &AssetPlan<StrictPlan>) -> html_auy::Assets {
    plan.strict().unwrap_or_else(|_| html_auy::Assets::new())
}

/// JSON escapado e iframe de terceiro com sandbox mínimo.
pub fn integration() -> String {
    let json = JsonForScript::try_graph(&DemoGraph).ok();
    let frame = ExternalUrl::parse("https://example.com").and_then(|url| {
        ExternalFrame::new(url, Text::new("Exemplo externo"), HeightPx::new(240))
            .ok()
            .map(|frame| frame.sandbox(Sandbox::empty()).render())
    });
    let img = Src::parse("/hero.png").map(|src| {
        Picture::new(
            Img::new(
                src,
                html_auy::Alt::new("Frota").expect("alt"),
                WidthPx::new(640),
                HeightPx::new(360),
            )
            .lazy()
            .decoding(Decoding::Async)
            .fetchpriority(FetchPriority::Low),
        )
        .render()
    });
    let external = ExternalUrl::parse("https://example.com").map(|url| {
        html! {
            p { a href=(Href::external(url)) target="_blank" rel="noopener noreferrer" { Text::new("Exemplo externo") } }
        }
    });
    let content = view! {
        section aria_labelledby=(AttrVal::new("i")) {
            h2 id=(Id::new("i")) { Text::new("Integração") }
            p { Text::new("JSON passa por JsonForScript; terceiro entra por ExternalFrame com sandbox.") }
            @if let Some(json) = json { (json) }
            @if let Some(frame) = frame { (frame) }
            @if let Some(img) = img { (img) }
            @if let Some(external) = external { (external) }
        }
    }
    .markup;
    shell("Integração", "Integração", content)
}

/// Grafo JSON de demonstração.
struct DemoGraph;

impl JsonGraph for DemoGraph {
    fn write_json(&self, out: &mut String) -> Result<(), JsonGraphError> {
        out.push_str(r#"{"@context":"https://schema.org","name":"<demo>","items":[1,2]}"#);
        Ok(())
    }
}

/// Confirmação de efeito do agente: formulário nativo com CSRF e id opaco.
pub fn agent() -> String {
    let Some(token) = csrf() else {
        return shell(
            "Agente",
            "Agente",
            html! { p { Text::new("CSRF indisponível") } },
        );
    };
    let Some(id) = ConfirmationId::try_new("demo:1") else {
        return shell("Agente", "Agente", html! { p { Text::new("id inválido") } });
    };
    let Some(action) = form_action("/agent/confirm") else {
        return shell(
            "Agente",
            "Agente",
            html! { p { Text::new("ação inválida") } },
        );
    };
    let form = confirmation_form(
        &action,
        token,
        &id,
        Text::new("Aceitar"),
        Text::new("Recusar"),
    );
    let result = ConfirmationResult::new(id.clone(), ConfirmationOutcome::Applied);
    let event = AgentStreamEvent::InterruptRequested;
    let accept = ConfirmAgentEffect.id();
    let content = view! {
        section aria_labelledby=(AttrVal::new("ag")) {
            h2 id=(Id::new("ag")) { Text::new("Agente") }
            p { Text::new("A view só emite os caminhos; autorização e transporte ficam no adaptador.") }
            p { Text::new("Evento:") code { Text::new(event.fragment().partial_id().as_str()) } }
            p { Text::new("Resultado:") code { Text::new(result.outcome().as_str()) } }
            p { Text::new("Aceite:") code { Text::new(accept) } }
            (form)
        }
    }
    .markup;
    shell("Agente", "Agente", content)
}

/// Rotas exportáveis em `make html`.
pub fn export_routes(state: &AppState) -> Vec<(&'static str, String)> {
    vec![
        ("index.html", home()),
        ("spa.html", spa()),
        ("multi.html", multi(MultiPage::Home)),
        ("about.html", multi(MultiPage::About)),
        ("contact.html", multi(MultiPage::Contact)),
        ("dynamic.html", dynamic(state)),
        ("table.html", table(state, "")),
        ("form.html", form(None)),
        ("assets.html", assets()),
        ("integration.html", integration()),
        ("agent.html", agent()),
    ]
}

/// Fragmento do contador.
pub fn counter_partial(value: i64) -> String {
    let mut out = String::new();
    write!(out, "<strong>{value}</strong>").unwrap_or(());
    out
}

/// Fragmento da tabela, com foco e região viva declarados.
pub fn table_partial(state: &AppState, filter: &str) -> String {
    let Some(id) = PartialId::new("items") else {
        return String::new();
    };
    let markup = table_markup(state, filter);
    let response = PartialResponse::new(id, Partial::new(markup)).live_region(Id::new("status"));
    response
        .markup()
        .map_or_else(String::new, |markup| String::from(markup.as_str()))
}

/// Página 404 do ambiente de prova.
pub fn not_found() -> String {
    let content = html! {
        section {
            h2 { Text::new("Rota não encontrada") }
            p { a href="/" { Text::new("Voltar ao início") } }
        }
    };
    shell("404", "404", content)
}

#[cfg(test)]
mod tests {
    use super::{
        MultiPage, agent, assets, css_integrity, dynamic, form, home, integration, js_integrity,
        multi, site_css, spa, table,
    };
    use crate::state::AppState;

    #[test]
    fn pages_share_the_typed_shell() {
        let page = home();
        assert!(page.contains("lang=\"pt-BR\""));
        assert!(page.contains("<main"));
        assert!(page.contains("template-auy"));
    }

    #[test]
    fn spa_declares_partial_targets_and_client() {
        let page = spa();
        assert!(page.contains("id=\"counter\""));
        assert!(page.contains("id=\"items\""));
        assert!(page.contains("/partial/items"));
        assert!(page.contains("/assets/spa.js"));
    }

    #[test]
    fn table_is_structural() {
        let page = table(&AppState::new(), "");
        assert!(page.contains("<caption>Itens em estoque</caption>"));
        assert!(page.contains("<th scope=\"col\">"));
        assert!(page.contains("<th scope=\"row\">"));
        assert!(page.contains("<tbody>"));
    }

    #[test]
    fn form_exposes_operation_and_csrf() {
        let page = form(None);
        assert!(page.contains("_token"));
        assert!(page.contains("save-item"));
        assert!(page.contains("items.write"));
    }

    #[test]
    fn runtime_pages_change_data_not_shape() {
        let state = AppState::new();
        let before = dynamic(&state);
        let after = table(&state, "Porca");
        assert!(before.contains("Parafuso"));
        assert!(after.contains("Porca"));
        assert!(!after.contains("Parafuso"));
    }

    #[test]
    fn integration_and_agent_render() {
        let integration = integration();
        assert!(integration.contains("<iframe"));
        assert!(integration.contains("sandbox"));
        let agent = agent();
        assert!(agent.contains("confirmation_id"));
        assert!(agent.contains("accept"));
    }

    #[test]
    fn metadata_and_multi_pages_render() {
        assert!(assets().contains("Cache-Control"));
        assert!(multi(MultiPage::About).contains("Base aninhada"));
    }

    #[test]
    fn css_and_sri_are_available() {
        assert!(site_css().contains("@layer"));
        assert!(css_integrity().is_some());
        assert!(js_integrity().is_some());
    }
}
