//! Propriedades: qualquer entrada termina, a saída reparseia e o padrão não emite script.

#![expect(
    clippy::expect_used,
    reason = "teste: entradas fixas e válidas; o panic é diagnóstico"
)]

use html_auy::legacy::{CspHash, LegacyPolicy};
use html5ever::{ParseOpts, parse_document};
use markup5ever_rcdom::{Handle, NodeData, RcDom};
use proptest::prelude::*;
use template_auy_import::Importer;
use tendril::TendrilSink;

fn tags(markup: &str) -> Vec<String> {
    let mut bytes = markup.as_bytes();
    let dom = parse_document(RcDom::default(), ParseOpts::default())
        .from_utf8()
        .read_from(&mut bytes)
        .expect("parse da saída");
    let mut out = Vec::new();
    walk(&dom.document, &mut out);
    out
}

fn walk(handle: &Handle, out: &mut Vec<String>) {
    if let NodeData::Element { name, .. } = &handle.data {
        out.push(name.local.to_string());
    }
    for child in handle.children.try_borrow().expect("filhos").iter() {
        walk(child, out);
    }
}

fn legacy_policy() -> LegacyPolicy {
    let hash = CspHash::parse(&format!("sha256-{}", "A".repeat(44))).expect("hash");
    LegacyPolicy::hash("portal", "widget antigo", "extrair para /assets", hash).expect("política")
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(128))]

    #[test]
    fn arbitrary_input_terminates_and_output_reparses(source in any::<String>()) {
        let Ok(imported) = Importer::new().import(&source) else {
            return Ok(());
        };
        let markup = imported.view().main().as_str();
        let tags = tags(markup);
        prop_assert!(!tags.iter().any(|tag| tag == "script" || tag == "style"));
        prop_assert!(!markup.contains("javascript:"));
    }

    #[test]
    fn import_is_deterministic(source in any::<String>()) {
        let first = Importer::new().import(&source);
        let second = Importer::new().import(&source);
        match (first, second) {
            (Ok(first), Ok(second)) => {
                prop_assert_eq!(first.view().main(), second.view().main());
                prop_assert_eq!(first.report().warnings(), second.report().warnings());
            }
            (Err(first), Err(second)) => prop_assert_eq!(first.code(), second.code()),
            _ => prop_assert!(false, "resultado divergente"),
        }
    }

    #[test]
    fn legacy_scripts_keep_the_marker(
        source in prop::string::string_regex("[a-zA-Z0-9 ();.'=]{0,80}")
            .expect("regex")
            .prop_map(|body| format!("<div><script>{body}</script></div>"))
    ) {
        let imported = Importer::new()
            .legacy(legacy_policy())
            .import(&source)
            .expect("importação");
        let markup = imported.view().main().as_str();
        prop_assert_eq!(
            markup.matches("<script").count(),
            markup.matches("<script data-auy-legacy=\"inline\"").count()
        );
    }
}
