//! O cliente mínimo não avalia expressão, não monta HTML e não escolhe URL.

const CLIENT: &str = include_str!("../../../assets/auy-mini.js");

#[test]
fn client_has_no_eval_or_html_sink() {
    for forbidden in ["eval(", "new Function", "innerHTML", "hx-on", "js:"] {
        assert!(!CLIENT.contains(forbidden), "cliente contém {forbidden}");
    }
    assert!(CLIENT.contains("replaceChildren"));
    assert!(CLIENT.contains("DOMParser"));
    assert!(CLIENT.contains("data-auy-action"));
}
