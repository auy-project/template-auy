//! Importação tipada: cada caso fixa o markup, o relatório e o limite.

#![expect(
    clippy::expect_used,
    reason = "teste: entradas fixas e válidas; o panic é diagnóstico"
)]

use html_auy::legacy::{CspHash, LegacyPolicy};
use template_auy_import::{ImportAction, ImportPolicy, Importer, UnknownElement};

fn import(source: &str) -> template_auy_import::Imported {
    Importer::new().import(source).expect("importação")
}

#[test]
fn paragraph_is_typed() {
    let imported = import("<p>Olá</p>");
    assert_eq!(imported.view().main().as_str(), "<p>Olá</p>");
    assert!(imported.report().is_lossless());
}

#[test]
fn id_and_class_are_kept_and_class_is_canonical() {
    let imported = import("<div id=\"a\" class=\"y x\"><span>t</span></div>");
    assert_eq!(
        imported.view().main().as_str(),
        "<div class=\"x y\" id=\"a\"><span>t</span></div>"
    );
}

#[test]
fn unknown_element_is_unwrapped_by_default() {
    let imported = import("<custom>texto</custom>");
    assert_eq!(imported.view().main().as_str(), "texto");
    assert_eq!(imported.report().unwrapped(), 1);
    assert!(!imported.report().is_lossless());
}

#[test]
fn unknown_element_can_error() {
    let importer = Importer::new().policy(ImportPolicy::new().unknown(UnknownElement::Error));
    let error = importer.import("<custom>x</custom>").expect_err("estrito");
    assert_eq!(error.code(), "import.element.unsupported");
}

#[test]
fn img_without_alt_is_not_decorative_by_default() {
    let imported = import("<img src=\"/a.png\">");
    assert_eq!(imported.view().main().as_str(), "");
    assert!(
        imported
            .report()
            .warnings()
            .iter()
            .any(|warning| warning.code() == "import.img.alt_missing")
    );
}

#[test]
fn img_with_alt_is_wrapped_in_picture() {
    let imported = import("<img src=\"/a.png\" alt=\"foto\" width=\"10\" height=\"20\">");
    assert_eq!(
        imported.view().main().as_str(),
        "<picture><img src=\"/a.png\" alt=\"foto\" width=\"10\" height=\"20\"></picture>"
    );
}

#[test]
fn javascript_url_never_enters() {
    let imported = import("<a href=\"javascript:alert(1)\">texto</a>");
    assert_eq!(imported.view().main().as_str(), "texto");
    assert!(!imported.view().main().as_str().contains("javascript:"));
    assert!(
        imported
            .report()
            .warnings()
            .iter()
            .any(|warning| warning.code() == "import.url.invalid")
    );
}

#[test]
fn list_items_are_rendered_by_the_list_builder() {
    let imported = import("<ul><li>a</li><li><strong>b</strong></li></ul>");
    assert_eq!(
        imported.view().main().as_str(),
        "<ul><li>a</li><li><strong>b</strong></li></ul>"
    );
}

#[test]
fn inline_script_needs_explicit_policy() {
    let source = "<div><script>console.log('x')</script></div>";
    let dropped = import(source);
    assert_eq!(dropped.view().main().as_str(), "<div></div>");
    assert!(
        dropped
            .report()
            .warnings()
            .iter()
            .any(|warning| warning.code() == "import.legacy.script")
    );

    let hash = CspHash::parse(&format!("sha256-{}", "A".repeat(44))).expect("hash");
    let policy = LegacyPolicy::hash("portal", "widget antigo", "extrair para /assets", hash)
        .expect("política");
    let kept = Importer::new()
        .legacy(policy)
        .import(source)
        .expect("importação");
    assert!(
        kept.view()
            .main()
            .as_str()
            .contains("data-auy-legacy=\"inline\"")
    );
    assert_eq!(kept.report().csp_sources().count(), 1);
    assert!(kept.report().csp_plan().header().contains("sha256-"));
}

#[test]
fn legacy_nonce_reaches_csp_plan() {
    let policy = LegacyPolicy::nonce("portal", "widget", "extrair", "abc123").expect("política");
    let imported = Importer::new()
        .legacy(policy)
        .import("<div><script>x()</script></div>")
        .expect("importação");
    assert!(
        imported
            .report()
            .csp_plan()
            .header()
            .contains("'nonce-abc123'")
    );
}

#[test]
fn style_attribute_is_reported_and_dropped() {
    let imported = import("<div style=\"color:red\">x</div>");
    assert_eq!(imported.view().main().as_str(), "<div>x</div>");
    assert!(
        imported
            .report()
            .warnings()
            .iter()
            .any(|warning| warning.code() == "import.attribute.style"
                && warning.action() == ImportAction::Dropped)
    );
}

#[test]
fn metadata_is_typed() {
    let imported = import(
        "<html lang=\"pt-BR\"><head><title> Título </title><meta name=\"description\" content=\"d\"><link rel=\"canonical\" href=\"/a\"></head><body><p>x</p></body></html>",
    );
    assert_eq!(
        imported.metadata().title().expect("título").as_str(),
        "Título"
    );
    assert_eq!(imported.metadata().lang().expect("lang").as_str(), "pt-BR");
    assert_eq!(
        imported
            .metadata()
            .description()
            .expect("descrição")
            .as_str(),
        "d"
    );
    assert!(imported.metadata().canonical().is_some());
}

#[test]
fn depth_limit_truncates_without_overflow() {
    let mut source = String::new();
    for _ in 0..40 {
        source.push_str("<div>");
    }
    source.push('x');
    for _ in 0..40 {
        source.push_str("</div>");
    }
    let imported = Importer::new()
        .policy(ImportPolicy::new().max_depth(5))
        .import(&source)
        .expect("importação");
    assert!(imported.report().truncated());
}

#[test]
fn import_is_deterministic() {
    let source = "<div class=\"b a\"><p>x</p><custom>y</custom></div>";
    let first = import(source);
    let second = import(source);
    assert_eq!(first.view().main(), second.view().main());
    assert_eq!(first.report().warnings(), second.report().warnings());
}

#[test]
fn default_depth_limit_handles_two_thousand_levels() {
    let source = format!("{}x{}", "<div>".repeat(2000), "</div>".repeat(2000));
    let imported = Importer::new().import(&source).expect("importação");
    assert!(imported.report().truncated());
}

#[test]
fn node_budget_truncates() {
    let source = "<p>a</p>".repeat(100);
    let imported = Importer::new()
        .policy(ImportPolicy::new().max_nodes(10))
        .import(&source)
        .expect("importação");
    assert!(imported.report().truncated());
}

#[test]
fn foreign_namespace_is_dropped() {
    let imported = import("<svg><text>x</text></svg>");
    assert_eq!(imported.view().main().as_str(), "");
}

#[test]
fn button_keeps_type_id_and_class() {
    let imported = import("<button type=\"button\" id=\"b\" class=\"x\">Abrir</button>");
    assert_eq!(
        imported.view().main().as_str(),
        "<button type=\"button\" class=\"x\" id=\"b\">Abrir</button>"
    );
}

#[test]
fn link_keeps_secondary_attributes() {
    let imported = import(
        "<a href=\"/doc\" download=\"f.pdf\" hreflang=\"pt-BR\" type=\"application/pdf\" rel=\"external\">Doc</a>",
    );
    let html = imported.view().main().as_str();
    for attr in [
        "href=\"/doc\"",
        "download=\"f.pdf\"",
        "hreflang=\"pt-BR\"",
        "type=\"application/pdf\"",
        "rel=\"external\"",
    ] {
        assert!(html.contains(attr), "faltou {attr} em {html}");
    }
}

#[test]
fn blank_link_normalizes_rel_and_reports_it() {
    let imported = import("<a href=\"/doc\" target=\"_blank\" rel=\"external\">Doc</a>");
    let html = imported.view().main().as_str();
    assert!(html.contains("target=\"_blank\""));
    assert!(html.contains("rel=\"external noopener noreferrer\""));
    assert!(
        imported
            .report()
            .warnings()
            .iter()
            .any(|warning| warning.code() == "import.a.rel")
    );
}

#[test]
fn empty_alt_is_explicitly_decorative() {
    let imported = import("<img src=\"/a.png\" alt=\"\" width=\"1\" height=\"1\">");
    assert!(imported.view().main().as_str().contains("alt=\"\""));
}

#[test]
fn link_keeps_target_and_referrerpolicy() {
    let imported =
        import("<a href=\"/doc\" target=\"_parent\" referrerpolicy=\"no-referrer\">Doc</a>");
    let html = imported.view().main().as_str();
    assert!(html.contains("target=\"_parent\""), "{html}");
    assert!(html.contains("referrerpolicy=\"no-referrer\""), "{html}");
}
