//! Nome de atributo: aceita `data-file-id` e normaliza `_` para `-` sem `syn`.

#![allow(
    unreachable_pub,
    reason = "reexportado por parse; modulo restrito ao crate"
)]

use alloc::string::{String, ToString};
use proc_macro2::{Ident, TokenTree};

use crate::parse::Cursor;

/// Lê o nome começando em `first`, consumindo segmentos separados por `-`.
pub fn parse_attr_name(cursor: &mut Cursor, first: &Ident) -> String {
    let mut name = first.to_string();
    loop {
        let hyphen = matches!(
            cursor.peek(),
            Some(TokenTree::Punct(punct)) if punct.as_char() == '-'
        );
        let segment = matches!(cursor.peek_at(1), Some(TokenTree::Ident(_)));
        if !hyphen || !segment {
            break;
        }
        cursor.bump();
        if let Some(TokenTree::Ident(part)) = cursor.bump() {
            name.push('-');
            name.push_str(&part.to_string());
        }
    }
    name.replace('_', "-")
}
