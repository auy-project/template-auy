//! Ordem fixa dos validadores e fatality de `ast.version`/`template.parse`.

mod common;

use template_auy_macros_core::ast::{
    Element, Expr, ExprTy, Name, Node, Position, SpanCoord, Version,
};
use template_auy_macros_core::diag::{DiagCode, TemplateDiag};
use template_auy_macros_core::validate::validate;

fn run(tree: &Node, version: Option<Version>) -> Vec<TemplateDiag> {
    let schema = common::schema();
    let mut input = common::validation(&schema);
    input.version = version;
    validate(tree, &input)
}

fn unknown_element_with_bad_escape() -> Node {
    Node::Element(Element {
        name: Name::new("widget", SpanCoord::new(1, 1)),
        attrs: Vec::new(),
        children: vec![Node::Expr(Expr {
            ty: ExprTy::Href,
            pos: Position::Text,
            span: SpanCoord::new(1, 13),
        })],
    })
}

#[test]
fn independent_errors_follow_the_fixed_order() {
    let diags = run(&unknown_element_with_bad_escape(), Some(Version::V1));
    assert_eq!(
        common::codes(&diags),
        vec!["element.unknown", "escape.text.invalid"]
    );
}

#[test]
fn ast_version_stops_every_later_validator() {
    let diags = run(&unknown_element_with_bad_escape(), None);
    assert_eq!(common::codes(&diags), vec!["ast.version"]);
}

#[test]
fn template_parse_is_fatal() {
    let tree = Node::Element(Element {
        name: Name::new("", SpanCoord::new(1, 1)),
        attrs: Vec::new(),
        children: vec![Node::Expr(Expr {
            ty: ExprTy::Href,
            pos: Position::Text,
            span: SpanCoord::new(1, 5),
        })],
    });
    let diags = run(&tree, Some(Version::V1));
    assert_eq!(common::codes(&diags), vec!["template.parse"]);
    assert_eq!(
        diags.first().and_then(|diag| diag.span),
        Some(SpanCoord::new(1, 1))
    );
}

#[test]
fn children_error_precedes_escape_error() {
    let tree = Node::Element(Element {
        name: Name::new("img", SpanCoord::new(1, 1)),
        attrs: Vec::new(),
        children: vec![Node::Expr(Expr {
            ty: ExprTy::Href,
            pos: Position::Text,
            span: SpanCoord::new(1, 5),
        })],
    });
    let diags = run(&tree, Some(Version::V1));
    assert_eq!(
        common::codes(&diags),
        vec!["children.invalid", "escape.text.invalid"]
    );
}

#[test]
fn page_is_root_only() {
    let nested = Node::Element(Element {
        name: Name::new("article", SpanCoord::new(1, 1)),
        attrs: Vec::new(),
        children: vec![Node::Element(Element {
            name: Name::new("Page", SpanCoord::new(2, 5)),
            attrs: Vec::new(),
            children: Vec::new(),
        })],
    });
    let diags = run(&nested, Some(Version::V1));
    assert!(
        diags
            .iter()
            .any(|diag| diag.code == DiagCode::ChildrenInvalid
                && diag.span == Some(SpanCoord::new(2, 5))),
        "{:?}",
        common::codes(&diags)
    );

    let root = Node::Element(Element {
        name: Name::new("Page", SpanCoord::new(1, 1)),
        attrs: Vec::new(),
        children: Vec::new(),
    });
    assert_eq!(run(&root, Some(Version::V1)), Vec::<TemplateDiag>::new());
}
