use html_auy::Text;
use template_auy_macros::view;

fn main() {
    let _ = view! { a hreff=(Text::new("x")) { Text::new("x") } };
}
