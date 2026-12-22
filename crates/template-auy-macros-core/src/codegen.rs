//! Codegen: terceiro [`Projector`], emite tokens Rust para a API pública de `html-auy`.
//!
//! O gerador não valida regra: recebe a AST já validada e escreve `::html_auy::html! { … }`
//! mais os metadados de operação e asset. Nenhum HTML é formatado aqui.
//!
//! Cada construção é composta em um `Frame`: os filhos acumulam tokens no frame aberto e o
//! `leave_children` emite a construção inteira, com delimitadores sempre como
//! [`proc_macro2::Group`] (nunca `Punct`).

use alloc::string::ToString;
use alloc::vec;
use alloc::vec::Vec;
use core::str::FromStr;

use proc_macro2::{Delimiter, Group, Ident, Literal as PmLiteral, Span, TokenStream, TokenTree};
use quote::quote;

use crate::ast::{
    Asset, AssetPosition, Attr, AttrValue, Binding, Block, BlockKind, Component, ComponentPath,
    Element, Expr, ExprTy, Fragment, Literal, Name, Node, Operation, Prop, SpanCoord,
};
use crate::order::{dedup_assets, ordered_attrs};
use crate::parse::ExprTokens;
use crate::project::Projector;
use crate::schema::Schema;

/// Projetor de código: uma expressão `template_auy::View` com `Markup` e metadados.
#[derive(Clone, Debug)]
pub struct CodegenProjector<'a> {
    schema: &'a Schema,
    exprs: &'a [ExprTokens],
    stack: Vec<Frame>,
    pending_attrs: Vec<Attr>,
    operations: Vec<Operation>,
    assets: Vec<Asset>,
    h1_count: usize,
}

/// Construção aberta: prefixo já emitido e corpo dos filhos acumulado.
#[derive(Clone, Debug)]
struct Frame {
    kind: FrameKind,
    prefix: TokenStream,
    body: TokenStream,
    pending_exprs: Vec<TokenStream>,
}

impl Frame {
    fn flush_exprs(&mut self) {
        if self.pending_exprs.is_empty() {
            return;
        }
        let exprs = core::mem::take(&mut self.pending_exprs);
        if exprs.len() == 1 {
            if let Some(only) = exprs.first() {
                self.body.extend(only.clone());
            }
            return;
        }
        let items = exprs
            .iter()
            .map(|expr| quote! { ::html_auy::html! { (#expr) } });
        self.body
            .extend(quote! { ( ::html_auy::Markup::concat([ #(#items),* ]) ) });
    }

    fn raw(&mut self, tokens: TokenStream) {
        self.flush_exprs();
        self.body.extend(tokens);
    }

    fn expr(&mut self, tokens: TokenStream) {
        self.pending_exprs.push(tokens);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FrameKind {
    Root,
    Element { void: bool },
    If,
    Else,
    For,
    Component { has_children: bool },
    Match,
    MatchArm,
    Fragment,
}

impl<'a> CodegenProjector<'a> {
    /// Cria o projetor sobre a AST validada.
    #[must_use]
    pub fn new(schema: &'a Schema, exprs: &'a [ExprTokens]) -> Self {
        Self {
            schema,
            exprs,
            stack: vec![Frame {
                kind: FrameKind::Root,
                prefix: TokenStream::new(),
                body: TokenStream::new(),
                pending_exprs: Vec::new(),
            }],
            pending_attrs: Vec::new(),
            operations: Vec::new(),
            assets: Vec::new(),
            h1_count: 0,
        }
    }

    /// Fecha a projeção e devolve a expressão `template_auy::View`.
    #[must_use]
    pub fn finish(mut self) -> TokenStream {
        if let Some(frame) = self.stack.first_mut() {
            frame.flush_exprs();
        }
        let markup = self
            .stack
            .first()
            .map_or_else(TokenStream::new, |frame| frame.body.clone());
        let operations = self.operations.iter().map(operation_meta);
        let deduped_assets = dedup_assets(self.assets);
        let assets = deduped_assets.iter().map(asset_meta);
        let h1_count = self.h1_count;
        quote! {
            ::template_auy::View {
                markup: ::html_auy::html! { #markup },
                operations: &[ #(#operations),* ],
                assets: &[ #(#assets),* ],
                h1_count: #h1_count,
            }
        }
    }

    fn append(&mut self, tokens: TokenStream) {
        if let Some(frame) = self.stack.last_mut() {
            frame.raw(tokens);
        }
    }

    fn append_expr(&mut self, tokens: TokenStream) {
        if let Some(frame) = self.stack.last_mut() {
            frame.expr(tokens);
        }
    }

    fn push_frame(&mut self, kind: FrameKind, prefix: TokenStream) {
        self.stack.push(Frame {
            kind,
            prefix,
            body: TokenStream::new(),
            pending_exprs: Vec::new(),
        });
    }

    /// Fecha o frame aberto no corpo do pai, para que `@else` siga a construção anterior.
    fn seal_open(&mut self) {
        let Some(frame) = self.stack.last_mut() else {
            return;
        };
        if frame.prefix.is_empty() {
            return;
        }
        let prefix = core::mem::take(&mut frame.prefix);
        let body = core::mem::take(&mut frame.body);
        let body = braced(body);
        frame.body = quote! { #prefix #body };
    }

    fn expr_tokens(&self, span: SpanCoord) -> TokenStream {
        self.exprs
            .iter()
            .find(|entry| entry.span == span)
            .map_or_else(
                || compile_error_tokens("expressão ausente na AST"),
                |entry| entry.tokens.clone(),
            )
    }

    fn binding_tokens(&self, binding: &Binding) -> TokenStream {
        self.expr_tokens(binding.path().span())
    }

    /// Condição de `@if`/`@if let` e valor de `@match`, sempre verbatim.
    fn head_tokens(&self, block: &Block) -> TokenStream {
        let Some(binding) = block.bindings.first() else {
            return compile_error_tokens("cabeça de bloco ausente");
        };
        match binding {
            Binding::Optional { name, .. } => {
                let pattern = pattern_tokens(name);
                let source = self.binding_tokens(binding);
                quote! { let #pattern = #source }
            }
            _ => self.binding_tokens(binding),
        }
    }

    fn else_prefix(&self, block: &Block) -> TokenStream {
        block.bindings.first().map_or_else(
            || quote! { @else },
            |_| {
                let condition = self.head_tokens(block);
                quote! { @else if #condition }
            },
        )
    }

    fn for_head(&self, block: &Block) -> (TokenStream, TokenStream) {
        let Some(binding) = block.bindings.first() else {
            return (
                compile_error_tokens("padrão de `@for` ausente"),
                compile_error_tokens("iterável de `@for` ausente"),
            );
        };
        let pattern = if let Binding::Value { name, .. } = binding {
            pattern_tokens(name)
        } else {
            compile_error_tokens("padrão de `@for` inválido")
        };
        (pattern, self.binding_tokens(binding))
    }

    fn attr_tokens(&self, attr: &Attr) -> TokenStream {
        let name = Ident::new(&attr.name.text().replace('-', "_"), Span::mixed_site());
        match &attr.value {
            AttrValue::Literal(literal) => {
                let value = PmLiteral::string(literal.text());
                quote! { #name = #value }
            }
            AttrValue::Expr(expr) => {
                let tokens = self.expr_tokens(expr.span);
                string_literal(&tokens).map_or_else(
                    || quote! { #name = ( #tokens ) },
                    |literal| quote! { #name = #literal },
                )
            }
        }
    }
    fn prop_tokens(&self, prop: &Prop) -> TokenStream {
        let ident = Ident::new(prop.name.text(), Span::mixed_site());
        let tokens = self.expr_tokens(prop.value.span);
        quote! { #ident: #tokens }
    }

    fn props_tokens(&self, component: &Component) -> TokenStream {
        let mut props = TokenStream::new();
        for (index, prop) in component.props.iter().enumerate() {
            if index != 0 {
                props.extend(quote! { , });
            }
            props.extend(self.prop_tokens(prop));
        }
        props
    }

    fn block_frame(&mut self, block: &Block) -> (FrameKind, TokenStream) {
        match block.kind {
            BlockKind::If => {
                let condition = self.head_tokens(block);
                (FrameKind::If, quote! { @if #condition })
            }
            BlockKind::Else => {
                if let Some(Binding::Pattern { name, .. }) = block.bindings.first() {
                    let pattern = pattern_tokens(name);
                    return (FrameKind::MatchArm, quote! { #pattern => });
                }
                self.seal_open();
                let prefix = self.else_prefix(block);
                (FrameKind::Else, prefix)
            }
            BlockKind::For => {
                let (pattern, iterable) = self.for_head(block);
                (FrameKind::For, quote! { for #pattern in #iterable })
            }
            BlockKind::Match => {
                let scrutinee = self.head_tokens(block);
                (FrameKind::Match, quote! { match #scrutinee })
            }
        }
    }

    fn leave_component(&mut self, parent: &Node, has_children: bool, body: TokenStream) {
        let Node::Component(component) = parent else {
            self.append(compile_error_tokens("componente ausente na AST"));
            return;
        };
        let path = path_tokens(&component.path);
        let props = self.props_tokens(component);
        let init = if has_children {
            let children = braced(body);
            if props.is_empty() {
                braced(quote! { children: ::html_auy::html! #children })
            } else {
                braced(quote! { #props, children: ::html_auy::html! #children })
            }
        } else {
            braced(quote! { #props })
        };
        let output =
            parenthesized(quote! { <#path as ::template_auy::Component>::render(#path #init) });
        self.append_expr(output);
    }
}

/// Literal de string isolado, para que o `html!` aplique a mesma validação tipada do caminho literal.
fn string_literal(tokens: &TokenStream) -> Option<PmLiteral> {
    let mut iter = tokens.clone().into_iter();
    let TokenTree::Literal(literal) = iter.next()? else {
        return None;
    };
    if iter.next().is_some() {
        return None;
    }
    let text = literal.to_string();
    let raw = text
        .strip_prefix('r')
        .is_some_and(|rest| rest.starts_with('"') || rest.starts_with('#'));
    (text.starts_with('"') || raw).then_some(literal)
}

fn operation_meta(operation: &Operation) -> TokenStream {
    let id = operation.id.text();
    let method = operation.method.as_str();
    let partial = operation.partial.as_ref().map_or_else(
        || quote! { ::core::option::Option::None },
        |partial| {
            let text = partial.text();
            quote! { ::core::option::Option::Some(#text) }
        },
    );
    quote! { ::template_auy::OperationMeta { id: #id, method: #method, partial: #partial } }
}

fn asset_meta(asset: &Asset) -> TokenStream {
    let key = asset.key.text();
    let position = match asset.pos {
        AssetPosition::Head => quote! { ::template_auy::AssetPosition::Head },
        AssetPosition::BodyEnd => quote! { ::template_auy::AssetPosition::BodyEnd },
    };
    quote! {
        ::template_auy::AssetMeta {
            key: const {
                match ::template_auy::AssetKey::new(#key) {
                    ::core::option::Option::Some(key) => key,
                    ::core::option::Option::None => {
                        ::core::panic!("chave de asset validada na AST")
                    }
                }
            },
            position: #position,
        }
    }
}

impl Projector for CodegenProjector<'_> {
    fn enter_children(&mut self, parent: &Node) {
        let (kind, prefix) = match parent {
            Node::Element(element) => {
                let ordered = ordered_attrs(self.schema, element, &self.pending_attrs);
                let attrs = ordered
                    .iter()
                    .map(|attr| self.attr_tokens(attr))
                    .collect::<TokenStream>();
                self.append(attrs);
                self.pending_attrs.clear();
                let void = self
                    .schema
                    .element(element.name.text())
                    .is_some_and(|spec| spec.void);
                (FrameKind::Element { void }, TokenStream::new())
            }
            Node::Block(block) => self.block_frame(block),
            Node::Component(component) => (
                FrameKind::Component {
                    has_children: !component.children.is_empty(),
                },
                TokenStream::new(),
            ),
            Node::Fragment(_) => (FrameKind::Fragment, TokenStream::new()),
            _ => (FrameKind::Root, TokenStream::new()),
        };
        self.push_frame(kind, prefix);
    }

    fn leave_children(&mut self, parent: &Node) {
        let Some(mut frame) = self.stack.pop() else {
            return;
        };
        frame.flush_exprs();
        let Frame {
            kind, prefix, body, ..
        } = frame;
        match kind {
            FrameKind::Root | FrameKind::Fragment => self.append(body),
            FrameKind::Element { void: true } => self.append(quote! { ; }),
            FrameKind::Element { void: false } => self.append(braced(body)),
            FrameKind::If | FrameKind::Else => {
                let output = if prefix.is_empty() {
                    body
                } else {
                    let body = braced(body);
                    quote! { #prefix #body }
                };
                self.append(output);
            }
            FrameKind::For => {
                let body = braced(body);
                self.append(quote! { #prefix #body });
            }
            FrameKind::Match => {
                let arms = braced(body);
                self.append(parenthesized(quote! { #prefix #arms }));
            }
            FrameKind::MatchArm => {
                let body = braced(body);
                let invocation = quote! { ::html_auy::html! #body };
                let arm = braced(invocation);
                self.append(quote! { #prefix #arm , });
            }
            FrameKind::Component { has_children } => {
                self.leave_component(parent, has_children, body);
            }
        }
    }

    fn literal(&mut self, node: &Literal) {
        let text = node.text;
        self.append_expr(quote! { ( ::html_auy::Text::new(#text) ) });
    }

    fn element(&mut self, node: &Element) {
        if node.name.text() == "h1" {
            self.h1_count = self.h1_count.saturating_add(1);
        }
        let tag = Ident::new(node.name.text(), Span::mixed_site());
        self.append(quote! { #tag });
    }

    fn attr(&mut self, node: &Attr) {
        self.pending_attrs.push(node.clone());
    }

    fn expr(&mut self, node: &Expr) {
        let tokens = self.expr_tokens(node.span);
        if node.ty == ExprTy::Msg {
            self.append_expr(tokens);
        } else {
            self.append_expr(quote! { ( #tokens ) });
        }
    }

    fn block(&mut self, _node: &Block) {}

    fn component(&mut self, _node: &Component) {}

    fn fragment(&mut self, _node: &Fragment) {}

    fn operation(&mut self, node: &Operation) {
        self.operations.push(node.clone());
    }

    fn asset(&mut self, node: &Asset) {
        self.assets.push(node.clone());
    }
}

fn pattern_tokens(name: &Name) -> TokenStream {
    if name.is_empty() {
        return compile_error_tokens("padrão ausente na AST");
    }
    TokenStream::from_str(name.text())
        .unwrap_or_else(|_| compile_error_tokens("padrão inválido na AST"))
}

fn path_tokens(path: &ComponentPath) -> TokenStream {
    if path.is_empty() {
        return compile_error_tokens("caminho de componente ausente");
    }
    TokenStream::from_str(path.text())
        .unwrap_or_else(|_| compile_error_tokens("caminho de componente inválido"))
}

fn compile_error_tokens(message: &str) -> TokenStream {
    quote! { ::core::compile_error!(#message) }
}

fn group(delimiter: Delimiter, tokens: TokenStream) -> TokenStream {
    TokenStream::from(TokenTree::Group(Group::new(delimiter, tokens)))
}

fn braced(tokens: TokenStream) -> TokenStream {
    group(Delimiter::Brace, tokens)
}

fn parenthesized(tokens: TokenStream) -> TokenStream {
    group(Delimiter::Parenthesis, tokens)
}

#[cfg(test)]
mod tests;
