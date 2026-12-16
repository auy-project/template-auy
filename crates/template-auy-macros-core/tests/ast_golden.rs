//! Golden da AST normalizada, byte a byte, e a função pura de whitespace.

mod common;

use template_auy_macros_core::ast::{
    Asset, AssetKey, AssetPosition, Attr, AttrName, AttrValue, Binding, Block, BlockKind,
    Component, ComponentPath, ComponentShape, Element, EnumLiteral, Expr, ExprPath, ExprTy,
    Fragment, Literal, Method, Name, Node, Operation, OperationId, PartialId, Position, Prop, Slot,
    SlotName, normalize_whitespace,
};
use template_auy_macros_core::project::{GoldenProjector, walk};

fn golden(node: &Node) -> String {
    let mut projector = GoldenProjector::new();
    walk(node, &mut projector);
    projector.into_output()
}

fn assert_golden(node: &Node, expected: &str) {
    let first = golden(node);
    let second = golden(node);
    assert_eq!(first, second, "projeção não determinística");
    assert_eq!(first, expected);
}

#[test]
fn literal_golden() {
    let node = Node::Literal(Literal {
        text: "Olá, <mundo> & você",
    });
    assert_golden(
        &node,
        concat!("template-ast/1\n", "literal \"Olá, <mundo> & você\"\n"),
    );
}

#[test]
fn expr_golden() {
    let node = Node::Expr(Expr {
        ty: ExprTy::Msg,
        pos: Position::Text,
        span: common::at(1, 1),
    });
    assert_golden(&node, concat!("template-ast/1\n", "expr Msg text @1:1\n"));
}

#[test]
fn element_with_attrs_golden() {
    let node = Node::Element(Element {
        name: Name::new("article", common::at(1, 1)),
        attrs: vec![
            Attr {
                name: AttrName::new("class"),
                value: AttrValue::Expr(Expr {
                    ty: ExprTy::CssIdent,
                    pos: Position::Class,
                    span: common::at(1, 9),
                }),
                span: common::at(1, 9),
            },
            Attr {
                name: AttrName::new("method"),
                value: AttrValue::Literal(EnumLiteral::new("post")),
                span: common::at(1, 20),
            },
        ],
        children: vec![Node::Element(Element {
            name: Name::new("h1", common::at(2, 5)),
            attrs: Vec::new(),
            children: vec![Node::Expr(Expr {
                ty: ExprTy::Msg,
                pos: Position::Text,
                span: common::at(2, 9),
            })],
        })],
    });
    assert_golden(
        &node,
        concat!(
            "template-ast/1\n",
            "element article @1:1\n",
            "  attr class = expr(CssIdent, class) @1:9\n",
            "  attr method = \"post\" @1:20\n",
            "  element h1 @2:5\n",
            "    expr Msg text @2:9\n",
        ),
    );
}

#[test]
fn fragment_golden() {
    let node = Node::Fragment(Fragment {
        children: vec![
            Node::Element(Element {
                name: Name::new("p", common::at(1, 1)),
                attrs: Vec::new(),
                children: vec![Node::Literal(Literal { text: "a" })],
            }),
            Node::Element(Element {
                name: Name::new("p", common::at(1, 5)),
                attrs: Vec::new(),
                children: vec![Node::Literal(Literal { text: "b" })],
            }),
        ],
    });
    assert_golden(
        &node,
        concat!(
            "template-ast/1\n",
            "fragment\n",
            "  element p @1:1\n",
            "    literal \"a\"\n",
            "  element p @1:5\n",
            "    literal \"b\"\n",
        ),
    );
}

#[test]
fn if_block_golden() {
    let node = Node::Block(Block {
        kind: BlockKind::If,
        bindings: vec![
            Binding::Optional {
                name: Name::new("summary", common::at(2, 4)),
                source: ExprPath::new(&["summary"], false),
            },
            Binding::Condition(ExprPath::new(&["has_items"], false)),
        ],
        body: vec![Node::Expr(Expr {
            ty: ExprTy::SemanticNode,
            pos: Position::Text,
            span: common::at(3, 5),
        })],
        span: common::at(2, 1),
    });
    assert_golden(
        &node,
        concat!(
            "template-ast/1\n",
            "block if [optional summary=summary, condition=has_items] @2:1\n",
            "  expr SemanticNode text @3:5\n",
        ),
    );
}

#[test]
fn for_block_golden() {
    let node = Node::Block(Block {
        kind: BlockKind::For,
        bindings: vec![Binding::Value {
            name: Name::new("item", common::at(3, 5)),
            source: ExprPath::new(&["items"], false),
        }],
        body: vec![Node::Element(Element {
            name: Name::new("li", common::at(4, 5)),
            attrs: Vec::new(),
            children: vec![Node::Expr(Expr {
                ty: ExprTy::Text,
                pos: Position::Text,
                span: common::at(4, 9),
            })],
        })],
        span: common::at(3, 1),
    });
    assert_golden(
        &node,
        concat!(
            "template-ast/1\n",
            "block for [value item=items] @3:1\n",
            "  element li @4:5\n",
            "    expr Text text @4:9\n",
        ),
    );
}

#[test]
fn match_block_golden() {
    let node = Node::Block(Block {
        kind: BlockKind::Match,
        bindings: vec![Binding::Scrutinee(ExprPath::new(&["value"], false))],
        body: vec![Node::Block(Block {
            kind: BlockKind::Else,
            bindings: Vec::new(),
            body: vec![Node::Literal(Literal { text: "x" })],
            span: common::at(6, 5),
        })],
        span: common::at(5, 1),
    });
    assert_golden(
        &node,
        concat!(
            "template-ast/1\n",
            "block match [scrutinee=value] @5:1\n",
            "  block else [] @6:5\n",
            "    literal \"x\"\n",
        ),
    );
}

#[test]
fn component_golden() {
    let node = Node::Component(Component {
        path: ComponentPath::new("ArticleCard"),
        shape: ComponentShape::Props,
        props: vec![
            Prop {
                name: Name::new("href", common::at(7, 9)),
                value: Expr {
                    ty: ExprTy::Href,
                    pos: Position::Attr,
                    span: common::at(7, 16),
                },
            },
            Prop {
                name: Name::new("title", common::at(7, 30)),
                value: Expr {
                    ty: ExprTy::Msg,
                    pos: Position::Attr,
                    span: common::at(7, 35),
                },
            },
        ],
        children: vec![Node::Slot(Slot {
            name: SlotName::new("main"),
            children: Vec::new(),
            span: common::at(8, 5),
        })],
        span: common::at(7, 1),
    });
    assert_golden(
        &node,
        concat!(
            "template-ast/1\n",
            "component ArticleCard props=[href: Href, title: Msg] @7:1\n",
            "  slot main @8:5\n",
        ),
    );
}

#[test]
fn slot_golden() {
    let node = Node::Slot(Slot {
        name: SlotName::new("main"),
        children: vec![Node::Element(Element {
            name: Name::new("p", common::at(9, 9)),
            attrs: Vec::new(),
            children: vec![Node::Literal(Literal { text: "conteúdo" })],
        })],
        span: common::at(9, 1),
    });
    assert_golden(
        &node,
        concat!(
            "template-ast/1\n",
            "slot main @9:1\n",
            "  element p @9:9\n",
            "    literal \"conteúdo\"\n",
        ),
    );
}

#[test]
fn operation_and_asset_golden() {
    let node = Node::Fragment(Fragment {
        children: vec![
            Node::Operation(Operation {
                id: OperationId::new("Save"),
                method: Method::Post,
                partial: Some(PartialId::new("Items")),
                span: common::at(10, 1),
            }),
            Node::Asset(Asset {
                key: AssetKey::new("app.js"),
                pos: AssetPosition::Head,
                span: common::at(10, 20),
            }),
        ],
    });
    assert_golden(
        &node,
        concat!(
            "template-ast/1\n",
            "fragment\n",
            "  operation Save post partial=Items @10:1\n",
            "  asset app.js head @10:20\n",
        ),
    );
}

#[test]
fn whitespace_is_preserved_inside_pre_and_textarea() {
    let raw = Node::Fragment(Fragment {
        children: vec![
            Node::Element(Element {
                name: Name::new("pre", common::at(1, 1)),
                attrs: Vec::new(),
                children: vec![Node::Literal(Literal { text: " x " })],
            }),
            Node::Element(Element {
                name: Name::new("textarea", common::at(2, 1)),
                attrs: Vec::new(),
                children: vec![Node::Literal(Literal { text: "\n y" })],
            }),
        ],
    });
    assert_golden(
        &normalize_whitespace(&raw),
        concat!(
            "template-ast/1\n",
            "fragment\n",
            "  element pre @1:1\n",
            "    literal \" x \"\n",
            "  element textarea @2:1\n",
            "    literal \"\\n y\"\n",
        ),
    );
}

#[test]
fn whitespace_between_elements_is_discarded() {
    let raw = Node::Element(Element {
        name: Name::new("div", common::at(1, 1)),
        attrs: Vec::new(),
        children: vec![
            Node::Literal(Literal { text: "  \n " }),
            Node::Element(Element {
                name: Name::new("span", common::at(2, 1)),
                attrs: Vec::new(),
                children: Vec::new(),
            }),
        ],
    });
    assert_golden(
        &normalize_whitespace(&raw),
        concat!(
            "template-ast/1\n",
            "element div @1:1\n",
            "  element span @2:1\n",
        ),
    );
}
