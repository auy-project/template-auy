//! Núcleo puro do `template-auy`.
//!
//! Aqui vivem a AST `template-ast/1`, os validadores em ordem fixa e os projetores. O crate não
//! depende de `proc_macro`, `html-auy`, I/O, relógio ou ambiente; a ponte traduz spans e o codegen
//! emite tokens Rust.
//!
//! # Forma
//!
//! - [`ast`]: nós imutáveis, `kind` fechado e a função pura de whitespace.
//! - [`diag`]: erro estruturado com código fechado, span, reprodução e dica.
//! - [`schema`]: tabela de elementos/atributos injetada pelo codegen, nunca lida em runtime.
//! - [`mod@validate`]: um passe em ordem fixa; `template.parse` e `ast.version` são fatais.
//! - [`project`]: uma travessia ([`walk`]) e projetores exaustivos (`golden`, `diag`).
//!
//! ```
//! use template_auy_macros_core::ast::{Expr, ExprTy, Node, Position, SpanCoord, Version};
//! use template_auy_macros_core::schema::Schema;
//!
//! let node = Node::Expr(Expr { ty: ExprTy::Msg, pos: Position::Text, span: SpanCoord::new(1, 1) });
//! assert_eq!(node.kind().as_str(), "expr");
//! assert_eq!(Version::V1.label(), "template-ast/1");
//! assert!(Schema::empty().element("p").is_none());
//! ```

#![no_std]

extern crate alloc;

pub mod ast;
pub(crate) mod attr_name;
pub mod codegen;
pub mod diag;
pub mod order;
pub mod parse;
pub mod project;
pub mod schema;
pub mod validate;

pub use ast::{ComponentShape, Node, NodeKind, SpanCoord, Version};
pub use diag::{DiagCode, TemplateDiag};
pub use project::{DiagProjector, GoldenProjector, KindSet, Projections, Projector, walk};
pub use schema::Schema;
pub use validate::{Validation, escape_allows, validate};
