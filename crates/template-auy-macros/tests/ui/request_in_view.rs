use html_auy::Text;
use template_auy_macros::view;

struct Request;

fn main() {
    let request = Request;
    let _ = view! { p title=(request) { Text::new("x") } };
}
