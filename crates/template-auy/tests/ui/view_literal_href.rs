use template_auy::prelude::*;

fn main() {
    let _ = view! { a href="javascript:alert(1)" { Text::new("x") } };
}
