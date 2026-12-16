//! Um passe, três saídas: [`walk`] é a única travessia e cada [`Projector`] projeta a AST.
//!
//! [`GoldenProjector`] serializa a AST normalizada; [`DiagProjector`] registra `kind` e span na
//! ordem de travessia para diagnóstico e para o gate de determinismo. O `CodegenProjector`
//! entra em F2 e reusa o mesmo [`walk`].

use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

use crate::ast::{
    Asset, Attr, AttrValue, Binding, Block, Component, Element, Expr, ExprPath, Fragment, Literal,
    Node, NodeKind, Operation, Prop, Slot,
};

/// Conjunto fechado de `kind`s, como máscara de bits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KindSet(u16);

impl KindSet {
    /// Nenhum `kind`.
    pub const EMPTY: Self = Self(0);

    /// Todos os `kind`s de `template-ast/1`.
    pub const ALL: Self = Self(0x03ff);

    /// Conjunto com um único `kind`.
    #[must_use]
    pub const fn of(kind: NodeKind) -> Self {
        Self(kind.bit())
    }

    /// `true` quando o `kind` pertence ao conjunto.
    #[must_use]
    pub const fn contains(self, kind: NodeKind) -> bool {
        self.0 & kind.bit() != 0
    }

    /// Remove um `kind`.
    #[must_use]
    pub const fn without(self, kind: NodeKind) -> Self {
        Self(self.0 & !kind.bit())
    }

    /// União de dois conjuntos.
    #[must_use]
    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    /// `true` quando o conjunto está vazio.
    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }
}

/// Cobertura de cada saída registrada, por `kind`.
///
/// Em F0 o codegen ainda não existe: um conjunto de codegen vazio significa "não registrado,
/// não exigido". Em F2 ele passa a [`KindSet::ALL`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Projections {
    /// Cobertura do projetor de diagnóstico.
    pub diag: KindSet,
    /// Cobertura do projetor de golden.
    pub golden: KindSet,
    /// Cobertura do projetor de codegen (vazio em F0).
    pub codegen: KindSet,
}

impl Projections {
    /// Conjunto de F0: diagnóstico e golden completos.
    pub const F0: Self = Self {
        diag: KindSet::ALL,
        golden: KindSet::ALL,
        codegen: KindSet::EMPTY,
    };

    /// Todas as saídas completas.
    pub const ALL: Self = Self {
        diag: KindSet::ALL,
        golden: KindSet::ALL,
        codegen: KindSet::ALL,
    };

    /// `true` quando toda saída registrada cobre o `kind`.
    #[must_use]
    pub const fn covers(self, kind: NodeKind) -> bool {
        let base = self.diag.contains(kind) && self.golden.contains(kind);
        let codegen = self.codegen.is_empty() || self.codegen.contains(kind);
        base && codegen
    }
}

mod sealed {
    /// Impede implementação de [`super::Projector`] fora do crate.
    pub trait Sealed {}
}

/// Projetor de uma saída da AST.
///
/// Selado: só o núcleo implementa. Um `kind` novo exige método novo, e o compilador cobra cada
/// implementação.
pub trait Projector: sealed::Sealed {
    /// Antes do `kind` e dos filhos.
    fn enter(&mut self, _node: &Node) {}

    /// Depois dos filhos.
    fn leave(&mut self, _node: &Node) {}

    /// Ao abrir a lista de filhos (ou atributos) de um nó.
    fn enter_children(&mut self, _parent: &Node) {}

    /// Ao fechar a lista de filhos (ou atributos) de um nó.
    fn leave_children(&mut self, _parent: &Node) {}

    /// Projeta um literal.
    fn literal(&mut self, node: &Literal);

    /// Projeta um elemento.
    fn element(&mut self, node: &Element);

    /// Projeta um atributo.
    fn attr(&mut self, node: &Attr);

    /// Projeta uma interpolação.
    fn expr(&mut self, node: &Expr);

    /// Projeta um bloco.
    fn block(&mut self, node: &Block);

    /// Projeta um componente.
    fn component(&mut self, node: &Component);

    /// Projeta um slot.
    fn slot(&mut self, node: &Slot);

    /// Projeta um fragmento.
    fn fragment(&mut self, node: &Fragment);

    /// Projeta uma operação.
    fn operation(&mut self, node: &Operation);

    /// Projeta um asset.
    fn asset(&mut self, node: &Asset);
}

/// Percorre a AST uma única vez em pré-ordem, entregando cada nó ao projetor.
///
/// Atributos são visitados após o elemento e antes dos filhos; listas preservam a ordem da AST.
pub fn walk(node: &Node, projector: &mut impl Projector) {
    projector.enter(node);
    match node {
        Node::Literal(item) => projector.literal(item),
        Node::Element(item) => {
            projector.element(item);
            for attr in &item.attrs {
                projector.attr(attr);
            }
            projector.enter_children(node);
            for child in &item.children {
                walk(child, projector);
            }
            projector.leave_children(node);
        }
        Node::Attr(item) => projector.attr(item),
        Node::Expr(item) => projector.expr(item),
        Node::Block(item) => {
            projector.block(item);
            projector.enter_children(node);
            for child in &item.body {
                walk(child, projector);
            }
            projector.leave_children(node);
        }
        Node::Component(item) => {
            projector.component(item);
            projector.enter_children(node);
            for child in &item.children {
                walk(child, projector);
            }
            projector.leave_children(node);
        }
        Node::Slot(item) => {
            projector.slot(item);
            projector.enter_children(node);
            for child in &item.children {
                walk(child, projector);
            }
            projector.leave_children(node);
        }
        Node::Fragment(item) => {
            projector.fragment(item);
            projector.enter_children(node);
            for child in &item.children {
                walk(child, projector);
            }
            projector.leave_children(node);
        }
        Node::Operation(item) => projector.operation(item),
        Node::Asset(item) => projector.asset(item),
    }
    projector.leave(node);
}

impl sealed::Sealed for GoldenProjector {}

/// Serializa a AST normalizada em texto canônico, byte a byte.
///
/// A primeira linha é o rótulo do schema (`template-ast/1`).
#[derive(Clone, Debug)]
pub struct GoldenProjector {
    out: String,
    depth: usize,
}

impl GoldenProjector {
    /// Cria o projetor com o cabeçalho do schema.
    #[must_use]
    pub fn new() -> Self {
        let mut out = String::new();
        out.push_str("template-ast/1\n");
        Self { out, depth: 0 }
    }

    /// Texto produzido até agora.
    #[must_use]
    pub fn output(&self) -> &str {
        &self.out
    }

    /// Consome o projetor e devolve o texto.
    #[must_use]
    pub fn into_output(self) -> String {
        self.out
    }

    fn write(&mut self, args: fmt::Arguments<'_>) {
        // Escrever em `String` nunca falha; o `Result` é descartado sem `unwrap`.
        fmt::write(&mut self.out, args).unwrap_or_default();
    }

    fn indent(&mut self) {
        for _ in 0..self.depth {
            self.out.push_str("  ");
        }
    }

    fn line(&mut self, args: fmt::Arguments<'_>) {
        self.indent();
        self.write(args);
        self.out.push('\n');
    }

    fn end_span(&mut self, span: crate::ast::SpanCoord) {
        self.write(format_args!(" @{}:{}\n", span.line(), span.column()));
    }

    fn push_escaped(&mut self, text: &str) {
        for ch in text.chars() {
            match ch {
                '"' => self.out.push_str("\\\""),
                '\\' => self.out.push_str("\\\\"),
                '\n' => self.out.push_str("\\n"),
                '\t' => self.out.push_str("\\t"),
                '\r' => self.out.push_str("\\r"),
                other => self.out.push(other),
            }
        }
    }

    fn write_path(&mut self, path: &ExprPath) {
        for (index, segment) in path.segments().iter().enumerate() {
            if index != 0 {
                self.out.push_str("::");
            }
            self.out.push_str(segment);
        }
        if path.is_call() {
            self.out.push_str("()");
        }
    }

    fn write_bindings(&mut self, bindings: &[Binding]) {
        self.out.push('[');
        for (index, binding) in bindings.iter().enumerate() {
            if index != 0 {
                self.out.push_str(", ");
            }
            match binding {
                Binding::Value { name, source } => {
                    self.out.push_str("value ");
                    self.out.push_str(name.text());
                    self.out.push('=');
                    self.write_path(source);
                }
                Binding::Pattern { name, source } => {
                    self.out.push_str("pattern ");
                    self.out.push_str(name.text());
                    self.out.push('=');
                    self.write_path(source);
                }
                Binding::Optional { name, source } => {
                    self.out.push_str("optional ");
                    self.out.push_str(name.text());
                    self.out.push('=');
                    self.write_path(source);
                }
                Binding::Condition(path) => {
                    self.out.push_str("condition=");
                    self.write_path(path);
                }
                Binding::Scrutinee(path) => {
                    self.out.push_str("scrutinee=");
                    self.write_path(path);
                }
            }
        }
        self.out.push(']');
    }

    fn write_props(&mut self, props: &[Prop]) {
        self.out.push('[');
        for (index, prop) in props.iter().enumerate() {
            if index != 0 {
                self.out.push_str(", ");
            }
            match prop {
                Prop::Named { name, value } => {
                    self.out.push_str(name.text());
                    self.out.push_str(": ");
                    self.out.push_str(value.ty.as_str());
                }
                Prop::Shorthand(name) => self.out.push_str(name.text()),
            }
        }
        self.out.push(']');
    }
}

impl Default for GoldenProjector {
    fn default() -> Self {
        Self::new()
    }
}

impl Projector for GoldenProjector {
    fn enter_children(&mut self, _parent: &Node) {
        self.depth = self.depth.saturating_add(1);
    }

    fn leave_children(&mut self, _parent: &Node) {
        self.depth = self.depth.saturating_sub(1);
    }

    fn literal(&mut self, node: &Literal) {
        self.indent();
        self.out.push_str("literal \"");
        self.push_escaped(node.text);
        self.out.push_str("\"\n");
    }

    fn element(&mut self, node: &Element) {
        self.indent();
        self.write(format_args!("element {}", node.name.text()));
        self.end_span(node.name.span());
    }

    fn attr(&mut self, node: &Attr) {
        let span = node.span;
        let depth = self.depth;
        self.depth = self.depth.saturating_add(1);
        self.indent();
        self.depth = depth;
        self.write(format_args!("attr {} = ", node.name.text()));
        match &node.value {
            AttrValue::Literal(text) => {
                self.out.push('"');
                self.out.push_str(text.text());
                self.out.push('"');
            }
            AttrValue::Expr(expr) => {
                self.write(format_args!(
                    "expr({}, {})",
                    expr.ty.as_str(),
                    expr.pos.as_str()
                ));
            }
        }
        self.end_span(span);
    }

    fn expr(&mut self, node: &Expr) {
        let span = node.span;
        self.indent();
        self.write(format_args!(
            "expr {} {}",
            node.ty.as_str(),
            node.pos.as_str()
        ));
        self.end_span(span);
    }

    fn block(&mut self, node: &Block) {
        let span = node.span;
        self.indent();
        self.write(format_args!("block {} ", node.kind.as_str()));
        self.write_bindings(&node.bindings);
        self.end_span(span);
    }

    fn component(&mut self, node: &Component) {
        let span = node.span;
        self.indent();
        self.write(format_args!("component {} props=", node.path.text()));
        self.write_props(&node.props);
        self.end_span(span);
    }

    fn slot(&mut self, node: &Slot) {
        self.indent();
        self.write(format_args!("slot {}", node.name.text()));
        self.end_span(node.span);
    }

    fn fragment(&mut self, _node: &Fragment) {
        self.line(format_args!("fragment"));
    }

    fn operation(&mut self, node: &Operation) {
        let span = node.span;
        self.indent();
        self.write(format_args!(
            "operation {} {} partial=",
            node.id.text(),
            node.method.as_str()
        ));
        match &node.partial {
            Some(partial) => self.out.push_str(partial.text()),
            None => self.out.push_str("none"),
        }
        self.end_span(span);
    }

    fn asset(&mut self, node: &Asset) {
        let span = node.span;
        self.indent();
        self.write(format_args!(
            "asset {} {}",
            node.key.text(),
            node.pos.as_str()
        ));
        self.end_span(span);
    }
}

impl sealed::Sealed for DiagProjector {}

/// Entrada de diagnóstico: `kind` visitado e span, quando existe.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DiagEntry {
    kind: NodeKind,
    span: Option<crate::ast::SpanCoord>,
}

impl DiagEntry {
    const fn new(kind: NodeKind, span: Option<crate::ast::SpanCoord>) -> Self {
        Self { kind, span }
    }

    /// `kind` visitado.
    #[must_use]
    pub const fn kind(self) -> NodeKind {
        self.kind
    }

    /// Span do nó, quando o contrato declara um.
    #[must_use]
    pub const fn span(self) -> Option<crate::ast::SpanCoord> {
        self.span
    }
}

/// Registra a sequência de nós visitados, com span, na ordem da AST.
#[derive(Clone, Debug, Default)]
pub struct DiagProjector {
    entries: Vec<DiagEntry>,
}

impl DiagProjector {
    /// Cria o projetor vazio.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    /// Entradas na ordem de travessia.
    #[must_use]
    pub fn entries(&self) -> &[DiagEntry] {
        &self.entries
    }

    /// `kind`s na ordem de travessia.
    pub fn kinds(&self) -> impl Iterator<Item = NodeKind> + '_ {
        self.entries.iter().map(|entry| entry.kind)
    }
}

impl Projector for DiagProjector {
    fn literal(&mut self, _node: &Literal) {
        self.entries.push(DiagEntry::new(NodeKind::Literal, None));
    }

    fn element(&mut self, node: &Element) {
        self.entries
            .push(DiagEntry::new(NodeKind::Element, Some(node.name.span())));
    }

    fn attr(&mut self, node: &Attr) {
        self.entries
            .push(DiagEntry::new(NodeKind::Attr, Some(node.span)));
    }

    fn expr(&mut self, node: &Expr) {
        self.entries
            .push(DiagEntry::new(NodeKind::Expr, Some(node.span)));
    }

    fn block(&mut self, node: &Block) {
        self.entries
            .push(DiagEntry::new(NodeKind::Block, Some(node.span)));
    }

    fn component(&mut self, node: &Component) {
        self.entries
            .push(DiagEntry::new(NodeKind::Component, Some(node.span)));
    }

    fn slot(&mut self, node: &Slot) {
        self.entries
            .push(DiagEntry::new(NodeKind::Slot, Some(node.span)));
    }

    fn fragment(&mut self, _node: &Fragment) {
        self.entries.push(DiagEntry::new(NodeKind::Fragment, None));
    }

    fn operation(&mut self, node: &Operation) {
        self.entries
            .push(DiagEntry::new(NodeKind::Operation, Some(node.span)));
    }

    fn asset(&mut self, node: &Asset) {
        self.entries
            .push(DiagEntry::new(NodeKind::Asset, Some(node.span)));
    }
}

impl sealed::Sealed for crate::codegen::CodegenProjector<'_> {}
