use html_auy::{Href, LUrl, Rel};
use template_auy::prelude::*;

fn main() {
    let rel = Rel::parse("manifest").expect("rel");
    let href = Href::internal(LUrl::new("/site.webmanifest").expect("href"));
    let _ = view! { link rel=(rel) href=(href); };
}
