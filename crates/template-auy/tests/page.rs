//! Composição de página: regiões tipadas, posse do h1 e assets em posição explícita.

#![expect(
    clippy::expect_used,
    reason = "teste com entradas fixas e válidas; expect é diagnóstico"
)]

use html_auy::{Id, Regions, ShellData};
use template_auy::prelude::*;

fn lang() -> Lang {
    Lang::parse("pt-BR").expect("idioma válido")
}

fn shell() -> ShellData<'static> {
    ShellData::new(Text::new("Documento"), Text::new("Título do shell"), lang())
}

fn plan(entries: &[(&'static str, Asset)]) -> AssetPlan<StrictPlan> {
    let mut plan = AssetPlan::new();
    for (key, asset) in entries {
        let key = AssetKey::new(key).expect("chave válida");
        plan = plan.insert_strict(key, *asset).expect("plano estrito");
    }
    plan
}

fn cache() -> CachePlan {
    let etag = Sha256::parse("1111111111111111111111111111111111111111111111111111111111111111")
        .expect("hash válido");
    CachePlan::new(CacheClass::Public, etag)
}

#[test]
fn single_document_with_typed_regions_and_assets() {
    let main = view! {
        @asset("app.js", body_end);
        h1 { Text::new("Título da página") }
        p { Text::new("corpo") }
    };
    let header = view! { header { p { Text::new("topo") } } };
    let footer = view! {
        @asset("app.js", body_end);
        footer { p { Text::new("base") } }
    };
    let css = Asset::style("/assets/app.css").expect("css");
    let js = Asset::script("/assets/app.js").expect("js");
    let plan = plan(&[("app.css", css), ("app.js", js)]);
    let data = shell()
        .skip(Text::new("Pular para o conteúdo"))
        .main_id(Id::new("conteudo"));

    let rendered = TemplatePage::new(main)
        .header(header)
        .footer(footer)
        .finish(&data, cache(), SeoData::new(), plan)
        .expect("página válida");
    let html = rendered.markup().as_str();

    assert_eq!(html.matches("<h1>").count(), 1);
    assert!(html.contains("<main id=\"conteudo\" tabindex=\"-1\"><h1>Título da página</h1>"));
    assert!(html.contains("<a class=\"skip-link\" href=\"#conteudo\">"));
    assert!(!html.contains("Título do shell"));

    let header_at = html.find("<header>").expect("header");
    let main_at = html.find("<main").expect("main");
    let footer_at = html.find("<footer>").expect("footer");
    let script_at = html.find("/assets/app.js").expect("script");
    let head_end = html.find("</head>").expect("fim do head");
    let css_at = html.find("/assets/app.css").expect("css");
    assert!(css_at < head_end);
    assert!(header_at < main_at && main_at < footer_at);
    assert!(footer_at < script_at);
    assert_eq!(html.matches("/assets/app.js").count(), 1);
}

#[test]
fn status_id_moves_the_live_region_id() {
    let data = shell().status_id(Id::new("anuncios"));
    let main = view! { h1 { Text::new("Título") } };
    let rendered = TemplatePage::new(main)
        .finish(&data, cache(), SeoData::new(), plan(&[]))
        .expect("página válida");
    let html = rendered.markup().as_str();
    assert!(html.contains("<div id=\"anuncios\" role=\"status\" aria-atomic=\"true\"></div>"));
    assert!(!html.contains("id=\"status\""));
}

#[test]
fn main_without_h1_keeps_shell_heading() {
    let main = view! { p { Text::new("corpo") } };
    let rendered = TemplatePage::new(main)
        .finish(&shell(), cache(), SeoData::new(), plan(&[]))
        .expect("página válida");
    let html = rendered.markup().as_str();
    assert_eq!(html.matches("<h1>").count(), 1);
    assert!(html.contains("<main id=\"main\" tabindex=\"-1\"><h1>Título do shell</h1>"));
}

#[test]
fn duplicate_h1_in_main_is_rejected() {
    let main = view! {
        h1 { Text::new("um") }
        h1 { Text::new("dois") }
    };
    let error = TemplatePage::new(main)
        .finish(&shell(), cache(), SeoData::new(), plan(&[]))
        .expect_err("dois h1");
    assert_eq!(error.code(), "page.heading");
}

#[test]
fn h1_in_region_is_rejected() {
    let main = view! { p { Text::new("corpo") } };
    let header = view! { h1 { Text::new("fora") } };
    let error = TemplatePage::new(main)
        .header(header)
        .finish(&shell(), cache(), SeoData::new(), plan(&[]))
        .expect_err("h1 em região");
    assert_eq!(error.code(), "page.heading");
}

#[test]
fn declared_asset_missing_from_plan_is_rejected() {
    let main = view! {
        @asset("missing.js", head);
        h1 { Text::new("título") }
    };
    let error = TemplatePage::new(main)
        .finish(&shell(), cache(), SeoData::new(), plan(&[]))
        .expect_err("asset ausente");
    assert_eq!(error.code(), "asset.missing");
}

#[test]
fn conflicting_asset_positions_are_rejected() {
    let main = view! {
        @asset("shared.js", head);
        h1 { Text::new("título") }
    };
    let footer = view! {
        @asset("shared.js", body_end);
        footer { p { Text::new("base") } }
    };
    let js = Asset::script("/assets/shared.js").expect("js");
    let error = TemplatePage::new(main)
        .footer(footer)
        .finish(
            &shell(),
            cache(),
            SeoData::new(),
            plan(&[("shared.js", js)]),
        )
        .expect_err("posição conflitante");
    assert_eq!(error.code(), "page.asset_position");
}

#[test]
fn shell_region_and_page_region_conflict_is_rejected() {
    let data = shell().regions(Regions::new().header(html_auy::html! {
        header { (Text::new("shell")) }
    }));
    let main = view! { h1 { Text::new("título") } };
    let header = view! { header { p { Text::new("página") } } };
    let error = TemplatePage::new(main)
        .header(header)
        .finish(&data, cache(), SeoData::new(), plan(&[]))
        .expect_err("região duplicada");
    assert_eq!(error.code(), "page.region_conflict");
}

#[test]
fn shell_regions_are_preserved_when_page_omits_them() {
    let data = shell().regions(
        Regions::new()
            .header(html_auy::html! { header { (Text::new("shell-topo")) } })
            .footer(html_auy::html! { footer { (Text::new("shell-base")) } }),
    );
    let main = view! { h1 { Text::new("título") } };
    let rendered = TemplatePage::new(main)
        .finish(&data, cache(), SeoData::new(), plan(&[]))
        .expect("página válida");
    let html = rendered.markup().as_str();
    assert!(html.contains("shell-topo"));
    assert!(html.contains("shell-base"));
}

#[test]
fn view_counts_h1_metadata() {
    let none = view! { p { Text::new("x") } };
    let one = view! { h1 { Text::new("x") } };
    let two = view! { h1 { Text::new("x") } h1 { Text::new("y") } };
    assert_eq!(none.h1_count, 0);
    assert_eq!(one.h1_count, 1);
    assert!(one.has_single_h1());
    assert_eq!(two.h1_count, 2);
    assert!(!two.has_single_h1());
}
