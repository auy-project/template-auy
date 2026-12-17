//! Adaptador de exemplo: metadados viram headers sem tipos HTTP na crate.

use html_auy::{Page, ShellData};
use template_auy::prelude::*;

#[derive(Debug, PartialEq, Eq)]
struct HeaderPlan {
    status: u16,
    cache_control: &'static str,
    etag: String,
    vary: String,
    csp: String,
}

fn respond(rendered: &Rendered, if_none_match: Option<&str>) -> HeaderPlan {
    let etag = rendered.cache().etag().as_str();
    let status = if if_none_match == Some(etag) && rendered.cache().class().allows_304() {
        304
    } else {
        200
    };
    HeaderPlan {
        status,
        cache_control: rendered.cache().class().cache_control(),
        etag: String::from(etag),
        vary: rendered.cache().vary_header(),
        csp: rendered.cache().csp_plan().header(),
    }
}

const fn versioned_asset_cache(versioned: bool) -> &'static str {
    if versioned {
        "public, max-age=31536000, immutable"
    } else {
        "public, no-cache"
    }
}

#[test]
fn adapter_emits_304_and_immutable() {
    let view = view! { p { Text::new("x") } };
    let Some(etag) =
        Sha256::parse("1111111111111111111111111111111111111111111111111111111111111111")
    else {
        return;
    };
    let Some(key) = AssetKey::new("app.css") else {
        return;
    };
    let Some(asset) = Asset::style("/assets/app.a1b2c3.css") else {
        return;
    };
    let Ok(plan) = AssetPlan::new().insert_strict(key, asset) else {
        return;
    };
    let rendered = Rendered::new(
        view.markup,
        CachePlan::new(CacheClass::Public, etag.clone()),
        plan,
        SeoData::new(),
    );

    let first = respond(&rendered, None);
    assert_eq!(first.status, 200);
    assert_eq!(first.cache_control, "public, no-cache");
    assert_eq!(first.etag, etag.as_str());
    assert_eq!(first.vary, "Accept-Encoding");
    assert!(!first.csp.contains("nonce"));

    let second = respond(&rendered, Some(etag.as_str()));
    assert_eq!(second.status, 304);
    assert_eq!(
        versioned_asset_cache(true),
        "public, max-age=31536000, immutable"
    );
    assert_eq!(versioned_asset_cache(false), "public, no-cache");
}

#[test]
fn page_artifact_carries_document_and_headers() {
    let Some(lang) = Lang::parse("pt-BR") else {
        return;
    };
    let data = ShellData::new(Text::new("Título"), Text::new("Título"), lang);
    let view = view! { p { Text::new("x") } };
    let page = Page::new(&data, html_auy::View::new(view.markup));
    let Some(etag) =
        Sha256::parse("2222222222222222222222222222222222222222222222222222222222222222")
    else {
        return;
    };
    let Some(key) = AssetKey::new("app.css") else {
        return;
    };
    let Some(asset) = Asset::style("/assets/app.a1b2c3.css") else {
        return;
    };
    let Ok(plan) = AssetPlan::new().insert_strict(key, asset) else {
        return;
    };
    let rendered = Rendered::from_page(
        page,
        CachePlan::new(CacheClass::Public, etag),
        plan,
        SeoData::new(),
    );
    let markup = rendered.markup().as_str();
    assert!(markup.starts_with("<!DOCTYPE html>"));
    assert!(markup.contains("<main"));
    assert!(markup.contains("</html>"));
}
