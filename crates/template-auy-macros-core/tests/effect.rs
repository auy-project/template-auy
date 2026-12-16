//! Efeitos proibidos em bloco: relógio, ambiente, id, caminho e aleatoriedade.

mod common;

use template_auy_macros_core::ast::{Binding, SpanCoord};
use template_auy_macros_core::diag::DiagCode;
use template_auy_macros_core::validate::validate;

fn assert_effect(segments: &'static [&'static str], call: bool) {
    let schema = common::schema();
    let input = common::validation(&schema);
    let tree = common::p(vec![common::if_block(
        Binding::Condition(common::path(segments, call)),
        Vec::new(),
    )]);
    let diags = validate(&tree, &input);
    assert_eq!(
        common::codes(&diags),
        vec![DiagCode::EffectPresent.as_str()],
        "caminho {segments:?} deveria falhar",
    );
    assert_eq!(
        diags.first().and_then(|diag| diag.span),
        Some(SpanCoord::new(2, 5))
    );
}

#[test]
fn clock_in_block_fails() {
    assert_effect(&["SystemTime", "now"], true);
}

#[test]
fn environment_in_block_fails() {
    assert_effect(&["std", "env", "var"], true);
}

#[test]
fn randomness_in_block_fails() {
    assert_effect(&["rand", "random"], true);
}

#[test]
fn generated_id_in_block_fails() {
    assert_effect(&["Uuid", "new_v4"], true);
}

#[test]
fn file_path_in_block_fails() {
    assert_effect(&["std", "fs", "read"], true);
}

#[test]
fn plain_value_in_block_passes() {
    let schema = common::schema();
    let input = common::validation(&schema);
    let tree = common::p(vec![common::if_block(
        Binding::Condition(common::path(&["items"], false)),
        vec![common::expr(
            template_auy_macros_core::ast::ExprTy::Text,
            template_auy_macros_core::ast::Position::Text,
        )],
    )]);
    let diags = validate(&tree, &input);
    assert!(diags.is_empty(), "{:?}", common::codes(&diags));
}
