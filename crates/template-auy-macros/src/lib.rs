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

use html_auy::spec::{ARIA_VALUES, ELEMENTS, Element as SpecElement, GLOBALS, ValueKind};
use template_auy_macros_core::ast::{Position, SpanCoord, Version};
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
        Err((diags, spans)) => render_diags(
            &diags,
            &spans,
            root,
            &template_auy_macros_core::ast::Node::Fragment(
                template_auy_macros_core::ast::Fragment {
                    children: Vec::new(),
                },
            ),
        ),
        Ok(program) => {
            let validation = Validation {
                version: Some(Version::V1),
                schema,
                asset_key: html_auy::AssetKey::is_valid,
                projections: Projections::ALL,
            };
            let diags = validate(&program.ast, &validation);
            if diags.is_empty() {
                let mut projector = CodegenProjector::new(schema, &program.exprs);
                walk(&program.ast, &mut projector);
                projector.finish()
            } else {
                render_diags(&diags, &program.spans, root, &program.ast)
            }
        }
    }
}

fn render_diags(
    diags: &[TemplateDiag],
    spans: &SpanTable,
    root: Span,
    ast: &template_auy_macros_core::ast::Node,
) -> TokenStream {
    let errors = diags.iter().map(|diag| {
        let span = diag.span.and_then(|coord| spans.get(coord)).unwrap_or(root);
        let text = diag
            .span
            .and_then(|coord| enum_context(ast, coord))
            .map_or_else(|| render_message(diag), enum_message);
        quote_spanned! {span=> ::core::compile_error!(#text); }
    });
    quote! { { #(#errors)* ::core::unreachable!() } }
}

/// Contexto de um literal enumerado inválido, para enriquecer o diagnóstico.
#[derive(Clone, Copy)]
struct EnumContext<'a> {
    element: &'a str,
    attr: &'static str,
    value: &'a str,
    values: &'static [&'static str],
}

/// Mesma mensagem, regra e lista de valores do `html!`.
fn enum_message(context: EnumContext<'_>) -> String {
    let EnumContext {
        element,
        attr,
        value,
        values,
    } = context;
    let is_aria = attr.starts_with("aria-");
    let is_global = GLOBALS.iter().any(|global| global.name == attr);
    let rule = if is_aria || is_global {
        format!("spec:{attr}")
    } else {
        format!("spec:element.{element}")
    };
    let message = if is_aria {
        format!("`{attr}=\"{value}\"` não é válido")
    } else {
        format!("`{attr}=\"{value}\"` não é válido em `{element}`")
    };
    format!(
        "{message}\n         = regra: {rule}\n         = ajuda: valores aceitos: {}",
        values.join(", ")
    )
}

/// Literal enumerado inválido na coordenada, se houver.
fn enum_context(
    node: &template_auy_macros_core::ast::Node,
    coord: SpanCoord,
) -> Option<EnumContext<'_>> {
    use template_auy_macros_core::ast::{AttrValue, Node};
    let mut stack = vec![node];
    while let Some(current) = stack.pop() {
        if let Node::Element(element) = current {
            for attr in &element.attrs {
                if attr.span != coord {
                    continue;
                }
                let AttrValue::Literal(literal) = &attr.value else {
                    continue;
                };
                let Some((spec_name, kind, values)) =
                    enum_attr_spec(element.name.text(), attr.name.text())
                else {
                    continue;
                };
                if matches!(kind, ValueKind::Enum) && !values.contains(&literal.text()) {
                    return Some(EnumContext {
                        element: element.name.text(),
                        attr: spec_name,
                        value: literal.text(),
                        values,
                    });
                }
            }
            stack.extend(&element.children);
        } else {
            stack.extend(current.children());
        }
    }
    None
}

/// Nome, tipo e valores aceitos de um atributo da spec.
type EnumSpec = (&'static str, ValueKind, &'static [&'static str]);

/// Tipo e valores aceitos por `(elemento, atributo)`, com fallback para global.
fn enum_attr_spec(element: &str, name: &str) -> Option<EnumSpec> {
    if let Some(entry) = html_auy::spec::attr_values(element, name) {
        return Some((entry.attr, entry.kind, entry.values));
    }
    GLOBALS
        .iter()
        .find(|global| global.name == name)
        .map(|global| (global.name, global.kind, global.values))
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
        let names: Vec<&'static str> = element
            .required
            .iter()
            .chain(element.allowed.iter())
            .copied()
            .collect();
        for name in names {
            push_attr(&mut attrs, element.name, name);
        }
        for global in GLOBALS {
            push_attr(&mut attrs, element.name, global.name);
        }
        for aria in ARIA_VALUES {
            push_attr(&mut attrs, element.name, aria.name);
        }
        if !element.roles.is_empty() {
            attrs.push(AttrSpec {
                name: "role",
                position: Position::Attr,
                enum_literal: true,
                values: element.roles,
            });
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
            values: global.values,
        })
        .collect();
    Schema::new(
        Box::leak(elements.into_boxed_slice()),
        Box::leak(globals.into_boxed_slice()),
    )
}

fn push_attr(attrs: &mut Vec<AttrSpec>, element: &str, name: &'static str) {
    if attrs.iter().any(|attr| attr.name == name) {
        return;
    }
    if name.contains('*') {
        if name == "data-*" {
            attrs.push(AttrSpec {
                name,
                position: Position::Attr,
                enum_literal: false,
                values: &[],
            });
        }
        return;
    }
    let empty: &'static [&'static str] = &[];
    let (enum_literal, accepted) = match value_spec(element, name) {
        Some((kind, values)) => (matches!(kind, ValueKind::Enum), values),
        None => (false, empty),
    };
    attrs.push(AttrSpec {
        name,
        position: position(name),
        enum_literal,
        values: accepted,
    });
}

/// Tipo e valores de um atributo: ARIA, depois tabela do elemento, depois global.
fn value_spec(element: &str, name: &str) -> Option<(ValueKind, &'static [&'static str])> {
    if let Some(aria) = ARIA_VALUES.iter().find(|aria| aria.name == name) {
        return Some((aria.kind, aria.values));
    }
    if let Some(entry) = html_auy::spec::attr_values(element, name) {
        return Some((entry.kind, entry.values));
    }
    GLOBALS
        .iter()
        .find(|global| global.name == name)
        .map(|global| (global.kind, global.values))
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
