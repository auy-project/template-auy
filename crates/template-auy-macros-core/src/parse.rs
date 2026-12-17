//! Parser puro: `proc_macro2::TokenStream` → `template-ast/1` + tabela de spans.
//!
//! Sem `syn`: o parser copia tokens e reconhece a gramática congelada da view. Cada token
//! consumido é registrado em [`SpanTable`], de modo que a ponte devolve o `proc_macro2::Span`
//! original do autor em cada diagnóstico.

use alloc::borrow::Cow;
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;

use proc_macro2::{Delimiter, Ident, Span, TokenStream, TokenTree};

use crate::ast::{
    Asset, AssetKey, AssetPosition, Attr, AttrName, AttrValue, Binding, Block, BlockKind,
    Component, ComponentPath, ComponentShape, Element, EnumLiteral, Expr, ExprPath, ExprTy,
    Fragment, Method, Name, Node, Operation, OperationId, PartialId, Position, Prop, SpanCoord,
};
use crate::diag::{DiagCode, TemplateDiag};
use crate::schema::Schema;

/// Comando que reproduz as falhas do parser.
pub const REPRODUCE: &str = "cargo test -p template-auy-macros-core --test parser";

/// Máximo de diagnósticos acumulados por template.
pub const MAX_DIAGS: usize = 8;

/// Tokens de uma expressão, indexados pelo span lógico do primeiro token.
#[derive(Clone, Debug)]
pub struct ExprTokens {
    /// Coordenada do primeiro token.
    pub span: SpanCoord,
    /// Tokens verbatim da expressão.
    pub tokens: TokenStream,
}

/// Tabela lógica de spans: `SpanCoord` do autor → `Span` do token.
#[derive(Clone, Debug, Default)]
pub struct SpanTable {
    entries: Vec<(SpanCoord, Span)>,
}

impl SpanTable {
    /// O span do token na coordenada, quando registrado.
    #[must_use]
    pub fn get(&self, coord: SpanCoord) -> Option<Span> {
        self.entries
            .iter()
            .find(|(candidate, _)| *candidate == coord)
            .map(|(_, span)| *span)
    }

    fn insert(&mut self, span: Span) -> SpanCoord {
        let start = span.start();
        let line = u32::try_from(start.line).unwrap_or(u32::MAX);
        // `proc_macro2::LineColumn` é 0-based em colunas; `SpanCoord` é 1-based.
        let column = u32::try_from(start.column)
            .unwrap_or(u32::MAX)
            .saturating_add(1);
        let mut coord = if line >= 1 {
            SpanCoord::new(line, column)
        } else {
            SpanCoord::new(0, u32::try_from(self.entries.len()).unwrap_or(u32::MAX))
        };
        while self
            .entries
            .iter()
            .any(|(candidate, _)| *candidate == coord)
        {
            coord = SpanCoord::new(coord.line(), coord.column().saturating_add(1));
        }
        self.entries.push((coord, span));
        coord
    }
}

/// Resultado do parser: AST, expressões verbatim e spans.
#[derive(Clone, Debug)]
pub struct Program {
    /// Raiz `fragment` na ordem do autor.
    pub ast: Node,
    /// Expressões preservadas para o codegen.
    pub exprs: Vec<ExprTokens>,
    /// Spans originais de cada coordenada.
    pub spans: SpanTable,
}

impl Program {
    /// Tokens da expressão que começa na coordenada.
    #[must_use]
    pub fn tokens(&self, span: SpanCoord) -> Option<&TokenStream> {
        self.exprs
            .iter()
            .find(|entry| entry.span == span)
            .map(|entry| &entry.tokens)
    }
}

/// Converte tokens em AST; erros acumulam até [`MAX_DIAGS`].
///
/// # Errors
///
/// Devolve os diagnósticos do template e a tabela de spans quando a entrada não parseia.
pub fn parse(
    tokens: TokenStream,
    schema: &Schema,
) -> Result<Program, (Vec<TemplateDiag>, SpanTable)> {
    let mut parser = Parser {
        schema,
        spans: SpanTable::default(),
        exprs: Vec::new(),
        diags: Vec::new(),
    };
    let mut cursor = Cursor::new(tokens);
    let children = parser.parse_items(&mut cursor, 0);
    if parser.diags.is_empty() {
        Ok(Program {
            ast: Node::Fragment(Fragment { children }),
            exprs: parser.exprs,
            spans: parser.spans,
        })
    } else {
        Err((parser.diags, parser.spans))
    }
}

struct Cursor {
    tokens: Vec<TokenTree>,
    index: usize,
}

impl Cursor {
    fn new(tokens: TokenStream) -> Self {
        Self {
            tokens: tokens.into_iter().collect(),
            index: 0,
        }
    }

    fn peek(&self) -> Option<&TokenTree> {
        self.tokens.get(self.index)
    }

    fn peek_at(&self, offset: usize) -> Option<&TokenTree> {
        self.tokens.get(self.index.saturating_add(offset))
    }

    fn bump(&mut self) -> Option<TokenTree> {
        let token = self.tokens.get(self.index).cloned();
        if token.is_some() {
            self.index = self.index.saturating_add(1);
        }
        token
    }

    fn is_empty(&self) -> bool {
        self.peek().is_none()
    }
}

struct Parser<'a> {
    schema: &'a Schema,
    spans: SpanTable,
    exprs: Vec<ExprTokens>,
    diags: Vec<TemplateDiag>,
}

impl Parser<'_> {
    fn coord(&mut self, span: Span) -> SpanCoord {
        self.spans.insert(span)
    }

    fn error(&mut self, span: SpanCoord, message: &'static str, hint: &'static str) {
        if self.diags.len() < MAX_DIAGS {
            self.diags.push(
                TemplateDiag::node(DiagCode::TemplateParse, message, span, REPRODUCE)
                    .with_hint(hint),
            );
        }
    }

    fn record(&mut self, span: SpanCoord, tokens: TokenStream) {
        self.exprs.push(ExprTokens { span, tokens });
    }

    fn parse_items(&mut self, cursor: &mut Cursor, depth: usize) -> Vec<Node> {
        let mut items = Vec::new();
        while !cursor.is_empty() {
            let before = cursor.index;
            if let Some(node) = self.parse_item(cursor, depth) {
                items.push(node);
            }
            if cursor.index == before {
                cursor.bump();
            }
        }
        items
    }

    fn parse_item(&mut self, cursor: &mut Cursor, depth: usize) -> Option<Node> {
        match cursor.peek()? {
            TokenTree::Punct(punct) if punct.as_char() == '@' => {
                let span = punct.span();
                cursor.bump();
                self.parse_directive(cursor, span, depth)
            }
            TokenTree::Ident(ident) if ident == "Partial" => {
                let span = ident.span();
                Some(self.parse_partial(cursor, span))
            }
            TokenTree::Ident(ident) => {
                let text = ident.to_string();
                if self.schema.element(&text).is_some() {
                    self.parse_element(cursor, depth)
                } else if starts_component(cursor) {
                    self.parse_component(cursor, depth)
                } else if starts_element_body(cursor) {
                    self.parse_element(cursor, depth)
                } else {
                    self.parse_text(cursor)
                }
            }
            _ => self.parse_text(cursor),
        }
    }

    fn parse_element(&mut self, cursor: &mut Cursor, depth: usize) -> Option<Node> {
        let TokenTree::Ident(ident) = cursor.bump()? else {
            return None;
        };
        let span = self.coord(ident.span());
        let name = Name::owned(ident.to_string(), span);
        let spec = self.schema.element(name.text());
        let mut attrs = Vec::new();
        while let Some(TokenTree::Ident(attr_ident)) = cursor.peek() {
            let attr_ident = attr_ident.clone();
            cursor.bump();
            attrs.push(self.parse_attr(cursor, &attr_ident, spec));
        }
        let children = match cursor.peek() {
            Some(TokenTree::Group(group)) if group.delimiter() == Delimiter::Brace => {
                let group = cursor.bump()?;
                if let TokenTree::Group(group) = group {
                    let mut inner = Cursor::new(group.stream());
                    self.parse_items(&mut inner, depth.saturating_add(1))
                } else {
                    Vec::new()
                }
            }
            Some(TokenTree::Punct(punct)) if punct.as_char() == ';' => {
                cursor.bump();
                Vec::new()
            }
            _ => {
                self.error(
                    span,
                    "Elemento sem corpo.",
                    "Use `{ … }` ou `;` para elemento void.",
                );
                Vec::new()
            }
        };
        Some(Node::Element(Element {
            name,
            attrs,
            children,
        }))
    }

    fn parse_attr(
        &mut self,
        cursor: &mut Cursor,
        ident: &Ident,
        spec: Option<&'static crate::schema::ElementSpec>,
    ) -> Attr {
        let span = self.coord(ident.span());
        let name = AttrName::owned(ident.to_string().replace('_', "-"));
        let position = spec
            .and_then(|spec| self.schema.attr(spec, name.text()))
            .map_or(Position::Attr, |attr| attr.position);
        let Some(TokenTree::Punct(punct)) = cursor.peek() else {
            self.error(span, "Atributo sem valor.", "Use `nome=(expr)`.");
            return Attr {
                name,
                value: AttrValue::Literal(EnumLiteral::new("")),
                span,
            };
        };
        if punct.as_char() != '=' {
            self.error(span, "Atributo sem valor.", "Use `nome=(expr)`.");
            return Attr {
                name,
                value: AttrValue::Literal(EnumLiteral::new("")),
                span,
            };
        }
        cursor.bump();
        let value = match cursor.bump() {
            Some(TokenTree::Group(group)) if group.delimiter() == Delimiter::Parenthesis => {
                let tokens = group.stream();
                let first = tokens
                    .clone()
                    .into_iter()
                    .next()
                    .map_or_else(|| group.span(), |token| token.span());
                let coord = self.coord(first);
                let ty = infer_ty(&tokens, position);
                self.record(coord, tokens);
                AttrValue::Expr(Expr {
                    ty,
                    pos: position,
                    span: coord,
                })
            }
            Some(TokenTree::Literal(literal)) => {
                let coord = self.coord(literal.span());
                if is_enum_attr(spec, self.schema, name.text()) {
                    AttrValue::Literal(EnumLiteral::owned(unquote_literal(&literal.to_string())))
                } else {
                    let tokens = TokenStream::from(TokenTree::Literal(literal));
                    self.record(coord, tokens);
                    AttrValue::Expr(Expr {
                        ty: infer_ty(&TokenStream::new(), position),
                        pos: position,
                        span: coord,
                    })
                }
            }
            _ => {
                self.error(
                    span,
                    "Valor de atributo inválido.",
                    "Use `nome=(expr)` ou `nome=\"literal\"`.",
                );
                AttrValue::Literal(EnumLiteral::new(""))
            }
        };
        Attr { name, value, span }
    }

    fn parse_text(&mut self, cursor: &mut Cursor) -> Option<Node> {
        let start = cursor.peek()?.span();
        let tokens = scan_expr(cursor)?;
        let coord = self.coord(start);
        let ty = infer_ty(&tokens, Position::Text);
        self.record(coord, tokens);
        Some(Node::Expr(Expr {
            ty,
            pos: Position::Text,
            span: coord,
        }))
    }

    fn parse_component(&mut self, cursor: &mut Cursor, depth: usize) -> Option<Node> {
        let TokenTree::Ident(first) = cursor.bump()? else {
            return None;
        };
        let component_span = first.span();
        let span = self.coord(component_span);
        let mut path = first.to_string();
        while matches!(cursor.peek(), Some(TokenTree::Punct(punct)) if punct.as_char() == ':')
            && matches!(cursor.peek_at(1), Some(TokenTree::Punct(punct)) if punct.as_char() == ':')
        {
            cursor.bump();
            cursor.bump();
            if let Some(TokenTree::Ident(segment)) = cursor.bump() {
                path.push_str("::");
                path.push_str(&segment.to_string());
            }
        }

        // Forma explícita: `Card props(name: value, …) { filhos }`.
        let has_props = matches!(cursor.peek(), Some(TokenTree::Ident(ident)) if ident == "props")
            && matches!(
                cursor.peek_at(1),
                Some(TokenTree::Group(group)) if group.delimiter() == Delimiter::Parenthesis
            );
        let (shape, props) = if has_props {
            cursor.bump();
            let Some(TokenTree::Group(group)) = cursor.bump() else {
                return None;
            };
            let props = self.parse_props(group.stream());
            (ComponentShape::Props, props)
        } else {
            (ComponentShape::Bare, Vec::new())
        };

        let children = match cursor.peek() {
            Some(TokenTree::Group(group)) if group.delimiter() == Delimiter::Brace => {
                let Some(TokenTree::Group(body)) = cursor.bump() else {
                    return None;
                };
                let mut inner = Cursor::new(body.stream());
                self.parse_items(&mut inner, depth.saturating_add(1))
            }
            _ if shape == ComponentShape::Props => Vec::new(),
            _ => {
                self.error(
                    span,
                    "Componente sem bloco de filhos.",
                    "Escreva `Card { … }` ou `Card props(...)` com filhos opcionais.",
                );
                Vec::new()
            }
        };
        Some(Node::Component(Component {
            path: ComponentPath::owned(path),
            shape,
            props,
            children,
            span,
        }))
    }

    /// Parseia `nome: valor` dentro de `props(...)`; nunca infere props de um bloco.
    fn parse_props(&mut self, tokens: TokenStream) -> Vec<Prop> {
        let mut props = Vec::new();
        let mut cursor = Cursor::new(tokens);
        while !cursor.is_empty() {
            let before = cursor.index;
            let Some(TokenTree::Ident(ident)) = cursor.bump() else {
                let fallback = cursor.peek().map_or_else(Span::call_site, TokenTree::span);
                let coord = self.coord(fallback);
                self.error(coord, "Prop sem nome.", "Cada prop deve ser `nome: valor`.");
                if cursor.index == before {
                    cursor.bump();
                }
                continue;
            };
            let name_span = self.coord(ident.span());
            let name = Name::owned(ident.to_string(), name_span);
            if !matches!(cursor.peek(), Some(TokenTree::Punct(punct)) if punct.as_char() == ':') {
                self.error(
                    name_span,
                    "Prop sem valor.",
                    "Escreva `nome: valor`; abreviatura não é suportada.",
                );
                if cursor.index == before {
                    cursor.bump();
                }
                continue;
            }
            cursor.bump();
            let Some(value_tokens) = scan_expr(&mut cursor) else {
                self.error(
                    name_span,
                    "Prop sem valor.",
                    "Forneça uma expressão Rust tipada após `:`.",
                );
                continue;
            };
            let first = value_tokens
                .clone()
                .into_iter()
                .next()
                .map_or_else(|| ident.span(), |token| token.span());
            let coord = self.coord(first);
            self.record(coord, value_tokens.clone());
            props.push(Prop {
                name,
                value: Expr {
                    ty: infer_ty(&value_tokens, Position::Attr),
                    pos: Position::Attr,
                    span: coord,
                },
            });
            if matches!(cursor.peek(), Some(TokenTree::Punct(punct)) if punct.as_char() == ',') {
                cursor.bump();
            } else if !cursor.is_empty() {
                let coord = self.coord(cursor.peek().map_or(first, TokenTree::span));
                self.error(
                    coord,
                    "Props separadas por vírgula.",
                    "Escreva `props(a: x, b: y)`.",
                );
            }
        }
        props.sort_by(|left, right| left.name.text().cmp(right.name.text()));
        props
    }

    fn take_body(&mut self, cursor: &mut Cursor, span: SpanCoord) -> Vec<Node> {
        match cursor.bump() {
            Some(TokenTree::Group(group)) if group.delimiter() == Delimiter::Brace => {
                let mut inner = Cursor::new(group.stream());
                self.parse_items(&mut inner, 0)
            }
            _ => {
                self.error(span, "Corpo ausente.", "Use `{ … }`.");
                Vec::new()
            }
        }
    }

    fn parse_partial(&mut self, cursor: &mut Cursor, span: Span) -> Node {
        cursor.bump();
        let coord = self.coord(span);
        let mut id = OperationId::new("");
        if let Some(TokenTree::Group(group)) = cursor.bump()
            && group.delimiter() == Delimiter::Parenthesis
        {
            let mut inner = Cursor::new(group.stream());
            if let Some(tokens) = scan_expr(&mut inner) {
                id = OperationId::owned(tokens.to_string());
            }
        }
        let body = self.take_body(cursor, coord);
        let partial = if id.is_empty() {
            None
        } else {
            Some(PartialId::owned(id.text().to_string()))
        };
        let operation = Node::Operation(Operation {
            id,
            method: Method::Get,
            partial,
            span: coord,
        });
        if body.is_empty() {
            operation
        } else {
            let mut children = vec![operation];
            children.extend(body);
            Node::Fragment(Fragment { children })
        }
    }

    fn parse_asset(&mut self, cursor: &mut Cursor, coord: SpanCoord) -> Option<Node> {
        let Some(TokenTree::Group(group)) = cursor.bump() else {
            self.error(
                coord,
                "`@asset` sem argumentos.",
                "Use `@asset(\"chave\", head);`.",
            );
            return None;
        };
        if group.delimiter() != Delimiter::Parenthesis {
            self.error(
                coord,
                "`@asset` exige parênteses.",
                "Use `@asset(\"chave\", head);`.",
            );
            return None;
        }
        let mut inner = Cursor::new(group.stream());
        let key = match inner.bump() {
            Some(TokenTree::Literal(literal)) => {
                AssetKey::owned(unquote_literal(&literal.to_string()))
            }
            _ => {
                self.error(
                    coord,
                    "`@asset` sem chave literal.",
                    "Use `@asset(\"chave\", head);`.",
                );
                return None;
            }
        };
        if !matches!(inner.bump(), Some(TokenTree::Punct(punct)) if punct.as_char() == ',') {
            self.error(
                coord,
                "`@asset` sem vírgula entre chave e posição.",
                "Use `@asset(\"chave\", head);`.",
            );
            return None;
        }
        let position = match inner.bump() {
            Some(TokenTree::Ident(ident)) => match asset_position(&ident.to_string()) {
                Some(position) => position,
                None => {
                    self.error(
                        coord,
                        "Posição de asset desconhecida.",
                        "Use `head` ou `body_end`.",
                    );
                    return None;
                }
            },
            _ => {
                self.error(
                    coord,
                    "`@asset` sem posição.",
                    "Use `@asset(\"chave\", head);`.",
                );
                return None;
            }
        };
        if inner.bump().is_some() {
            self.error(
                coord,
                "`@asset` aceita exatamente dois argumentos.",
                "Use `@asset(\"chave\", head);`.",
            );
            return None;
        }
        if matches!(cursor.peek(), Some(TokenTree::Punct(punct)) if punct.as_char() == ';') {
            cursor.bump();
        } else {
            self.error(coord, "`@asset` sem terminador.", "Termine com `;`.");
            return None;
        }
        Some(Node::Asset(Asset {
            key,
            pos: position,
            span: coord,
        }))
    }

    fn parse_directive(&mut self, cursor: &mut Cursor, span: Span, depth: usize) -> Option<Node> {
        let coord = self.coord(span);
        let Some(TokenTree::Ident(ident)) = cursor.bump() else {
            self.error(
                coord,
                "Diretiva sem nome.",
                "Use `@if`, `@for` ou `@match`.",
            );
            return None;
        };
        match ident.to_string().as_str() {
            "if" => self.parse_if(cursor, coord, depth),
            "for" => self.parse_for(cursor, coord, depth),
            "match" => self.parse_match(cursor, coord, depth),
            "asset" => self.parse_asset(cursor, coord),
            "else" => {
                self.error(
                    coord,
                    "`@else` sem `@if`.",
                    "Coloque `@else` após um `@if`.",
                );
                None
            }
            _ => {
                self.error(
                    coord,
                    "Diretiva desconhecida.",
                    "Use `@if`, `@for`, `@match` ou `@asset`.",
                );
                None
            }
        }
    }

    fn parse_if(&mut self, cursor: &mut Cursor, coord: SpanCoord, depth: usize) -> Option<Node> {
        let condition = Self::take_head(cursor);
        if condition.is_empty() {
            self.error(coord, "`@if` sem condição.", "Use `@if cond { … }`.");
            return None;
        }
        let body_group = match cursor.bump() {
            Some(TokenTree::Group(group)) if group.delimiter() == Delimiter::Brace => group,
            _ => {
                self.error(coord, "`@if` sem corpo.", "Use `@if cond { … }`.");
                return None;
            }
        };
        let bindings = vec![self.condition_binding(&condition, coord)];
        let mut body = {
            let mut inner = Cursor::new(body_group.stream());
            self.parse_items(&mut inner, depth.saturating_add(1))
        };
        if let Some(else_block) = self.parse_else(cursor, depth) {
            body.push(else_block);
        }
        Some(Node::Block(Block {
            kind: BlockKind::If,
            bindings,
            body,
            span: coord,
        }))
    }

    fn parse_else(&mut self, cursor: &mut Cursor, depth: usize) -> Option<Node> {
        if !matches!(cursor.peek(), Some(TokenTree::Punct(punct)) if punct.as_char() == '@') {
            return None;
        }
        if !matches!(cursor.peek_at(1), Some(TokenTree::Ident(ident)) if ident == "else") {
            return None;
        }
        let at = cursor.peek()?.span();
        cursor.bump();
        cursor.bump();
        let coord = self.coord(at);
        let bindings = if matches!(cursor.peek(), Some(TokenTree::Ident(ident)) if ident == "if") {
            cursor.bump();
            let condition = Self::take_head(cursor);
            vec![self.condition_binding(&condition, coord)]
        } else {
            Vec::new()
        };
        let body_group = match cursor.bump() {
            Some(TokenTree::Group(group)) if group.delimiter() == Delimiter::Brace => group,
            _ => {
                self.error(coord, "`@else` sem corpo.", "Use `@else { … }`.");
                return None;
            }
        };
        let mut body = {
            let mut inner = Cursor::new(body_group.stream());
            self.parse_items(&mut inner, depth.saturating_add(1))
        };
        if let Some(next) = self.parse_else(cursor, depth) {
            body.push(next);
        }
        Some(Node::Block(Block {
            kind: BlockKind::Else,
            bindings,
            body,
            span: coord,
        }))
    }

    fn parse_for(&mut self, cursor: &mut Cursor, coord: SpanCoord, _depth: usize) -> Option<Node> {
        let head = Self::take_head(cursor);
        let mut pattern = TokenStream::new();
        let mut source = TokenStream::new();
        let mut after_in = false;
        for token in head {
            if !after_in && matches!(&token, TokenTree::Ident(ident) if ident == "in") {
                after_in = true;
                continue;
            }
            if after_in {
                source.extend([token]);
            } else {
                pattern.extend([token]);
            }
        }
        if !after_in {
            self.error(coord, "`@for` sem `in`.", "Use `@for item in items { … }`.");
            return None;
        }
        let span = self.coord(first_span(source.clone()).unwrap_or_else(|| cursor_span(cursor)));
        let path = expr_path(&source, span);
        self.record(span, source);
        let body = self.take_body(cursor, coord);
        Some(Node::Block(Block {
            kind: BlockKind::For,
            bindings: vec![Binding::Value {
                name: Name::owned(pattern.to_string(), coord),
                source: path,
            }],
            body,
            span: coord,
        }))
    }

    fn parse_match(&mut self, cursor: &mut Cursor, coord: SpanCoord, depth: usize) -> Option<Node> {
        let head = Self::take_head(cursor);
        let span = self.coord(first_span(head.clone()).unwrap_or_else(|| cursor_span(cursor)));
        let path = expr_path(&head, span);
        self.record(span, head);
        let group = match cursor.bump() {
            Some(TokenTree::Group(group)) if group.delimiter() == Delimiter::Brace => group,
            _ => {
                self.error(coord, "`@match` sem corpo.", "Use `@match valor { … }`.");
                return None;
            }
        };
        let mut arms = Cursor::new(group.stream());
        let mut body = Vec::new();
        while !arms.is_empty() {
            let arm_start = arms.peek().map(TokenTree::span);
            let mut pattern = TokenStream::new();
            while let Some(token) = arms.peek() {
                if matches!(token, TokenTree::Punct(punct) if punct.as_char() == '=') {
                    break;
                }
                if let Some(token) = arms.bump() {
                    pattern.extend([token]);
                }
            }
            if !matches!(arms.peek(), Some(TokenTree::Punct(punct)) if punct.as_char() == '=') {
                arms.bump();
                continue;
            }
            arms.bump();
            if matches!(arms.peek(), Some(TokenTree::Punct(punct)) if punct.as_char() == '>') {
                arms.bump();
            }
            let arm_body = match arms.bump() {
                Some(TokenTree::Group(group)) if group.delimiter() == Delimiter::Brace => group,
                _ => continue,
            };
            let arm_span = self.coord(arm_start.unwrap_or_else(|| cursor_span(&arms)));
            let mut inner = Cursor::new(arm_body.stream());
            let items = self.parse_items(&mut inner, depth.saturating_add(1));
            body.push(Node::Block(Block {
                kind: BlockKind::Else,
                bindings: vec![Binding::Pattern {
                    name: Name::owned(pattern.to_string(), arm_span),
                    source: path.clone(),
                }],
                body: items,
                span: arm_span,
            }));
        }
        Some(Node::Block(Block {
            kind: BlockKind::Match,
            bindings: vec![Binding::Scrutinee(path)],
            body,
            span: coord,
        }))
    }

    fn take_head(cursor: &mut Cursor) -> TokenStream {
        let mut head = TokenStream::new();
        while let Some(token) = cursor.peek() {
            if matches!(token, TokenTree::Group(group) if group.delimiter() == Delimiter::Brace) {
                break;
            }
            if let Some(token) = cursor.bump() {
                head.extend([token]);
            }
        }
        head
    }

    fn condition_binding(&mut self, tokens: &TokenStream, fallback: SpanCoord) -> Binding {
        let tokens: Vec<TokenTree> = tokens.clone().into_iter().collect();
        if matches!(tokens.first(), Some(TokenTree::Ident(ident)) if ident == "let") {
            let mut pattern = TokenStream::new();
            let mut source = TokenStream::new();
            let mut after_eq = false;
            for token in tokens.into_iter().skip(1) {
                if !after_eq && matches!(&token, TokenTree::Punct(punct) if punct.as_char() == '=')
                {
                    after_eq = true;
                    continue;
                }
                if after_eq {
                    source.extend([token]);
                } else {
                    pattern.extend([token]);
                }
            }
            let span = first_span(source.clone()).map_or(fallback, |span| self.coord(span));
            self.record(span, source.clone());
            Binding::Optional {
                name: Name::owned(pattern.to_string(), span),
                source: expr_path(&source, span),
            }
        } else {
            let span = first_span(tokens.iter().cloned()).map_or(fallback, |span| self.coord(span));
            self.record(span, tokens.iter().cloned().collect());
            Binding::Condition(expr_path(
                &tokens.iter().cloned().collect::<TokenStream>(),
                span,
            ))
        }
    }
}

fn cursor_span(cursor: &Cursor) -> Span {
    cursor.peek().map_or_else(Span::mixed_site, TokenTree::span)
}

fn first_span(tokens: impl IntoIterator<Item = TokenTree>) -> Option<Span> {
    tokens.into_iter().next().map(|token| token.span())
}

fn expr_path(tokens: &TokenStream, span: SpanCoord) -> ExprPath {
    let mut segments = Vec::new();
    let mut call = false;
    collect_path(tokens.clone(), &mut segments, &mut call);
    ExprPath::parsed(segments, span, call)
}

/// Coleta identificadores recursivamente: efeito dentro de chamada aninhada não escapa.
fn collect_path(tokens: TokenStream, segments: &mut Vec<Cow<'static, str>>, call: &mut bool) {
    for token in tokens {
        match token {
            TokenTree::Ident(ident) => segments.push(Cow::Owned(ident.to_string())),
            TokenTree::Group(group) => {
                if group.delimiter() == Delimiter::Parenthesis {
                    *call = true;
                }
                collect_path(group.stream(), segments, call);
            }
            _ => {}
        }
    }
}

fn infer_ty(tokens: &TokenStream, pos: Position) -> ExprTy {
    let root = tokens.clone().into_iter().find_map(|token| match token {
        TokenTree::Ident(ident) => Some(ident.to_string()),
        _ => None,
    });
    match root.as_deref() {
        Some("Msg" | "M") => ExprTy::Msg,
        Some("Text") => ExprTy::Text,
        Some("SemanticNode") => ExprTy::SemanticNode,
        Some("Href" | "LUrl" | "ExternalUrl") => ExprTy::Href,
        Some("Alt") => ExprTy::Alt,
        Some("CssIdent" | "TwClass" | "Class") => ExprTy::CssIdent,
        Some(
            "String" | "str" | "bool" | "char" | "u8" | "u16" | "u32" | "u64" | "usize" | "i8"
            | "i16" | "i32" | "i64" | "isize" | "f32" | "f64",
        ) => invalid_for(pos),
        _ => match pos {
            Position::Url => ExprTy::Href,
            Position::Class => ExprTy::CssIdent,
            Position::Attr => ExprTy::Text,
            Position::Text | Position::Child => ExprTy::SemanticNode,
        },
    }
}

const fn invalid_for(pos: Position) -> ExprTy {
    match pos {
        Position::Url | Position::Class | Position::Attr => ExprTy::Text,
        Position::Text | Position::Child => ExprTy::Href,
    }
}

fn is_enum_attr(
    spec: Option<&'static crate::schema::ElementSpec>,
    schema: &Schema,
    name: &str,
) -> bool {
    spec.and_then(|spec| schema.attr(spec, name))
        .is_some_and(|attr| attr.enum_literal)
}

fn unquote_literal(text: &str) -> String {
    let mut out = String::new();
    for ch in text.chars() {
        if ch != '"' {
            out.push(ch);
        }
    }
    out
}

fn starts_component(cursor: &Cursor) -> bool {
    let Some(TokenTree::Ident(first)) = cursor.peek() else {
        return false;
    };
    if !first.to_string().starts_with(|ch: char| ch.is_uppercase()) {
        return false;
    }
    let mut offset = 1;
    loop {
        let colon = matches!(cursor.peek_at(offset), Some(TokenTree::Punct(punct)) if punct.as_char() == ':');
        let second = matches!(cursor.peek_at(offset.saturating_add(1)), Some(TokenTree::Punct(punct)) if punct.as_char() == ':');
        if !(colon && second) {
            break;
        }
        offset = offset.saturating_add(2);
        if matches!(cursor.peek_at(offset), Some(TokenTree::Ident(_))) {
            offset = offset.saturating_add(1);
        } else {
            return false;
        }
    }
    matches!(cursor.peek_at(offset), Some(TokenTree::Group(group)) if group.delimiter() == Delimiter::Brace)
        || (matches!(cursor.peek_at(offset), Some(TokenTree::Ident(ident)) if ident == "props")
            && matches!(cursor.peek_at(offset.saturating_add(1)), Some(TokenTree::Group(group)) if group.delimiter() == Delimiter::Parenthesis))
}

fn starts_element_body(cursor: &Cursor) -> bool {
    matches!(cursor.peek_at(1), Some(TokenTree::Group(group)) if group.delimiter() == Delimiter::Brace)
}

fn scan_expr(cursor: &mut Cursor) -> Option<TokenStream> {
    let mut out = Vec::new();
    if matches!(cursor.peek(), Some(TokenTree::Punct(punct)) if punct.as_char() == '&') {
        out.push(cursor.bump()?);
        if matches!(cursor.peek(), Some(TokenTree::Ident(ident)) if ident == "mut") {
            out.push(cursor.bump()?);
        }
    }
    let base = cursor.peek()?;
    match base {
        TokenTree::Ident(_) | TokenTree::Literal(_) => out.push(cursor.bump()?),
        TokenTree::Group(group)
            if matches!(
                group.delimiter(),
                Delimiter::Parenthesis | Delimiter::Bracket
            ) =>
        {
            out.push(cursor.bump()?);
        }
        _ => return None,
    }
    loop {
        if matches!(cursor.peek(), Some(TokenTree::Punct(punct)) if punct.as_char() == ':')
            && matches!(cursor.peek_at(1), Some(TokenTree::Punct(punct)) if punct.as_char() == ':')
        {
            out.push(cursor.bump()?);
            out.push(cursor.bump()?);
            if matches!(cursor.peek(), Some(TokenTree::Punct(punct)) if punct.as_char() == '<') {
                consume_angles(cursor, &mut out)?;
                continue;
            }
            if matches!(cursor.peek(), Some(TokenTree::Ident(_))) {
                out.push(cursor.bump()?);
                continue;
            }
            break;
        }
        if matches!(cursor.peek(), Some(TokenTree::Punct(punct)) if punct.as_char() == '.') {
            out.push(cursor.bump()?);
            if matches!(
                cursor.peek(),
                Some(TokenTree::Ident(_) | TokenTree::Literal(_))
            ) {
                out.push(cursor.bump()?);
            }
            continue;
        }
        match cursor.peek() {
            Some(TokenTree::Group(group))
                if matches!(
                    group.delimiter(),
                    Delimiter::Parenthesis | Delimiter::Bracket
                ) =>
            {
                out.push(cursor.bump()?);
                continue;
            }
            Some(TokenTree::Group(_)) => break,
            _ => {}
        }
        if matches!(cursor.peek(), Some(TokenTree::Punct(punct)) if punct.as_char() == '?') {
            out.push(cursor.bump()?);
            continue;
        }
        break;
    }
    Some(out.into_iter().collect())
}

fn consume_angles(cursor: &mut Cursor, out: &mut Vec<TokenTree>) -> Option<()> {
    let mut depth = 0i32;
    loop {
        let token = cursor.bump()?;
        match &token {
            TokenTree::Punct(punct) if punct.as_char() == '<' => {
                depth = depth.saturating_add(1);
            }
            TokenTree::Punct(punct) if punct.as_char() == '>' => {
                depth = depth.saturating_sub(1);
            }
            _ => {}
        }
        out.push(token);
        if depth <= 0 {
            return Some(());
        }
    }
}

/// Posição de asset reconhecida pela gramática de metadados.
#[must_use]
pub fn asset_position(text: &str) -> Option<AssetPosition> {
    match text {
        "head" => Some(AssetPosition::Head),
        "body_end" => Some(AssetPosition::BodyEnd),
        _ => None,
    }
}
