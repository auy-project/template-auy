//! Formulário nativo: método fechado e CSRF no tipo.

use html_auy::{Action as FormAction, LUrl};
use template_auy::prelude::*;

#[test]
fn post_carries_csrf_and_method_override_is_typed() {
    let Some(token) = CsrfToken::new("token-fake") else {
        return;
    };
    let Some(url) = LUrl::new("/save") else {
        return;
    };
    let form = Form::open(
        &FormAction::new(url),
        Method::Post(token),
        html! { button type="submit" { Text::new("ok") } },
    );
    let text = form.as_str();
    assert!(text.contains("method=\"post\""));
    assert!(text.contains("name=\"_token\""));
    assert!(text.contains("token-fake"));

    assert_eq!(Method::Delete(token).hidden(), Some("delete"));
    assert_eq!(CsrfField::new(token).as_str(), "token-fake");
}
