//! Configuração muda valores observáveis, nunca a forma compilada ou a API.

use template_auy::prelude::*;

fn render(config: ViewConfig) -> Markup {
    view! {
        p lang=(config.lang) title=(Text::new(config.theme.as_str())) {
            Text::new(config.contrast.as_str())
            Text::new(config.motion.as_str())
            Text::new(config.text_scale.as_str())
        }
    }
    .into_markup()
}

#[test]
fn two_configs_change_values_not_shape() {
    let pt = ViewConfig::new(Lang::parse("pt-BR").expect("lang"))
        .theme(Theme::Dark)
        .contrast(Contrast::More)
        .motion(Motion::Reduced)
        .text_scale(TextScale::Large);
    let en = ViewConfig::default();

    assert_eq!(
        render(pt).as_str(),
        "<p title=\"dark\" lang=\"pt-BR\">morereducedlarge</p>"
    );
    assert_eq!(
        render(en).as_str(),
        "<p title=\"light\" lang=\"en\">normalfullnormal</p>"
    );
}

#[test]
fn enums_are_closed_and_ordered() {
    assert_eq!(Theme::ALL.map(Theme::as_str), ["light", "dark"]);
    assert_eq!(
        Contrast::ALL.map(Contrast::as_str),
        ["normal", "more", "less"]
    );
    assert_eq!(Motion::ALL.map(Motion::as_str), ["full", "reduced"]);
    assert_eq!(
        TextScale::ALL.map(TextScale::as_str),
        ["compact", "normal", "large"]
    );
}
