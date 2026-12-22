//! Formulário nativo: método fechado e CSRF no tipo.

use html_auy::{Action as FormAction, AttrVal, CsrfToken, Field, FieldName, FieldState, LUrl};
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

#[test]
fn upload_is_multipart_with_typed_accept_and_submit_key() {
    let Some(token) = CsrfToken::new("token-upload") else {
        return;
    };
    let Some(url) = LUrl::new("/files") else {
        return;
    };
    let Some(key) = SubmitKey::new("upload-once") else {
        return;
    };
    let fields = view! {
        (Field::file(
            FieldName::new("arquivo"),
            "Arquivo",
            Accept::ALL,
            false,
            &FieldState::new(AttrVal::new("")).required(true),
        ))
        button type="submit" { Text::new("Enviar") }
    }
    .into_markup();
    let form = Form::upload_with_submit(
        &FormAction::new(url),
        UploadMethod::Post(token),
        &key,
        fields,
    );
    let text = form.as_str();
    assert!(text.contains("enctype=\"multipart/form-data\""));
    assert!(text.contains("name=\"_token\" value=\"token-upload\""));
    assert!(text.contains("name=\"_submit\" value=\"upload-once\""));
    assert!(text.contains("type=\"file\""));
    assert!(text.contains("accept=\"image/png,image/jpeg,image/webp,image/avif,image/gif,video/mp4,video/webm,audio/mpeg,audio/ogg,application/pdf,application/zip\""));
}
