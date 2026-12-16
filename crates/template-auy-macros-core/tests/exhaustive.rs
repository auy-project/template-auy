//! Exaustividade: um `kind` sem projetor registrado falha `ast.exhaustive`.

mod common;

use template_auy_macros_core::ast::{
    Asset, AssetKey, AssetPosition, Attr, AttrName, AttrValue, Binding, Block, BlockKind,
    Component, ComponentPath, ComponentShape, Element, Expr, ExprTy, Fragment, Literal, Method,
    Name, Node, NodeKind, Operation, OperationId, PartialId, Position, Prop, Slot, SlotName,
    SpanCoord,
};
use template_auy_macros_core::project::{KindSet, Projections};
use template_auy_macros_core::validate::validate;

fn all_kinds() -> (Node, SpanCoord) {
    let asset_span = SpanCoord::new(9, 9);
    let tree = Node::Fragment(Fragment {
        children: vec![
            Node::Literal(Literal { text: "x" }),
            Node::Element(Element {
                name: Name::new("p", SpanCoord::new(1, 1)),
                attrs: vec![Attr {
                    name: AttrName::new("class"),
                    value: AttrValue::Expr(Expr {
                        ty: ExprTy::CssIdent,
                        pos: Position::Class,
                        span: SpanCoord::new(1, 5),
                    }),
                    span: SpanCoord::new(1, 5),
                }],
                children: vec![Node::Expr(Expr {
                    ty: ExprTy::Msg,
                    pos: Position::Text,
                    span: SpanCoord::new(1, 10),
                })],
            }),
            Node::Block(Block {
                kind: BlockKind::If,
                bindings: vec![Binding::Condition(common::path(&["items"], false))],
                body: Vec::new(),
                span: SpanCoord::new(2, 1),
            }),
            Node::Component(Component {
                path: ComponentPath::new("Card"),
                shape: ComponentShape::Props,
                props: vec![Prop {
                    name: Name::new("href", SpanCoord::new(3, 5)),
                    value: Expr {
                        ty: ExprTy::Href,
                        pos: Position::Attr,
                        span: SpanCoord::new(3, 11),
                    },
                }],
                children: Vec::new(),
                span: SpanCoord::new(3, 1),
            }),
            Node::Slot(Slot {
                name: SlotName::new("main"),
                children: Vec::new(),
                span: SpanCoord::new(4, 1),
            }),
            Node::Operation(Operation {
                id: OperationId::new("Save"),
                method: Method::Post,
                partial: Some(PartialId::new("Results")),
                span: SpanCoord::new(5, 1),
            }),
            Node::Asset(Asset {
                key: AssetKey::new("app.js"),
                pos: AssetPosition::Head,
                span: asset_span,
            }),
        ],
    });
    (tree, asset_span)
}

#[test]
fn kind_without_projector_fails_ast_exhaustive() {
    let schema = common::schema();
    let (tree, asset_span) = all_kinds();
    let mut input = common::validation(&schema);
    input.projections = Projections {
        golden: KindSet::ALL.without(NodeKind::Asset),
        ..Projections::F0
    };
    let diags = validate(&tree, &input);
    let missing: Vec<&template_auy_macros_core::diag::TemplateDiag> = diags
        .iter()
        .filter(|diag| diag.code == template_auy_macros_core::diag::DiagCode::AstExhaustive)
        .collect();
    assert_eq!(missing.len(), 1);
    assert_eq!(missing.first().and_then(|diag| diag.span), Some(asset_span));
}

#[test]
fn complete_projections_pass() {
    let schema = common::schema();
    let (tree, _) = all_kinds();
    let diags = validate(&tree, &common::validation(&schema));
    assert!(diags.is_empty(), "{:?}", common::codes(&diags));
}
