use html_auy::Text;
use template_auy_macros::view;

fn main() {
    let _ = view! { button onclick="alert(1)" { Text::new("x") } };
}
