use template_auy::prelude::*;

fn main() {
    let _ = view! { @if true { @asset("app.js", head); } };
}
