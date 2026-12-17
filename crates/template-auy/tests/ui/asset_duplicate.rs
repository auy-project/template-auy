use template_auy::prelude::*;

fn main() {
    let _ = view! {
        @asset("app.js", head);
        @asset("app.js", body_end);
    };
}
