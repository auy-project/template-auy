//! Regiões aceitam apenas `View`; `Markup` cru não compila.

use template_auy::prelude::*;

fn main() {
    let main = view! { h1 { Text::new("título") } };
    let region = view! { header { p { Text::new("a") } } };
    let _ = TemplatePage::new(main).header(region.markup);
}
