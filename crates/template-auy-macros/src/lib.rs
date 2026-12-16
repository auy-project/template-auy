//! Ponte `proc_macro` do `template-auy`.
//!
//! Esta crate converte tokens e spans; a regra de linguagem, a AST e o codegen pertencem a
//! `template-auy-macros-core`. Nenhum validador de domínio mora aqui.

extern crate proc_macro;

use proc_macro::TokenStream as ProcStream;
use proc_macro2::{Span, TokenStream};
use quote::{quote, quote_spanned};
use std::string::String;
use std::sync::LazyLock;
use std::vec::Vec;

use html_auy::spec::{ELEMENTS, Element as SpecElement, GLOBALS, ValueKind};
use template_auy_macros_core::ast::{Position, Version};
use template_auy_macros_core::codegen::CodegenProjector;
use template_auy_macros_core::diag::TemplateDiag;
use template_auy_macros_core::parse::{SpanTable, parse};
use template_auy_macros_core::project::{Projections, walk};
use template_auy_macros_core::schema::{
    AttrSpec, Category, ContentModel, ElementSpec, Placement, Schema,
};
use template_auy_macros_core::validate::{Validation, validate};

/// Expande `view! { … }` em uma expressão `template_auy::View`.
#[proc_macro]
pub fn view(input: ProcStream) -> ProcStream {
    expand(input.into()).into()
}

fn expand(input: TokenStream) -> TokenStream {
    let root = input
        .clone()
        .into_iter()
        .next()
        .map_or_else(Span::call_site, |token| token.span());
    let schema = schema();
    match parse(input, schema) {
        Err((diags, spans)) => render_diags(&diags, &spans, root),
        Ok(program) => {
            let validation = Validation {
                version: Some(Version::V1),
                schema,
                projections: Projections::ALL,
            };
            let diags = validate(&program.ast, &validation);
            if diags.is_empty() {
                let mut projector = CodegenProjector::new(schema, &program.exprs);
                walk(&program.ast, &mut projector);
                projector.finish()
            } else {
                render_diags(&diags, &program.spans, root)
            }
        }
    }
}

fn render_diags(diags: &[TemplateDiag], spans: &SpanTable, root: Span) -> TokenStream {
    let errors = diags.iter().map(|diag| {
        let span = diag.span.and_then(|coord| spans.get(coord)).unwrap_or(root);
        let text = render_message(diag);
        quote_spanned! {span=> ::core::compile_error!(#text); }
    });
    quote! { { #(#errors)* ::core::unreachable!() } }
}

fn render_message(diag: &TemplateDiag) -> String {
    let mut text = String::from(diag.code.as_str());
    text.push_str(": ");
    text.push_str(diag.message);
    if let Some(hint) = diag.hint {
        text.push_str("\n  = hint: ");
        text.push_str(hint);
    }
    text.push_str("\n  = reproduce: ");
    text.push_str(diag.reproduce);
    text
}

fn schema() -> &'static Schema {
    static SCHEMA: LazyLock<Schema> = LazyLock::new(build_schema);
    &SCHEMA
}

fn build_schema() -> Schema {
    let mut elements: Vec<ElementSpec> = Vec::new();
    for element in ELEMENTS {
        let mut attrs: Vec<AttrSpec> = Vec::new();
        let names: Vec<&'static str> = if element.order.is_empty() {
            element
                .required
                .iter()
                .chain(element.allowed.iter())
                .copied()
                .collect()
        } else {
            element.order.to_vec()
        };
        for name in names {
            push_attr(&mut attrs, element.name, name);
        }
        for global in GLOBALS {
            push_attr(&mut attrs, element.name, global.name);
        }
        elements.push(ElementSpec {
            name: element.name,
            category: category(element),
            content: content(element),
            void: element.void,
            placement: Placement::Any,
            attrs: Box::leak(attrs.into_boxed_slice()),
        });
    }
    let globals: Vec<AttrSpec> = GLOBALS
        .iter()
        .map(|global| AttrSpec {
            name: global.name,
            position: position(global.name),
            enum_literal: matches!(global.kind, ValueKind::Enum),
        })
        .collect();
    Schema::new(
        Box::leak(elements.into_boxed_slice()),
        Box::leak(globals.into_boxed_slice()),
    )
}

fn push_attr(attrs: &mut Vec<AttrSpec>, element: &str, name: &'static str) {
    if name.contains('*') || attrs.iter().any(|attr| attr.name == name) {
        return;
    }
    let enum_literal = html_auy::spec::attr_values(element, name)
        .is_some_and(|values| matches!(values.kind, ValueKind::Enum));
    attrs.push(AttrSpec {
        name,
        position: position(name),
        enum_literal,
    });
}

fn position(name: &str) -> Position {
    match name {
        "href" | "src" | "srcset" | "action" | "poster" | "cite" | "data" => Position::Url,
        "class" => Position::Class,
        _ => Position::Attr,
    }
}

fn category(element: &SpecElement) -> Category {
    if element.categories.contains(&"phrasing") {
        Category::Phrasing
    } else if element.categories.contains(&"metadata") {
        Category::Metadata
    } else {
        Category::Flow
    }
}

fn content(element: &SpecElement) -> ContentModel {
    if element.void {
        return ContentModel::Empty;
    }
    if matches!(element.name, "textarea" | "title") {
        return ContentModel::Text;
    }
    if element.children.contains(&"phrasing") && !element.children.contains(&"flow") {
        ContentModel::Phrasing
    } else {
        ContentModel::Flow
    }
}
