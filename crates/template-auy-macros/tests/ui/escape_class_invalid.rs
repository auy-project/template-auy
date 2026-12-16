use html_auy::Text;
use template_auy_macros::view;

fn main() {
    let _ = view! { div class=(Text::new("x")) { Text::new("y") } };
}
