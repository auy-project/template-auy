#![allow(unused_imports)]

use html_auy::Text;
use template_auy_macros::view;

fn main() {
    let _ = view! { p dir="banana" { Text::new("x") } };
}
