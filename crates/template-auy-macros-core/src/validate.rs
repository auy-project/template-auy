//! Validadores puros em ordem fixa sobre `template-ast/1`.
//!
//! A ordem é contrato: `schema.valid`, `schema.version`, `element.known`,
//! `attribute.known`, `children.valid`, `context.escape`, `effect.absent`,
//! `determinism.injected`, `ast.exhaustive`. Falhas acumulam na ordem de travessia.
//! `template.parse` e `ast.version` são fatais e interrompem os passes seguintes.

use alloc::vec::Vec;

use crate::ast::{
    AssetPosition, AttrName, AttrValue, Element, Expr, ExprPath, ExprTy, Node, NodeKind, Position,
    SpanCoord, Version,
};
use crate::diag::{DiagCode, TemplateDiag};
use crate::project::{DiagProjector, Projections, walk};
use crate::schema::{Category, Placement, Schema};

/// Comando que reproduz qualquer falha deste crate.
pub const REPRODUCE: &str = "cargo test -p template-auy-macros-core";

/// Entrada de [`validate`].
#[derive(Clone, Copy, Debug)]
pub struct Validation<'a> {
    /// Versão declarada; `None` representa schema desconhecido de replay.
    pub version: Option<Version>,
    /// Tabela fechada de elementos e atributos injetada pelo codegen.
    pub schema: &'a Schema,
    /// Gramática de chave de asset injetada pelo codegen.
    pub asset_key: fn(&str) -> bool,
    /// Cobertura de cada saída registrada.
    pub projections: Projections,
}

/// `true` quando o tipo cabe na posição de escape.
///
/// Matriz fechada: texto/filho aceitam texto semântico; atributo comum aceita `Alt` e `Text`;
/// URL só `Href`; classe só `CssIdent`; JSON só `Text`.
#[must_use]
pub const fn escape_allows(position: Position, ty: ExprTy) -> bool {
    match position {
        Position::Text | Position::Child => {
            matches!(ty, ExprTy::Msg | ExprTy::Text | ExprTy::SemanticNode)
        }
        Position::Attr => matches!(ty, ExprTy::Alt | ExprTy::Text),
        Position::Url => matches!(ty, ExprTy::Href),
        Position::Class => matches!(ty, ExprTy::CssIdent),
    }
}

/// Roda todos os validadores na ordem fixa e devolve as falhas acumuladas.
#[must_use]
pub fn validate(root: &Node, input: &Validation<'_>) -> Vec<TemplateDiag> {
    let mut shape = Vec::new();
    check_shape(root, input.schema, &mut shape);
    if shape.iter().any(|diag| diag.code.is_fatal()) {
        return shape;
    }

    let mut version = Vec::new();
    check_version(root, input.version, &mut version);
    if !version.is_empty() {
        return version;
    }

    let mut diags = Vec::new();
    check_elements(root, input.schema, &mut diags);
    check_attributes(root, input.schema, &mut diags);
    check_children(root, input.schema, false, &mut diags);
    check_assets(root, input.asset_key, &mut diags);
    check_props(root, &mut diags);
    check_enum_literals(root, input.schema, &mut diags);
    check_escape(root, &mut diags);
    check_effects(root, &mut diags);
    check_determinism(root, &mut diags);
    check_exhaustive(root, input.projections, &mut diags);
    diags
}

/// Props de componente são conjuntos fechados por nome: duplicata e ordem são erros do núcleo.
fn check_props(root: &Node, out: &mut Vec<TemplateDiag>) {
    each_node(root, &mut |node| {
        let Node::Component(component) = node else {
            return;
        };
        let mut previous: Option<&str> = None;
        for prop in &component.props {
            let name = prop.name.text();
            if previous.is_some_and(|seen| seen == name) {
                out.push(
                    TemplateDiag::node(
                        DiagCode::PropDuplicate,
                        "Prop de componente repetida.",
                        prop.name.span(),
                        REPRODUCE,
                    )
                    .with_hint("Cada prop aparece uma vez; declare o valor uma única vez."),
                );
            }
            if previous.is_some_and(|seen| seen > name) {
                out.push(
                    TemplateDiag::node(
                        DiagCode::PropOrder,
                        "Props fora da ordem canônica.",
                        prop.name.span(),
                        REPRODUCE,
                    )
                    .with_hint("A AST ordena props por nome; escreva na ordem alfabética."),
                );
            }
            previous = Some(name);
        }
    });
}

/// Literais de atributos enumerados são validados pela tabela da spec injetada na AST.
fn check_enum_literals(root: &Node, schema: &Schema, out: &mut Vec<TemplateDiag>) {
    each_node(root, &mut |node| {
        let Node::Element(element) = node else {
            return;
        };
        let Some(element_spec) = schema.element(element.name.text()) else {
            return;
        };
        for attr in &element.attrs {
            let AttrValue::Literal(literal) = &attr.value else {
                continue;
            };
            let Some(attr_spec) = schema.attr(element_spec, attr.name.text()) else {
                continue;
            };
            if attr_spec.enum_literal && !attr_spec.values.contains(&literal.text()) {
                out.push(
                    TemplateDiag::node(
                        DiagCode::EnumLiteralInvalid,
                        "Valor literal inválido para o atributo.",
                        attr.span,
                        REPRODUCE,
                    )
                    .with_hint("Use um dos valores da spec."),
                );
            }
        }
    });
}
const fn shape_diag(span: Option<SpanCoord>) -> TemplateDiag {
    TemplateDiag::new(
        DiagCode::TemplateParse,
        "Nó com forma inválida.",
        span,
        REPRODUCE,
    )
    .with_hint("Corrija o nome vazio ou a coordenada inválida.")
}

fn check_shape(root: &Node, schema: &Schema, out: &mut Vec<TemplateDiag>) {
    each_node(root, &mut |node| {
        if !schema.knows_kind(node.kind()) {
            out.push(shape_diag(node.span()));
        }
        if let Some(span) = node.span()
            && !span.is_well_formed()
        {
            out.push(shape_diag(Some(span)));
        }
        let named = match node {
            Node::Element(element) => Some((element.name.is_empty(), element.name.span())),
            Node::Component(component) => Some((component.path.is_empty(), component.span)),
            Node::Operation(operation) => Some((operation.id.is_empty(), operation.span)),
            Node::Asset(asset) => Some((asset.key.is_empty(), asset.span)),
            _ => None,
        };
        if let Some((empty, span)) = named
            && empty
        {
            out.push(shape_diag(Some(span)));
        }
        if let Node::Element(element) = node {
            for attr in &element.attrs {
                if attr.name.is_empty() || !attr.span.is_well_formed() {
                    out.push(shape_diag(Some(attr.span)));
                }
            }
        }
    });
}

fn check_version(root: &Node, version: Option<Version>, out: &mut Vec<TemplateDiag>) {
    if version.is_none() {
        out.push(
            TemplateDiag::new(
                DiagCode::AstVersion,
                "Versão de AST desconhecida.",
                root.span(),
                REPRODUCE,
            )
            .with_hint("Use `template-ast/1`."),
        );
    }
}

fn check_elements(root: &Node, schema: &Schema, out: &mut Vec<TemplateDiag>) {
    each_node(root, &mut |node| {
        if let Node::Element(element) = node
            && schema.element(element.name.text()).is_none()
        {
            out.push(
                TemplateDiag::node(
                    DiagCode::ElementUnknown,
                    "Elemento desconhecido.",
                    element.name.span(),
                    REPRODUCE,
                )
                .with_hint("Use um elemento da spec de html-auy."),
            );
        }
    });
}

fn forbidden_attr(name: &AttrName) -> bool {
    name.text().starts_with("on") || name.text() == "srcdoc"
}

fn check_attributes(root: &Node, schema: &Schema, out: &mut Vec<TemplateDiag>) {
    each_node(root, &mut |node| {
        let Node::Element(element) = node else {
            return;
        };
        let Some(spec) = schema.element(element.name.text()) else {
            return;
        };
        for attr in &element.attrs {
            if forbidden_attr(&attr.name) {
                out.push(
                    TemplateDiag::node(
                        DiagCode::AttributeUnknown,
                        "Atributo não existe na view.",
                        attr.span,
                        REPRODUCE,
                    )
                    .with_hint("`on*` e `srcdoc` não existem; use um componente tipado."),
                );
                continue;
            }
            let Some(attr_spec) = schema.attr(spec, attr.name.text()) else {
                out.push(
                    TemplateDiag::node(
                        DiagCode::AttributeUnknown,
                        "Atributo desconhecido no elemento.",
                        attr.span,
                        REPRODUCE,
                    )
                    .with_hint("Consulte os atributos declarados pela spec."),
                );
                continue;
            };
            if let AttrValue::Expr(expr) = &attr.value
                && expr.pos != attr_spec.position
            {
                out.push(
                    TemplateDiag::node(
                        DiagCode::AttributeUnknown,
                        "Posição de escape incompatível com o atributo.",
                        attr.span,
                        REPRODUCE,
                    )
                    .with_hint("O atributo decide a posição; não a declare à mão."),
                );
            }
        }
    });
}

fn child_span(child: &Node, parent: &Element) -> SpanCoord {
    child.span().unwrap_or_else(|| parent.name.span())
}

fn check_children(node: &Node, schema: &Schema, inside_element: bool, out: &mut Vec<TemplateDiag>) {
    let is_element = matches!(node, Node::Element(_));
    if let Node::Element(element) = node {
        check_element_children(element, schema, inside_element, out);
    }
    for child in node.children() {
        check_children(child, schema, inside_element || is_element, out);
    }
}

fn check_assets(root: &Node, valid_key: fn(&str) -> bool, out: &mut Vec<TemplateDiag>) {
    let mut seen: Vec<(&str, AssetPosition)> = Vec::new();
    walk_assets(root, true, valid_key, &mut seen, out);
}

fn walk_assets<'a>(
    node: &'a Node,
    at_root: bool,
    valid_key: fn(&str) -> bool,
    seen: &mut Vec<(&'a str, AssetPosition)>,
    out: &mut Vec<TemplateDiag>,
) {
    if let Node::Asset(asset) = node {
        if !at_root {
            out.push(
                TemplateDiag::node(
                    DiagCode::AssetDeclaration,
                    "Asset fora da raiz da view.",
                    asset.span,
                    REPRODUCE,
                )
                .with_hint(
                    "Mova `@asset(...)` para fora de blocos, elementos, componentes e `Partial`.",
                ),
            );
        }
        if !valid_key(asset.key.text()) {
            out.push(
                TemplateDiag::node(
                    DiagCode::AssetDeclaration,
                    "Chave de asset inválida.",
                    asset.span,
                    REPRODUCE,
                )
                .with_hint(
                    "Use a gramática de `AssetKey`: `a-z`, `0-9`, `-`, `_`, segmentos por `.`.",
                ),
            );
        }
        if let Some((_, position)) = seen.iter().find(|(key, _)| *key == asset.key.text()) {
            if *position != asset.pos {
                out.push(
                    TemplateDiag::node(
                        DiagCode::AssetDuplicate,
                        "Chave de asset repetida com posições diferentes.",
                        asset.span,
                        REPRODUCE,
                    )
                    .with_hint("Uma chave, uma posição; remova uma das declarações."),
                );
            }
        } else {
            seen.push((asset.key.text(), asset.pos));
        }
    }
    let children_at_root = at_root && matches!(node, Node::Fragment(_));
    for child in node.children() {
        walk_assets(child, children_at_root, valid_key, seen, out);
    }
}

fn check_element_children(
    element: &Element,
    schema: &Schema,
    inside_element: bool,
    out: &mut Vec<TemplateDiag>,
) {
    let Some(spec) = schema.element(element.name.text()) else {
        return;
    };
    if spec.placement == Placement::RootOnly && inside_element {
        out.push(
            TemplateDiag::node(
                DiagCode::ChildrenInvalid,
                "Page só na raiz da view.",
                element.name.span(),
                REPRODUCE,
            )
            .with_hint("Componha a página no topo do template."),
        );
    }
    if spec.void {
        if let Some(first) = element.children.first() {
            out.push(
                TemplateDiag::node(
                    DiagCode::ChildrenInvalid,
                    "Elemento void não aceita filhos.",
                    child_span(first, element),
                    REPRODUCE,
                )
                .with_hint("Feche o elemento com `;` e mova o conteúdo para fora."),
            );
        }
        return;
    }
    for child in &element.children {
        match child {
            Node::Element(child_element) => {
                let Some(child_spec) = schema.element(child_element.name.text()) else {
                    continue;
                };
                if !spec.content.accepts(child_spec.category) {
                    out.push(
                        TemplateDiag::node(
                            DiagCode::ChildrenInvalid,
                            "Filho incompatível com o conteúdo-modelo.",
                            child_element.name.span(),
                            REPRODUCE,
                        )
                        .with_hint("Consulte o conteúdo-modelo do elemento pai."),
                    );
                }
            }
            Node::Literal(_) | Node::Expr(_) if !spec.content.accepts(Category::Text) => {
                out.push(
                    TemplateDiag::node(
                        DiagCode::ChildrenInvalid,
                        "Texto incompatível com o conteúdo-modelo.",
                        child_span(child, element),
                        REPRODUCE,
                    )
                    .with_hint("Remova o texto deste elemento."),
                );
            }
            _ => {}
        }
    }
}

fn check_escape(root: &Node, out: &mut Vec<TemplateDiag>) {
    each_node(root, &mut |node| {
        if let Node::Element(element) = node {
            for attr in &element.attrs {
                if let AttrValue::Expr(expr) = &attr.value {
                    check_escape_expr(*expr, out);
                }
            }
        }
        if let Node::Expr(expr) = node {
            check_escape_expr(*expr, out);
        }
    });
}

fn check_escape_expr(expr: Expr, out: &mut Vec<TemplateDiag>) {
    if escape_allows(expr.pos, expr.ty) {
        return;
    }
    let (code, message, hint) = match expr.pos {
        Position::Url => (
            DiagCode::EscapeUrlInvalid,
            "URL exige um tipo de URL.",
            "Use `Href` ou `LUrl` validado.",
        ),
        Position::Class => (
            DiagCode::EscapeClassInvalid,
            "Classe exige um tipo de classe.",
            "Use `Class` ou `ClassList` de html-auy.",
        ),
        _ => (
            DiagCode::EscapeTextInvalid,
            "Tipo incompatível com a posição.",
            "Use o tipo que a posição autoriza.",
        ),
    };
    out.push(TemplateDiag::node(code, message, expr.span, REPRODUCE).with_hint(hint));
}

/// Efeito proibido dentro de um bloco.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Effect {
    Clock,
    Environment,
    Identity,
    Path,
    Randomness,
}

impl Effect {
    fn classify(path: &ExprPath) -> Option<Self> {
        let root = path.root().unwrap_or_default();
        if path.contains("SystemTime")
            || path.contains("Instant")
            || root == "chrono"
            || root == "time"
        {
            return Some(Self::Clock);
        }
        if root == "env" || (root == "std" && path.contains("env")) {
            return Some(Self::Environment);
        }
        if matches!(
            root,
            "rand" | "random" | "getrandom" | "thread_rng" | "OsRng"
        ) || path.contains("random")
        {
            return Some(Self::Randomness);
        }
        if matches!(root, "Uuid" | "uuid" | "nanoid" | "Nanoid") {
            return Some(Self::Identity);
        }
        if matches!(root, "Path" | "PathBuf" | "File" | "fs" | "DirBuilder")
            || (root == "std" && (path.contains("fs") || path.contains("path")))
            || path.contains("include_str")
            || path.contains("include_bytes")
        {
            return Some(Self::Path);
        }
        None
    }

    const fn message(self) -> (&'static str, &'static str) {
        match self {
            Self::Clock => (
                "Relógio não é permitido na view.",
                "Receba o instante como valor tipado do consumidor.",
            ),
            Self::Environment => (
                "Ambiente não é permitido na view.",
                "Resolva configuração no composition root e injete o valor.",
            ),
            Self::Identity => (
                "Id gerado não é permitido na view.",
                "O id vem pronto do consumidor.",
            ),
            Self::Path => (
                "Caminho ou arquivo não é permitido na view.",
                "A view não lê arquivos nem resolve caminhos.",
            ),
            Self::Randomness => (
                "Aleatoriedade não é permitida na view.",
                "Sorteie fora da view e injete o valor.",
            ),
        }
    }

    const fn diag(self, span: SpanCoord) -> TemplateDiag {
        let (message, hint) = self.message();
        TemplateDiag::node(DiagCode::EffectPresent, message, span, REPRODUCE).with_hint(hint)
    }
}

fn check_effects(root: &Node, out: &mut Vec<TemplateDiag>) {
    each_node(root, &mut |node| {
        if let Node::Block(block) = node {
            for binding in &block.bindings {
                if let Some(effect) = Effect::classify(binding.path()) {
                    out.push(effect.diag(block.span));
                }
            }
        }
    });
}

fn preorder(node: &Node) -> Vec<NodeKind> {
    let mut kinds = Vec::new();
    collect_preorder(node, &mut kinds);
    kinds
}

fn collect_preorder(node: &Node, kinds: &mut Vec<NodeKind>) {
    kinds.push(node.kind());
    if let Node::Element(element) = node {
        for _ in &element.attrs {
            kinds.push(NodeKind::Attr);
        }
    }
    for child in node.children() {
        collect_preorder(child, kinds);
    }
}

fn check_determinism(root: &Node, out: &mut Vec<TemplateDiag>) {
    let expected = preorder(root);
    let mut first = DiagProjector::new();
    walk(root, &mut first);
    let mut second = DiagProjector::new();
    walk(root, &mut second);
    let first_kinds: Vec<NodeKind> = first.kinds().collect();
    let second_kinds: Vec<NodeKind> = second.kinds().collect();
    if first_kinds != expected || second_kinds != first_kinds {
        out.push(
            TemplateDiag::new(
                DiagCode::TemplateParse,
                "Ordem de projeção diverge da ordem da AST.",
                root.span(),
                REPRODUCE,
            )
            .with_hint("Projete na ordem de `walk`, nunca por contêiner não ordenado."),
        );
    }
}

fn check_exhaustive(root: &Node, projections: Projections, out: &mut Vec<TemplateDiag>) {
    let mut projector = DiagProjector::new();
    walk(root, &mut projector);
    for entry in projector.entries() {
        if !projections.covers(entry.kind()) {
            out.push(
                TemplateDiag::new(
                    DiagCode::AstExhaustive,
                    "Nó sem projetor registrado.",
                    entry.span(),
                    REPRODUCE,
                )
                .with_hint("Registre o `kind` nas três saídas ou remova o nó."),
            );
        }
    }
}

fn each_node(node: &Node, visit: &mut impl FnMut(&Node)) {
    visit(node);
    for child in node.children() {
        each_node(child, visit);
    }
}
