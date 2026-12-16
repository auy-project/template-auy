//! A/B de render: `view!` contra `html!` direto, com a mesma árvore e os mesmos bytes.
//!
//! `cargo bench -p template-auy --bench render`
#![expect(
    clippy::expect_used,
    reason = "bench: entradas fixas e válidas; o panic é diagnóstico"
)]

use std::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};
use html_auy::{Href, LUrl, Markup, Text, html};
use template_auy::prelude::*;

const ARTICLES: [(&str, bool); 10] = [
    ("Primeiro", true),
    ("Segundo", false),
    ("Terceiro", true),
    ("Quarto", false),
    ("Quinto", true),
    ("Sexto", false),
    ("Sétimo", true),
    ("Oitavo", false),
    ("Nono", true),
    ("Décimo", false),
];

fn view_page() -> View {
    view! {
        ul {
            @for (title, show) in ARTICLES {
                li {
                    @if show {
                        a href=(Href::internal(LUrl::new("/a").expect("rota"))) { Text::new(title) }
                    } @else {
                        Text::new(title)
                    }
                }
            }
        }
    }
}

fn html_page() -> Markup {
    html! {
        ul {
            for (title, show) in ARTICLES {
                li {
                    @if show {
                        a href=(Href::internal(LUrl::new("/a").expect("rota"))) { Text::new(title) }
                    } @else {
                        Text::new(title)
                    }
                }
            }
        }
    }
}

fn render(c: &mut Criterion) {
    assert_eq!(view_page().as_str(), html_page().as_str());
    c.bench_function("view_page", |b| b.iter(|| black_box(view_page())));
    c.bench_function("html_page", |b| b.iter(|| black_box(html_page())));
}

criterion_group!(benches, render);
criterion_main!(benches);
