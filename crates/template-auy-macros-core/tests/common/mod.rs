//! Fixtures compartilhadas dos testes do núcleo.
//!
//! Cada binário de teste usa um subconjunto; por isso o `allow` de código morto. O módulo é
//! privado do crate de teste, então `pub` é a visibilidade natural dos itens.

#![allow(
    dead_code,
    unreachable_pub,
    reason = "fixtures compartilhadas; cada teste usa um subconjunto"
)]

use template_auy_macros_core::ast::{
    Attr, AttrName, AttrValue, Binding, Block, BlockKind, Element, EnumLiteral, Expr, ExprPath,
    ExprTy, Name, Node, Position, SpanCoord, Version,
};
use template_auy_macros_core::diag::TemplateDiag;
use template_auy_macros_core::project::Projections;
use template_auy_macros_core::schema::{
    AttrSpec, Category, ContentModel, ElementSpec, Placement, Schema,
};
use template_auy_macros_core::validate::Validation;

const A_ATTRS: &[AttrSpec] = &[AttrSpec {
    name: "href",
    position: Position::Url,
    enum_literal: false,
    values: &[],
}];

const IMG_ATTRS: &[AttrSpec] = &[
    AttrSpec {
        name: "src",
        position: Position::Url,
        enum_literal: false,
        values: &[],
    },
    AttrSpec {
        name: "alt",
        position: Position::Attr,
        enum_literal: false,
        values: &[],
    },
];

const GLOBALS: &[AttrSpec] = &[
    AttrSpec {
        name: "class",
        position: Position::Class,
        enum_literal: false,
        values: &[],
    },
    AttrSpec {
        name: "id",
        position: Position::Attr,
        enum_literal: false,
        values: &[],
    },
];

static ELEMENTS: &[ElementSpec] = &[
    ElementSpec {
        name: "article",
        category: Category::Flow,
        content: ContentModel::Flow,
        void: false,
        placement: Placement::Any,
        attrs: &[],
    },
    ElementSpec {
        name: "p",
        category: Category::Phrasing,
        content: ContentModel::Phrasing,
        void: false,
        placement: Placement::Any,
        attrs: &[],
    },
    ElementSpec {
        name: "span",
        category: Category::Phrasing,
        content: ContentModel::Phrasing,
        void: false,
        placement: Placement::Any,
        attrs: &[],
    },
    ElementSpec {
        name: "a",
        category: Category::Phrasing,
        content: ContentModel::Phrasing,
        void: false,
        placement: Placement::Any,
        attrs: A_ATTRS,
    },
    ElementSpec {
        name: "img",
        category: Category::Phrasing,
        content: ContentModel::Empty,
        void: true,
        placement: Placement::Any,
        attrs: IMG_ATTRS,
    },
    ElementSpec {
        name: "pre",
        category: Category::Flow,
        content: ContentModel::Flow,
        void: false,
        placement: Placement::Any,
        attrs: &[],
    },
    ElementSpec {
        name: "textarea",
        category: Category::Phrasing,
        content: ContentModel::Text,
        void: false,
        placement: Placement::Any,
        attrs: &[],
    },
    ElementSpec {
        name: "h1",
        category: Category::Phrasing,
        content: ContentModel::Phrasing,
        void: false,
        placement: Placement::Any,
        attrs: &[],
    },
    ElementSpec {
        name: "li",
        category: Category::Phrasing,
        content: ContentModel::Phrasing,
        void: false,
        placement: Placement::Any,
        attrs: &[],
    },
    ElementSpec {
        name: "Page",
        category: Category::Metadata,
        content: ContentModel::Flow,
        void: false,
        placement: Placement::RootOnly,
        attrs: &[],
    },
];

/// Schema mínimo injetado nos testes.
#[must_use]
pub const fn schema() -> Schema {
    Schema::new(ELEMENTS, GLOBALS)
}

/// Predicado de chave de asset para testes de F0.
#[must_use]
pub const fn any_asset_key(_: &str) -> bool {
    true
}

/// Entrada de validação completa de F0.
#[must_use]
pub const fn validation(schema: &Schema) -> Validation<'_> {
    Validation {
        version: Some(Version::V1),
        schema,
        projections: Projections::F0,
        asset_key: any_asset_key,
    }
}

/// Coordenada lógica.
#[must_use]
pub const fn at(line: u32, column: u32) -> SpanCoord {
    SpanCoord::new(line, column)
}

/// Nome com span padrão.
#[must_use]
pub const fn name(text: &'static str) -> Name {
    Name::new(text, at(1, 1))
}

/// Nó de interpolação.
#[must_use]
pub const fn expr(ty: ExprTy, pos: Position) -> Node {
    Node::Expr(Expr {
        ty,
        pos,
        span: at(1, 1),
    })
}

/// Elemento sem atributos.
#[must_use]
pub const fn element(name_text: &'static str, children: Vec<Node>) -> Node {
    Node::Element(Element {
        name: name(name_text),
        attrs: Vec::new(),
        children,
    })
}

/// Parágrafo.
#[must_use]
pub const fn p(children: Vec<Node>) -> Node {
    element("p", children)
}

/// Bloco `@if` com uma ligação.
#[must_use]
pub fn if_block(binding: Binding, body: Vec<Node>) -> Node {
    Node::Block(Block {
        kind: BlockKind::If,
        bindings: vec![binding],
        body,
        span: at(2, 5),
    })
}

/// Caminho de expressão.
#[must_use]
pub fn path(segments: &'static [&'static str], call: bool) -> ExprPath {
    ExprPath::new(segments, call)
}

/// Atributo com valor de expressão.
#[must_use]
pub const fn attr_expr(name_text: &'static str, expr: Expr) -> Attr {
    Attr {
        name: AttrName::new(name_text),
        value: AttrValue::Expr(expr),
        span: at(1, 5),
    }
}

/// Atributo com enum literal.
#[must_use]
pub const fn attr_literal(name_text: &'static str, literal: &'static str) -> Attr {
    Attr {
        name: AttrName::new(name_text),
        value: AttrValue::Literal(EnumLiteral::new(literal)),
        span: at(1, 5),
    }
}

/// Códigos dos diagnósticos, na ordem.
#[must_use]
pub fn codes(diags: &[TemplateDiag]) -> Vec<&'static str> {
    diags.iter().map(|diag| diag.code.as_str()).collect()
}
