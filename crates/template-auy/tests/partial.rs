//! Documento e fragmento saem da mesma AST; foco e região viva são dados.

use html_auy::Id;
use template_auy::prelude::*;

#[test]
fn partial_keeps_the_same_markup_and_focus() {
    let view = view! { p { Text::new("x") } };
    let Some(id) = PartialId::new("results") else {
        return;
    };
    let partial = Partial::new(view.markup).focus(Id::new("title"));
    let response = PartialResponse::new(id, partial).live_region(Id::new("status"));

    assert_eq!(response.id().as_str(), "results");
    assert_eq!(response.markup().map(Markup::as_str), Some("<p>x</p>"));
    assert_eq!(
        response.partial().focus_target().map(Id::as_str),
        Some("title")
    );
    assert_eq!(response.live().map(Id::as_str), Some("status"));
}

#[test]
fn dom_equivalence() {
    let view = view! {
        section {
            h2 { Text::new("título") }
            p { Text::new("corpo") }
        }
    };
    let document = view.markup;
    let Some(id) = PartialId::new("results") else {
        return;
    };
    let response = PartialResponse::new(id, Partial::new(document));

    assert_eq!(
        response.markup().map(Markup::as_str),
        Some("<section><h2>título</h2><p>corpo</p></section>")
    );
    let report = compare_dom();
    assert_eq!(report.mode(), ParityMode::Dom);
    assert_eq!(report.outcome(), ParityOutcome::Manual);
}

#[test]
fn partial_id_is_closed() {
    assert!(PartialId::new("results").is_some());
    assert!(PartialId::new("Results").is_none());
    assert!(PartialId::new("../x").is_none());
    assert_eq!(Trigger::Submit, Trigger::Submit);
}
