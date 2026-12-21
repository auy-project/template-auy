//! Configuração entra como valor resolvido: muda conteúdo e atributos, não a forma compilada.

use template_auy::prelude::*;

fn render(theme: &'static str, message: &str) -> View {
    view! {
        article class=(Class::new(theme)) {
            p { Text::new(message) }
        }
    }
}

#[test]
fn theme_and_text_change_values_without_changing_structure() {
    let light = render("theme-light", "Olá");
    let dark = render("theme-dark", "Hello");

    assert_eq!(
        light.as_str(),
        "<article class=\"theme-light\"><p>Olá</p></article>"
    );
    assert_eq!(
        dark.as_str(),
        "<article class=\"theme-dark\"><p>Hello</p></article>"
    );
    assert!(light.as_str().starts_with("<article class=\""));
    assert!(dark.as_str().starts_with("<article class=\""));
}
