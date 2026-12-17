use html_auy::html;
use template_auy_import::Importer;

fn main() {
    let _ = Importer::new().import(html! { p { } });
}
