//! Duas chamadas a `header` não compilam: a região tem estado de tipo.

use template_auy::prelude::*;

fn main() {
    let main = view! { h1 { Text::new("título") } };
    let region = view! { header { p { Text::new("a") } } };
    let _ = TemplatePage::new(main)
        .header(region)
        .header(view! { footer { p { Text::new("b") } } });
}
