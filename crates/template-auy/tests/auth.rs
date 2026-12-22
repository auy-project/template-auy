//! Autenticação tipada: OTP/passkey, senha sem `value` e atributos globais no `view!`.
use html_auy::{Action as FormAction, LUrl};
use template_auy::prelude::*;

#[test]
fn typed_auth_fields_render_and_password_never_carries_value() {
    let Some(url) = LUrl::new("/entrar") else {
        return;
    };
    let Some(token) = CsrfToken::new("token-auth") else {
        return;
    };

    let otp = FieldState::new(AttrVal::new(""))
        .required(true)
        .autocomplete(Autocomplete::parse("one-time-code").expect("token"))
        .inputmode(InputMode::Numeric)
        .enterkeyhint(EnterKeyHint::Done)
        .spellcheck(false)
        .autocapitalize(Autocapitalize::None)
        .autocorrect(Autocorrect::Off)
        .autofocus(true);

    let fields = view! {
        (Field::input(
            FieldName::new("usuario"),
            "E-mail",
            InputType::Email,
            &FieldState::new(AttrVal::new("ana@example.test"))
                .required(true)
                .autocomplete(Autocomplete::parse("username").expect("token")),
        ));
        (Field::input(FieldName::new("codigo"), "Código", InputType::Text, &otp));
        (Field::input(
            FieldName::new("senha"),
            "Senha",
            InputType::Password,
            &FieldState::new(AttrVal::new("segredo"))
                .required(true)
                .autocomplete(Autocomplete::parse("current-password").expect("token")),
        ))
        button type="submit" { Text::new("Entrar") }
    }
    .into_markup();
    let form = Form::open(&FormAction::new(url), Method::Post(token), fields);
    let text = form.as_str();

    assert!(text.contains(" inputmode=\"numeric\""));
    assert!(text.contains(" enterkeyhint=\"done\""));
    assert!(text.contains(" spellcheck=\"false\""));
    assert!(text.contains(" autocapitalize=\"none\""));
    assert!(text.contains(" autocorrect=\"off\""));
    assert_eq!(text.matches(" autofocus").count(), 1);
    assert!(!text.contains("value=\"segredo\""));
    assert!(!text.contains("name=\"senha\" value="));
}

#[test]
fn view_accepts_typed_auth_global_attributes() {
    let markup = view! {
        label {
            Text::new("Código")
            input type="text" name=(FieldName::new("otp"))
                autocomplete=(Autocomplete::parse("one-time-code").expect("token")) inputmode="numeric" enterkeyhint="done"
                spellcheck="false" autocapitalize="none" autocorrect="off"
                autofocus=(true);
        }
    }
    .into_markup();
    let text = markup.as_str();
    assert!(text.contains("autocomplete=\"one-time-code\""));
    assert!(text.contains("inputmode=\"numeric\""));
    assert!(text.contains("enterkeyhint=\"done\""));
    assert!(text.contains("spellcheck=\"false\""));
    assert!(text.contains("autocapitalize=\"none\""));
    assert!(text.contains("autocorrect=\"off\""));
    assert!(text.contains(" autofocus"));
}
