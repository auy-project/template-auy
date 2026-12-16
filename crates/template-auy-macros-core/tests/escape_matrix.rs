//! Matriz `Position × ExprTy`: cada par tem caso positivo e negativo.

mod common;

use template_auy_macros_core::ast::{Element, Expr, ExprTy, Name, Node, Position};
use template_auy_macros_core::diag::DiagCode;
use template_auy_macros_core::validate::{escape_allows, validate};

const fn expected(position: Position, ty: ExprTy) -> bool {
    match position {
        Position::Text | Position::Child => {
            matches!(ty, ExprTy::Msg | ExprTy::Text | ExprTy::SemanticNode)
        }
        Position::Attr => matches!(ty, ExprTy::Alt | ExprTy::Text),
        Position::Url => matches!(ty, ExprTy::Href),
        Position::Class => matches!(ty, ExprTy::CssIdent),
        Position::Json => matches!(ty, ExprTy::Text),
    }
}

const fn expected_code(position: Position) -> DiagCode {
    match position {
        Position::Url => DiagCode::EscapeUrlInvalid,
        Position::Class => DiagCode::EscapeClassInvalid,
        _ => DiagCode::EscapeTextInvalid,
    }
}

#[test]
fn every_position_and_type_has_positive_and_negative_case() {
    let schema = common::schema();
    let input = common::validation(&schema);
    for position in Position::ALL {
        for ty in ExprTy::ALL {
            let valid = expected(position, ty);
            assert_eq!(
                escape_allows(position, ty),
                valid,
                "matriz divergente em {} × {}",
                position.as_str(),
                ty.as_str()
            );
            let tree = common::p(vec![common::expr(ty, position)]);
            let diags = validate(&tree, &input);
            if valid {
                assert!(
                    diags.is_empty(),
                    "{} × {} deveria passar: {:?}",
                    position.as_str(),
                    ty.as_str(),
                    common::codes(&diags)
                );
            } else {
                assert_eq!(
                    common::codes(&diags),
                    vec![expected_code(position).as_str()],
                    "{} × {} deveria falhar",
                    position.as_str(),
                    ty.as_str()
                );
            }
        }
    }
}

#[test]
fn attribute_position_must_match_schema() {
    let tree = Node::Element(Element {
        name: Name::new("a", common::at(1, 1)),
        attrs: vec![common::attr_expr(
            "href",
            Expr {
                ty: ExprTy::Msg,
                pos: Position::Text,
                span: common::at(1, 5),
            },
        )],
        children: Vec::new(),
    });
    let schema = common::schema();
    let diags = validate(&tree, &common::validation(&schema));
    assert_eq!(common::codes(&diags), vec!["attribute.unknown"]);
}
