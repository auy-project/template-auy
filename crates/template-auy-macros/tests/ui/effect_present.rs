use html_auy::Text;
use template_auy_macros::view;
use std::time::SystemTime;

fn main() {
    let _ = view! { @if SystemTime::now() { p { Text::new("x") } } };
}
