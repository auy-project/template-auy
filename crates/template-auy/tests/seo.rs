//! Canonical e hreflang são ordenados; o grafo é versionado.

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
        .alternate(AlternateLink::new(en, en_url))
        .graph_version("seo/1");
    let langs: Vec<String> = data
        .alternates()
        .iter()
        .map(|link| String::from(link.lang().as_str()))
        .collect();
    assert_eq!(langs, [String::from("en"), String::from("pt-BR")]);
    assert_eq!(data.graph(), Some("seo/1"));
}
