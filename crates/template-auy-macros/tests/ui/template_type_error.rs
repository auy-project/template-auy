use html_auy::Text;
use template_auy_macros::view;

fn main() {
    let _ = view! { p class=(1usize) { Text::new("x") } };
}
