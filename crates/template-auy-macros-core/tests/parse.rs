//! Parser puro: coordenadas de span e preservação de tokens.
#![expect(
    clippy::expect_used,
    clippy::panic,
    reason = "teste de parser: entradas fixas e válidas; o panic é diagnóstico"
)]

use std::str::FromStr;

use proc_macro2::TokenStream;
use template_auy_macros_core::ast::{AssetPosition, Fragment, Node, NodeKind, Position, SpanCoord};
use template_auy_macros_core::diag::DiagCode;
use template_auy_macros_core::parse::parse;
use template_auy_macros_core::project::Projections;
use template_auy_macros_core::schema::{
    AttrSpec, Category, ContentModel, ElementSpec, Placement, Schema,
};

const ATTRS: &[AttrSpec] = &[AttrSpec {
    name: "href",
    position: Position::Url,
    enum_literal: false,
    values: &[],
}];

static ELEMENTS: &[ElementSpec] = &[
    ElementSpec {
        name: "p",
        category: Category::Flow,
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
        attrs: ATTRS,
    },
];

fn schema() -> Schema {
    Schema::new(ELEMENTS, &[])
}

const fn any_asset_key(_: &str) -> bool {
    true
}

const fn no_asset_key(_: &str) -> bool {
    false
}

fn parse_source(source: &str) -> template_auy_macros_core::parse::Program {
    let tokens = TokenStream::from_str(source).expect("tokens válidos");
    parse(tokens, &schema()).expect("template parseia")
}

fn first_element(
    program: &template_auy_macros_core::parse::Program,
) -> &template_auy_macros_core::ast::Element {
    let Node::Fragment(Fragment { children }) = &program.ast else {
        panic!("raiz deve ser fragmento");
    };
    let Some(Node::Element(element)) = children.first() else {
        panic!("primeiro filho deve ser elemento");
    };
    element
}

#[test]
fn first_column_token_becomes_one_based_span() {
    // `p` está na coluna zero do fonte; `SpanCoord` declara colunas base 1.
    let program = parse_source("p { Text::new(\"x\") }");
    let span = first_element(&program).name.span();
    assert_eq!(span, SpanCoord::new(1, 1));
    assert!(span.is_well_formed());
}

#[test]
fn expression_tokens_stay_verbatim_after_span_conversion() {
    let program = parse_source("a href=(foo(1, 2)) { Text::new(\"x\") }");
    let element = first_element(&program);
    assert_eq!(element.name.span(), SpanCoord::new(1, 1));
    assert!(element.children.iter().all(|node| match node {
        Node::Expr(expr) => expr.span.is_well_formed(),
        _ => true,
    }));
    assert!(
        program
            .exprs
            .iter()
            .any(|entry| entry.tokens.to_string() == "foo (1 , 2)"),
        "tokens da expressão devem sobreviver à conversão de span"
    );
    assert_eq!(program.ast.kind(), NodeKind::Fragment);
}

fn compile_node(
    source: &str,
) -> (
    template_auy_macros_core::parse::Program,
    Vec<template_auy_macros_core::diag::TemplateDiag>,
) {
    let tokens = TokenStream::from_str(source).expect("tokens válidos");
    let program = parse(tokens, &schema()).expect("template parseia");
    let validation = template_auy_macros_core::validate::Validation {
        version: Some(template_auy_macros_core::ast::Version::V1),
        schema: &schema(),
        asset_key: any_asset_key,
        projections: Projections::ALL,
    };
    let diags = template_auy_macros_core::validate::validate(&program.ast, &validation);
    (program, diags)
}

#[test]
fn props_syntax_is_explicit_and_canonical() {
    let (program, diags) =
        compile_node("Card props(title: Text::new(\"B\"), href: foo()) { Text::new(\"x\") }");
    assert_eq!(diags, []);
    let Node::Fragment(Fragment { children }) = &program.ast else {
        panic!("raiz deve ser fragmento");
    };
    let Some(Node::Component(component)) = children.first() else {
        panic!("filho deve ser componente");
    };
    let names: Vec<_> = component
        .props
        .iter()
        .map(|prop| prop.name.text())
        .collect();
    assert_eq!(names, ["href", "title"]);
    assert_eq!(
        component.shape,
        template_auy_macros_core::ast::ComponentShape::Props
    );
    assert_eq!(component.children.len(), 1);
}

#[test]
fn duplicate_props_fail_in_the_core() {
    let (_, diags) = compile_node(
        "Card props(title: Text::new(\"A\"), title: Text::new(\"B\")) { Text::new(\"x\") }",
    );
    assert!(
        diags
            .iter()
            .any(|diag| diag.code == DiagCode::PropDuplicate),
        "duplicata deve falhar no núcleo: {diags:?}"
    );
}

#[test]
fn bare_block_is_children_not_props() {
    let (program, diags) = compile_node("Card { Text::new(\"x\") }");
    assert_eq!(diags, []);
    let Node::Fragment(Fragment { children }) = &program.ast else {
        panic!("raiz deve ser fragmento");
    };
    let Some(Node::Component(component)) = children.first() else {
        panic!("filho deve ser componente");
    };
    assert_eq!(component.props, []);
    assert_eq!(
        component.shape,
        template_auy_macros_core::ast::ComponentShape::Bare
    );
    assert_eq!(component.children.len(), 1);
}

#[test]
fn invalid_enum_literal_fails_against_the_spec_values() {
    static ENUM_ATTRS: &[AttrSpec] = &[AttrSpec {
        name: "dir",
        position: Position::Attr,
        enum_literal: true,
        values: &["ltr", "rtl", "auto"],
    }];
    static ENUM_ELEMENTS: &[ElementSpec] = &[ElementSpec {
        name: "p",
        category: Category::Flow,
        content: ContentModel::Phrasing,
        void: false,
        placement: Placement::Any,
        attrs: ENUM_ATTRS,
    }];
    let schema = Schema::new(ENUM_ELEMENTS, &[]);
    let tokens =
        TokenStream::from_str("p dir=\"banana\" { Text::new(\"x\") }").expect("tokens válidos");
    let program = parse(tokens, &schema).expect("template parseia");
    let validation = template_auy_macros_core::validate::Validation {
        version: Some(template_auy_macros_core::ast::Version::V1),
        schema: &schema,
        asset_key: any_asset_key,
        projections: Projections::ALL,
    };
    let diags = template_auy_macros_core::validate::validate(&program.ast, &validation);
    assert_eq!(
        diags.iter().map(|diag| diag.code).collect::<Vec<_>>(),
        [DiagCode::EnumLiteralInvalid],
        "literal fora da spec deve falhar no núcleo"
    );
    let valid =
        TokenStream::from_str("p dir=\"rtl\" { Text::new(\"x\") }").expect("tokens válidos");
    let program = parse(valid, &schema).expect("template parseia");
    let diags = template_auy_macros_core::validate::validate(&program.ast, &validation);
    assert_eq!(diags, [], "literal da spec deve passar");
}

#[test]
fn props_without_children_is_valid() {
    let program = parse_source("Card props(title: Text::new(\"x\"))");
    let Node::Fragment(Fragment { children }) = &program.ast else {
        panic!("raiz deve ser fragmento");
    };
    let Some(Node::Component(component)) = children.first() else {
        panic!("filho deve ser componente");
    };
    assert_eq!(
        component.shape,
        template_auy_macros_core::ast::ComponentShape::Props
    );
    assert_eq!(component.props.len(), 1);
    assert_eq!(component.children, []);
}

#[test]
fn else_binds_to_if_inside_an_element() {
    let program =
        parse_source("button { @if true { Text::new(\"a\") } @else { Text::new(\"b\") } }");
    let Node::Fragment(Fragment { children }) = &program.ast else {
        panic!("raiz deve ser fragmento");
    };
    let Some(Node::Element(element)) = children.first() else {
        panic!("filho deve ser elemento");
    };
    assert_eq!(element.children.len(), 1);
    assert!(matches!(element.children[0], Node::Block(_)));
}

#[test]
fn asset_declaration_becomes_metadata() {
    for (source, expected) in [
        ("@asset(\"app.js\", head);", AssetPosition::Head),
        ("@asset(\"app.js\", body_end);", AssetPosition::BodyEnd),
    ] {
        let program = parse_source(source);
        let Node::Fragment(Fragment { children }) = &program.ast else {
            panic!("raiz deve ser fragmento");
        };
        let Some(Node::Asset(asset)) = children.first() else {
            panic!("primeiro filho deve ser asset");
        };
        assert_eq!(asset.key.text(), "app.js");
        assert_eq!(asset.pos, expected);
    }
}

#[test]
fn asset_positions_conflict_but_identical_declarations_do_not() {
    let (_, diags) = compile_node("@asset(\"app.js\", head); @asset(\"app.js\", body_end);");
    assert!(
        diags
            .iter()
            .any(|diag| diag.code == DiagCode::AssetDuplicate)
    );
    let (_, diags) = compile_node("@asset(\"app.js\", head); @asset(\"app.js\", head);");
    assert!(
        !diags
            .iter()
            .any(|diag| diag.code == DiagCode::AssetDuplicate)
    );
}

#[test]
fn nested_asset_is_rejected() {
    let (_, diags) = compile_node("p { @asset(\"app.js\", head); }");
    assert!(
        diags
            .iter()
            .any(|diag| diag.code == DiagCode::AssetDeclaration)
    );
}

#[test]
fn invalid_asset_key_is_rejected() {
    let tokens = TokenStream::from_str("@asset(\"App.js\", head);").expect("tokens válidos");
    let program = parse(tokens, &schema()).expect("template parseia");
    let validation = template_auy_macros_core::validate::Validation {
        version: Some(template_auy_macros_core::ast::Version::V1),
        schema: &schema(),
        asset_key: no_asset_key,
        projections: Projections::ALL,
    };
    let diags = template_auy_macros_core::validate::validate(&program.ast, &validation);
    assert!(
        diags
            .iter()
            .any(|diag| diag.code == DiagCode::AssetDeclaration)
    );
}
