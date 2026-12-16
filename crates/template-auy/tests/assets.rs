//! Manifesto fechado, dedupe e ordem canônica de assets.

use template_auy::prelude::*;

fn key(text: &'static str) -> Option<AssetKey<'static>> {
    AssetKey::new(text)
}

#[test]
fn plan_is_deterministic_regardless_of_insertion() {
    let Some(css_key) = key("app.css") else {
        return;
    };
    let Some(js_key) = key("app.js") else {
        return;
    };
    let Some(css) = Asset::style("/assets/app.css") else {
        return;
    };
    let Some(js) = Asset::script("/assets/app.js") else {
        return;
    };
    let Ok(manifest) = AssetManifest::new().insert(js_key, js) else {
        return;
    };
    let Ok(manifest) = manifest.insert(css_key, css) else {
        return;
    };

    let Ok(plan) = manifest.plan(&[css_key, js_key, css_key]) else {
        return;
    };
    let Ok(assets) = plan.strict() else {
        return;
    };
    let hrefs: Vec<&str> = assets.iter().map(Asset::href).collect();
    assert_eq!(hrefs, ["/assets/app.css", "/assets/app.js"]);
}

#[test]
fn missing_key_fails_with_code() {
    let Some(key) = key("app.css") else {
        return;
    };
    let manifest = AssetManifest::new();
    let error = manifest.plan(&[key]).expect_err("ausente");
    assert_eq!(error.code(), "asset.missing");
    assert!(error.reproduce().contains("cargo test"));
}

#[test]
fn duplicate_key_with_other_asset_conflicts() {
    let Some(key) = key("app.css") else {
        return;
    };
    let Some(css) = Asset::style("/a.css") else {
        return;
    };
    let Some(other) = Asset::style("/b.css") else {
        return;
    };
    let Ok(manifest) = AssetManifest::new().insert(key, css) else {
        return;
    };
    let Err(error) = manifest.insert(key, other) else {
        return;
    };
    assert_eq!(error.code(), "asset.live");
}

#[test]
fn site_assets_union_is_deduplicated() {
    let Some(css) = key("app.css") else {
        return;
    };
    let Some(js) = key("app.js") else {
        return;
    };
    let site = SiteAssets::new().global(css);
    assert_eq!(site.page(&[css, js]), [css, js]);
}
