//! Componentes tipados: props e filhos são campos da struct, nunca um registro dinâmico.

use html_auy::Markup;

/// Componente compilado da view.
///
/// Uma chamada `Card { title, href } { … }` vira
/// `<Card as ::template_auy::Component>::render(Card { title, href, children })`: o caminho
/// escolhe o tipo em compilação e os filhos entram como [`Markup`], não como texto.
pub trait Component {
    /// Consome as props (e os filhos tipados) e devolve o markup canônico.
    fn render(self) -> Markup;
}
