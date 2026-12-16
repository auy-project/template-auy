//! Página real composta: componente com props e filhos, slots, campo, semântica e fluxo.

use html_auy::{LUrl, SemanticNature, SemanticNodeInput};
use template_auy::prelude::*;

#[derive(Clone, Copy)]
struct M;

impl Msg for M {
    fn as_str(self) -> &'static str {
        "Artigos"
    }
}

struct Card {
    title: Text<'static>,
    href: Option<Href<'static>>,
    children: Markup,
}

impl Component for Card {
    fn render(self) -> Markup {
        html! {
            article {
                h2 { (self.title) }
                @if let Some(href) = self.href {
                    a href=(href) { (self.children) }
                }
            }
        }
    }
}

const ARTICLES: [(&str, &str); 2] = [("Primeiro", "/a"), ("Segundo", "/b")];

fn summary_text() -> String {
    let node = SemanticNode::try_new(SemanticNodeInput::new(
        "resumo",
        "Resumo dos artigos",
        SemanticNature::Text,
        "dois artigos",
        "pt-BR",
    ));
    assert!(node.is_ok(), "nó semântico inválido");
    node.map(|node| node.summary()).unwrap_or_default()
}

const fn field_state() -> FieldState<'static> {
    FieldState::new(AttrVal::new("ana@example.com")).required(true)
}

fn page() -> View {
    let summary = summary_text();
    let state = field_state();
    let show = true;
    view! {
        slot(head) {}
        div class=(Class::new("page")) {
            h1 { Text::msg(M) }
            @if show {
                ul {
                    @for (title, path) in ARTICLES {
                        li {
                            Card {
                                title: Text::new(title),
                                href: LUrl::new(path).map(Href::internal)
                            } {
                                Text::new("ler")
                            }
                        }
                    }
                }
            } @else {
                p { Text::new("sem artigos") }
            }
            Field::input(FieldName::new("email"), M, InputType::Email, &state)
            p { Text::new(summary.as_str()) }
        }
        slot(main) {
            p { Text::new("principal") }
        }
    }
}

#[test]
fn page_is_composed_and_golden_is_stable() {
    let first = page();
    let second = page();

    assert_eq!(first, second);
    assert_eq!(
        first.slots,
        [
            SlotMeta {
                name: "head",
                empty: true
            },
            SlotMeta {
                name: "main",
                empty: false
            },
        ]
    );
    assert_eq!(first.operations, []);
    assert_eq!(first.assets, []);

    let summary = summary_text();
    let state = field_state();
    let expected = html! {
        div class=(Class::new("page")) {
            h1 { Text::msg(M) }
            ul {
                li {
                    article {
                        h2 { Text::new("Primeiro") }
                        a href=(Href::internal(LUrl::new("/a").expect("url"))) {
                            Text::new("ler")
                        }
                    }
                }
                li {
                    article {
                        h2 { Text::new("Segundo") }
                        a href=(Href::internal(LUrl::new("/b").expect("url"))) {
                            Text::new("ler")
                        }
                    }
                }
            }
            (Field::input(FieldName::new("email"), M, InputType::Email, &state))
            p { Text::new(summary.as_str()) }
        }
        p { Text::new("principal") }
    };
    assert_eq!(first.as_str(), expected.as_str());
}

#[test]
fn empty_slot_emits_no_wrapper() {
    let view = view! {
        slot(head) {}
        p { Text::new("conteúdo") }
    };
    assert_eq!(view.as_str(), "<p>conteúdo</p>");
    assert_eq!(
        view.slots,
        [SlotMeta {
            name: "head",
            empty: true
        }]
    );
}
