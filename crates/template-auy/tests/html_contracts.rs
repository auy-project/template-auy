//! Contratos do HTML moderno que a família expõe por tipo: imagem com dimensões e hints.

use html_auy::{Alt, Decoding, FetchPriority, HeightPx, Img, Picture, Src, WidthPx};

#[test]
fn image_exposes_dimensions_and_loading_hints() {
    let src = Src::parse("/hero.png");
    assert!(src.is_some(), "src fixo deve ser válido");
    let Some(src) = src else {
        return;
    };
    let img = Img::new(
        src,
        Alt::new("Frota azul").expect("alt"),
        WidthPx::new(1200),
        HeightPx::new(630),
    )
    .lazy()
    .decoding(Decoding::Async)
    .fetchpriority(FetchPriority::High);

    let markup = Picture::new(img).render();
    let html = markup.as_str();
    for needle in [
        "src=\"/hero.png\"",
        "alt=\"Frota azul\"",
        "width=\"1200\"",
        "height=\"630\"",
        "loading=\"lazy\"",
        "decoding=\"async\"",
        "fetchpriority=\"high\"",
    ] {
        assert!(html.contains(needle), "faltou {needle} em {html}");
    }
}
