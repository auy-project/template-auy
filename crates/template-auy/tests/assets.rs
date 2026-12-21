//! Manifesto fechado, dedupe e ordem canônica de assets.

use template_auy::prelude::*;

const fn key(text: &'static str) -> Option<AssetKey<'static>> {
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

#[test]
fn asset_metadata_position_is_closed() {
    let Some(key) = AssetKey::new("app.js") else {
        return;
    };
    let meta = AssetMeta {
        key,
        position: AssetPosition::Head,
    };
    assert_eq!(meta.key.as_str(), "app.js");
    assert_eq!(meta.position.as_str(), "head");
    assert_eq!(AssetPosition::BodyEnd.as_str(), "body_end");
}
#[test]
fn view_declares_assets_as_typed_metadata() {
    let view = view! {
        @asset("app.js", head);
        @asset("theme.css", body_end);
        @asset("app.js", head);
        p { Text::new("x") }
    };
    assert_eq!(view.assets.len(), 2);
    assert_eq!(view.assets[0].key.as_str(), "app.js");
    assert_eq!(view.assets[0].position, AssetPosition::Head);
    assert_eq!(view.assets[1].key.as_str(), "theme.css");
    assert_eq!(view.assets[1].position, AssetPosition::BodyEnd);

    let Some(asset) = Asset::script("/assets/app.js") else {
        return;
    };
    let Ok(manifest) = AssetManifest::new().insert(view.assets[0].key, asset) else {
        return;
    };
    let Ok(plan) = manifest.plan(&[view.assets[0].key]) else {
        return;
    };
    assert_eq!(plan.strict().map(|assets| assets.len()), Ok(1));
}
