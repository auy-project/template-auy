//! Conjuntos fechados de `kind`, atributo e posição, com a tabela de elementos injetável.
//!
//! O núcleo não lê `html-auy` em runtime: o codegen injeta a tabela gerada da spec. Em F0 os
//! testes montam a tabela mínima; a forma do dado já é a definitiva.

use crate::ast::{NodeKind, Position};

/// Categoria de conteúdo-modelo de um elemento.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Category {
    /// Conteúdo de fluxo.
    Flow,
    /// Conteúdo de frase.
    Phrasing,
    /// Conteúdo textual.
    Text,
    /// Metadado de documento.
    Metadata,
}

/// Quem um elemento aceita como filho.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContentModel {
    /// Sem filhos (elemento void).
    Empty,
    /// Só texto e interpolação.
    Text,
    /// Conteúdo de frase.
    Phrasing,
    /// Conteúdo de fluxo.
    Flow,
    /// Só metadados.
    Metadata,
}

impl ContentModel {
    /// `true` quando a categoria cabe neste conteúdo-modelo.
    #[must_use]
    pub const fn accepts(self, category: Category) -> bool {
        match self {
            Self::Empty => false,
            Self::Text => matches!(category, Category::Text),
            Self::Phrasing => matches!(category, Category::Phrasing | Category::Text),
            Self::Flow => matches!(
                category,
                Category::Flow | Category::Phrasing | Category::Text
            ),
            Self::Metadata => matches!(category, Category::Metadata),
        }
    }
}

/// Onde o elemento pode aparecer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Placement {
    /// Em qualquer profundidade.
    Any,
    /// Só na raiz da view (`Page`).
    RootOnly,
}

/// Atributo aceito por um elemento ou global.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AttrSpec {
    /// Nome do atributo.
    pub name: &'static str,
    /// Posição de escape que o valor ocupa.
    pub position: Position,
    /// `true` quando a spec declara um conjunto fechado de literais.
    pub enum_literal: bool,
    /// Valores aceitos quando `enum_literal`; vazio para os demais.
    pub values: &'static [&'static str],
}

/// Elemento do vocabulário injetado pelo codegen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ElementSpec {
    /// Nome literal no template.
    pub name: &'static str,
    /// Categoria de conteúdo-modelo.
    pub category: Category,
    /// Filhos aceitos.
    pub content: ContentModel,
    /// Sem filhos e sem fechamento.
    pub void: bool,
    /// Onde pode aparecer.
    pub placement: Placement,
    /// Atributos próprios.
    pub attrs: &'static [AttrSpec],
}

/// Tabela fechada de elementos e atributos globais.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Schema {
    elements: &'static [ElementSpec],
    globals: &'static [AttrSpec],
}

impl Schema {
    /// Cria o schema a partir da tabela injetada.
    #[must_use]
    pub const fn new(elements: &'static [ElementSpec], globals: &'static [AttrSpec]) -> Self {
        Self { elements, globals }
    }

    /// Schema sem elementos: todo nome falha `element.unknown`.
    #[must_use]
    pub const fn empty() -> Self {
        Self {
            elements: &[],
            globals: &[],
        }
    }

    /// Todos os elementos na ordem da tabela.
    #[must_use]
    pub const fn elements(self) -> &'static [ElementSpec] {
        self.elements
    }

    /// O elemento pelo nome.
    #[must_use]
    pub fn element(self, name: &str) -> Option<&'static ElementSpec> {
        self.elements.iter().find(|spec| spec.name == name)
    }

    /// O atributo pelo nome, próprio do elemento ou global.
    #[must_use]
    pub fn attr(self, element: &ElementSpec, name: &str) -> Option<AttrSpec> {
        element
            .attrs
            .iter()
            .chain(self.globals.iter())
            .find(|spec| spec.name == name)
            .or_else(|| {
                element
                    .attrs
                    .iter()
                    .chain(self.globals.iter())
                    .find(|spec| {
                        spec.name
                            .strip_suffix('*')
                            .is_some_and(|prefix| name.starts_with(prefix))
                    })
            })
            .copied()
    }

    /// `true` quando o `kind` pertence ao conjunto fechado.
    #[must_use]
    pub fn knows_kind(self, kind: NodeKind) -> bool {
        NodeKind::ALL.contains(&kind)
    }

    /// `true` quando a posição pertence ao conjunto fechado.
    #[must_use]
    pub fn knows_position(self, position: Position) -> bool {
        Position::ALL.contains(&position)
    }

    /// Atributos globais na ordem da tabela.
    #[must_use]
    pub const fn globals(self) -> &'static [AttrSpec] {
        self.globals
    }
}
