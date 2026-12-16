//! Fragmento de troca com alvo de foco e região viva, sem segunda engine.
//!
//! Execute com `cargo run -p template-auy --example partial_swap`.

use std::io::Write;

use html_auy::{Id, Text};
use template_auy::prelude::*;

fn main() {
    let view = view! {
        ul {
            li { Text::new("resultado atualizado") }
        }
    };
    let Some(id) = PartialId::new("results") else {
        return;
    };
    let partial = Partial::new(view.markup).focus(Id::new("results-title"));
    let response = PartialResponse::new(id, partial).live_region(Id::new("status"));

    let markup = response.markup().map_or("", Markup::as_str);
    let focus = response.partial().focus_target().map_or("", Id::as_str);
    let live = response.live().map_or("", Id::as_str);
    let mut stdout = std::io::stdout();
    if writeln!(
        stdout,
        "id={} markup={markup} focus={focus} live={live}",
        response.id().as_str()
    )
    .is_err()
    {
        std::process::exit(1);
    }
}
