//! Corte vertical: `view!` positivo compila, valida e emite `html_auy::Markup`.

use template_auy::prelude::*;

#[test]
fn element_with_attr_and_expr() {
    let view = view! {
        p class=(Class::new("lead")) {
            Text::new("olá")
        }
    };
    assert_eq!(view.as_str(), "<p class=\"lead\">olá</p>");
    assert_eq!(view.operations, []);
}

#[test]
fn partial_exposes_operation_metadata() {
    let view = view! {
        Partial(PartialId::Results) {
            p { Text::new("x") }
        }
    };
    assert_eq!(view.operations.len(), 1);
    assert_eq!(view.as_str(), "<p>x</p>");
}

#[test]
fn block_heads_keep_verbatim_tokens() {
    let flag = true;
    let check = |value: bool| value;
    let rows = [1, 2];
    let kind = Some(3);
    let if_view = view! {
        @if check(flag) {
            p { Text::new("sim") }
        } @else {
            p { Text::new("não") }
        }
    };
    assert_eq!(if_view.as_str(), "<p>sim</p>");

    let for_view = view! {
        @for row in rows.iter() {
            p { Text::new("linha") }
        }
    };
    assert_eq!(for_view.as_str(), "<p>linha</p><p>linha</p>");

    let match_view = view! {
        @match kind {
            Some(_) => { p { Text::new("algum") } }
            None => { p { Text::new("nenhum") } }
        }
    };
    assert_eq!(match_view.as_str(), "<p>algum</p>");
}

#[test]
fn aria_and_data_attributes_are_normalized() {
    let view = view! {
        section aria-labelledby=(AttrVal::new("titulo")) data-demo=(AttrVal::new("valor")) data-file-id="42" {
            h2 id=(Id::new("titulo")) { Text::new("título") }
        }
    };
    assert!(view.as_str().contains("aria-labelledby=\"titulo\""));
    assert!(view.as_str().contains("data-demo=\"valor\""));
    assert!(view.as_str().contains("data-file-id=\"42\""));
}

#[test]
fn literal_urls_compile_through_the_typed_html_macro() {
    let view = view! {
        a href="/" { Text::new("início") }
        picture { img src="/media/a.png" alt=(Alt::decorative()) width=(WidthPx::new(1)) height=(HeightPx::new(1)); }
    };
    let text = view.as_str();
    assert!(text.contains("<a href=\"/\">início</a>"), "{text}");
    assert!(
        text.contains("<img src=\"/media/a.png\" alt=\"\" width=\"1\" height=\"1\">"),
        "{text}"
    );
}

#[test]
#[allow(
    unused_qualifications,
    reason = "testa o caminho reexportado por template_auy::html_auy"
)]
fn template_reexports_html_auy_for_single_dependency_pages() {
    let markup = template_auy::html_auy::html! {
        p { (template_auy::html_auy::Text::new("reexportado")) }
    };
    assert_eq!(markup.as_str(), "<p>reexportado</p>");
}
