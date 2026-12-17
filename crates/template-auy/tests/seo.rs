//! Canonical e hreflang são ordenados; o grafo é versionado.

use html_auy::LUrl;
use template_auy::prelude::*;

#[test]
fn alternates_are_sorted_by_language() {
    let Some(pt) = Lang::parse("pt-BR") else {
        return;
    };
    let Some(en) = Lang::parse("en") else {
        return;
    };
    let Some(pt_url) = ExternalUrl::parse("https://example.test/pt") else {
        return;
    };
    let Some(en_url) = ExternalUrl::parse("https://example.test/en") else {
        return;
    };
    let data = SeoData::new()
        .alternate(AlternateLink::new(pt, pt_url))
        .alternate(AlternateLink::new(en, en_url));
    let langs: Vec<String> = data
        .alternates()
        .iter()
        .map(|link| String::from(link.lang().as_str()))
        .collect();
    assert_eq!(langs, [String::from("en"), String::from("pt-BR")]);
}

#[test]
fn alternates_dedupe_by_language() {
    let Some(en) = Lang::parse("en") else {
        return;
    };
    let Some(first) = ExternalUrl::parse("https://example.test/en") else {
        return;
    };
    let Some(second) = ExternalUrl::parse("https://example.test/en-GB") else {
        return;
    };
    let data = SeoData::new()
        .alternate(AlternateLink::new(en, first))
        .alternate(AlternateLink::new(en, second));
    assert_eq!(data.alternates().len(), 1);
    assert_eq!(
        data.alternates()[0].href().as_str(),
        "https://example.test/en"
    );
}

#[test]
fn graph_version_is_transported() {
    let data = SeoData::new().graph_version("seo/1");
    assert_eq!(data.graph(), Some("seo/1"));
}

#[test]
fn canonical_is_transported_unchanged() {
    let Some(path) = LUrl::new("/pt/contato") else {
        return;
    };
    let href = Href::internal(path);
    let data = SeoData::new().canonical(href.clone());
    assert_eq!(data.canonical_href(), Some(&href));
    assert!(data.alternates().is_empty());
    assert_eq!(data.graph(), None);
}

#[test]
fn seo_data_is_metadata_only() {
    let Some(etag) =
        Sha256::parse("3333333333333333333333333333333333333333333333333333333333333333")
    else {
        return;
    };
    let Some(lang) = Lang::parse("pt-BR") else {
        return;
    };
    let Some(alternate) = ExternalUrl::parse("https://example.test/pt") else {
        return;
    };
    let Some(canonical) = LUrl::new("/pt") else {
        return;
    };
    let seo = SeoData::new()
        .canonical(Href::internal(canonical))
        .alternate(AlternateLink::new(lang, alternate))
        .graph_version("seo/1");
    let plain = view! { p { Text::new("x") } };
    let enriched = view! { p { Text::new("x") } };
    let plain = Rendered::new(
        plain.markup,
        CachePlan::new(CacheClass::Public, etag.clone()),
        AssetPlan::new(),
        SeoData::new(),
    );
    let enriched = Rendered::new(
        enriched.markup,
        CachePlan::new(CacheClass::Public, etag),
        AssetPlan::new(),
        seo,
    );
    assert_eq!(plain.markup().as_str(), enriched.markup().as_str());
    assert_eq!(plain.cache(), enriched.cache());
    assert_eq!(plain.assets(), enriched.assets());
    assert_ne!(plain.seo(), enriched.seo());
}
