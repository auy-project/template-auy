//! Bytes canônicos, ordem independente da escrita e ETag derivado.

use html_auy::{Class, Href, Id, LUrl};
use sha2::{Digest, Sha256};
use template_auy::prelude::*;

fn etag(value: &str) -> String {
    format!("{:x}", Sha256::digest(value.as_bytes()))
}

#[test]
fn etag_is_sha256_of_canonical_bytes() {
    let one = view! { p { Text::new("mesmo") } };
    let two = view! { p { Text::new("mesmo") } };
    assert_eq!(etag(one.as_str()), etag(two.as_str()));

    let changed = view! { p { Text::new("outro") } };
    assert_ne!(etag(one.as_str()), etag(changed.as_str()));
}

#[test]
fn attribute_order_is_independent_of_source_order() {
    let one = view! { p id=(Id::new("x")) class=(Class::new("c")) { Text::new("a") } };
    let two = view! { p class=(Class::new("c")) id=(Id::new("x")) { Text::new("a") } };
    assert_eq!(one.as_str(), two.as_str());
    assert_eq!(one.as_str(), "<p class=\"c\" id=\"x\">a</p>");
}

#[test]
fn fifteen_fragments_are_canonical() {
    let href = Href::internal(LUrl::new("/a").expect("url"));

    assert_eq!(
        view! { p { Text::new("a < b") } }.as_str(),
        "<p>a &lt; b</p>"
    );
    assert_eq!(
        view! { p class=(Class::new("lead")) { Text::new("x") } }.as_str(),
        "<p class=\"lead\">x</p>"
    );
    assert_eq!(
        view! { p id=(Id::new("i")) class=(Class::new("c")) { Text::new("x") } }.as_str(),
        "<p class=\"c\" id=\"i\">x</p>"
    );
    assert_eq!(
        view! { a href=(href) { Text::new("link") } }.as_str(),
        "<a href=\"/a\">link</a>"
    );
    assert_eq!(
        view! { @if true { p { Text::new("sim") } } }.as_str(),
        "<p>sim</p>"
    );
    assert_eq!(
        view! { @if false { p { Text::new("sim") } } @else { p { Text::new("não") } } }.as_str(),
        "<p>não</p>"
    );
    assert_eq!(
        view! { @for row in [1, 2] { p { Text::new("linha") } } }.as_str(),
        "<p>linha</p><p>linha</p>"
    );
    assert_eq!(
        view! { @match Some(1) { Some(_) => { p { Text::new("a") } } None => { p { Text::new("b") } } } }.as_str(),
        "<p>a</p>"
    );
    assert_eq!(
        view! { div { p { Text::new("a") } p { Text::new("b") } } }.as_str(),
        "<div><p>a</p><p>b</p></div>"
    );
    assert_eq!(
        view! { ul { li { Text::new("a") } li { Text::new("b") } } }.as_str(),
        "<ul><li>a</li><li>b</li></ul>"
    );
    assert_eq!(
        view! { Partial(PartialId::Results) { p { Text::new("x") } } }.as_str(),
        "<p>x</p>"
    );
    assert_eq!(
        view! { slot(main) { p { Text::new("x") } } }.as_str(),
        "<p>x</p>"
    );
    assert_eq!(view! {}.as_str(), "");
    assert_eq!(
        view! { p { Text::new("a") } p { Text::new("b") } }.as_str(),
        "<p>a</p><p>b</p>"
    );
    assert_eq!(
        view! { section { h1 { Text::new("t") } p { Text::new("x") } } }.as_str(),
        "<section><h1>t</h1><p>x</p></section>"
    );
}
