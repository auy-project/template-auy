//! Regiões não aceitam `String` crua, mesmo que compile como string Rust.

use template_auy::prelude::*;

fn main() {
    let main = view! { h1 { Text::new("título") } };
    let _ = TemplatePage::new(main).header(String::from("região"));
}
