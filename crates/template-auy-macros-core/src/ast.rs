//! `template-ast/1`: a AST imutável do núcleo.
//!
//! Cada nó pertence a um `kind` fechado ([`NodeKind`]). Nenhum campo é `String` livre: texto
//! interpolado é sempre um [`Expr`] tipado, e nomes são newtypes sobre `&'static str`. Listas são
//! [`Vec`] e preservam a ordem de autoria; não existe mapa no núcleo.
//!
//! ```
//! use template_auy_macros_core::ast::{Expr, ExprTy, Node, Position, SpanCoord};
//!
//! let node = Node::Expr(Expr { ty: ExprTy::Msg, pos: Position::Text, span: SpanCoord::new(1, 1) });
//! ```

use alloc::borrow::Cow;
use alloc::string::String;
use alloc::vec::Vec;

/// Versão de schema da AST reconhecida pelo núcleo.
///
/// `template-ast/1` é a única versão de F0; uma versão desconhecida em replay falha
/// `ast.version` antes de qualquer outro validador.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Version {
    /// Schema `template-ast/1`.
    V1,
}

impl Version {
    /// Rótulo textual da versão.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::V1 => "template-ast/1",
        }
    }

    /// Reconhece um rótulo de versão; `None` é versão desconhecida.
    #[must_use]
    pub fn from_label(label: &str) -> Option<Self> {
        match label {
            "template-ast/1" => Some(Self::V1),
            _ => None,
        }
    }
}

/// Coordenada lógica `(linha, coluna)`, base 1, do trecho do autor.
///
/// A ponte da macro converte a coordenada em `proc_macro2::Span`; o núcleo nunca importa
/// `proc_macro`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct SpanCoord {
    line: u32,
    column: u32,
}

impl SpanCoord {
    /// Cria a coordenada.
    #[must_use]
    pub const fn new(line: u32, column: u32) -> Self {
        Self { line, column }
    }

    /// Linha, base 1.
    #[must_use]
    pub const fn line(self) -> u32 {
        self.line
    }

    /// Coluna, base 1.
    #[must_use]
    pub const fn column(self) -> u32 {
        self.column
    }

    /// `true` quando linha e coluna apontam para um token real.
    #[must_use]
    pub const fn is_well_formed(self) -> bool {
        self.line >= 1 && self.column >= 1
    }
}

macro_rules! text_newtype {
    ($(#[$meta:meta])* $name:ident, $doc:literal) => {
        $(#[$meta])*
        #[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
        pub struct $name(Cow<'static, str>);

        impl $name {
            #[doc = $doc]
            #[must_use]
            pub const fn new(text: &'static str) -> Self {
                Self(Cow::Borrowed(text))
            }

            /// Cria o identificador a partir do texto lido do fonte.
            #[must_use]
            pub const fn owned(text: String) -> Self {
                Self(Cow::Owned(text))
            }

            /// Texto do identificador, como escrito pelo autor.
            #[must_use]
            pub fn text(&self) -> &str {
                &self.0
            }

            /// `true` quando o texto está vazio.
            #[must_use]
            pub fn is_empty(&self) -> bool {
                self.0.is_empty()
            }
        }
    };
}
text_newtype!(
    /// Nome de atributo já normalizado (`class`, `href`, `aria-label`).
    AttrName,
    "Cria o nome de atributo."
);
text_newtype!(
    /// Nome de slot (`slot(main)`).
    SlotName,
    "Cria o nome de slot."
);
text_newtype!(
    /// Caminho de componente Rust (`ArticleCard`, `crate::ui::Panel`).
    ComponentPath,
    "Cria o caminho de componente."
);
text_newtype!(
    /// Identidade de operação do registro fechado do consumidor.
    OperationId,
    "Cria o id de operação."
);
text_newtype!(
    /// Identidade de partial do registro fechado do consumidor.
    PartialId,
    "Cria o id de partial."
);
text_newtype!(
    /// Chave lógica de asset; a URL só existe no composition root.
    AssetKey,
    "Cria a chave de asset."
);
text_newtype!(
    /// Literal enumerado declarado pela spec de um atributo.
    EnumLiteral,
    "Cria o literal enumerado."
);

/// Nome de um nó, com a coordenada do token que o originou.
///
/// Elemento não tem campo de span próprio no contrato, então o span mora aqui: é o
/// endereço do erro `element.unknown`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Name {
    text: Cow<'static, str>,
    span: SpanCoord,
}

impl Name {
    /// Cria o nome a partir de um texto estático.
    #[must_use]
    pub const fn new(text: &'static str, span: SpanCoord) -> Self {
        Self {
            text: Cow::Borrowed(text),
            span,
        }
    }

    /// Cria o nome a partir do texto lido do fonte.
    #[must_use]
    pub const fn owned(text: String, span: SpanCoord) -> Self {
        Self {
            text: Cow::Owned(text),
            span,
        }
    }

    /// Texto do nome.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Coordenada do token.
    #[must_use]
    pub const fn span(&self) -> SpanCoord {
        self.span
    }

    /// `true` quando o texto está vazio.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
    }
}

/// Tipo de valor que uma posição de interpolação autoriza.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExprTy {
    /// Mensagem estática (`Msg`).
    Msg,
    /// Texto escapado (`Text`).
    Text,
    /// Nó semântico (`SemanticNode`).
    SemanticNode,
    /// URL validada (`Href`).
    Href,
    /// Texto alternativo de mídia (`Alt`).
    Alt,
    /// Identificador de classe (`CssIdent`).
    CssIdent,
}

impl ExprTy {
    /// Todos os tipos, na ordem do contrato.
    pub const ALL: [Self; 6] = [
        Self::Msg,
        Self::Text,
        Self::SemanticNode,
        Self::Href,
        Self::Alt,
        Self::CssIdent,
    ];

    /// Rótulo estável do tipo.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Msg => "Msg",
            Self::Text => "Text",
            Self::SemanticNode => "SemanticNode",
            Self::Href => "Href",
            Self::Alt => "Alt",
            Self::CssIdent => "CssIdent",
        }
    }
}

/// Posição de interpolação na marcação.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Position {
    /// Texto de elemento.
    Text,
    /// Atributo comum.
    Attr,
    /// Atributo de URL.
    Url,
    /// Atributo de classe.
    Class,
    /// Filho estruturado.
    Child,
    /// Dado JSON em script.
    Json,
}

impl Position {
    /// Todas as posições, na ordem do contrato.
    pub const ALL: [Self; 6] = [
        Self::Text,
        Self::Attr,
        Self::Url,
        Self::Class,
        Self::Child,
        Self::Json,
    ];

    /// Rótulo estável da posição.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Text => "text",
            Self::Attr => "attr",
            Self::Url => "url",
            Self::Class => "class",
            Self::Child => "child",
            Self::Json => "json",
        }
    }
}

/// Espécie de bloco Rust fechado.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlockKind {
    /// `@if`.
    If,
    /// `@else` / `@else if`.
    Else,
    /// `@for`.
    For,
    /// `@match`.
    Match,
}

impl BlockKind {
    /// Rótulo estável do bloco.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::If => "if",
            Self::Else => "else",
            Self::For => "for",
            Self::Match => "match",
        }
    }
}

/// Método HTTP declarado por uma operação.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    /// `GET`.
    Get,
    /// `POST`.
    Post,
    /// `PUT`.
    Put,
    /// `PATCH`.
    Patch,
    /// `DELETE`.
    Delete,
}

impl Method {
    /// Rótulo estável em minúsculas.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Get => "get",
            Self::Post => "post",
            Self::Put => "put",
            Self::Patch => "patch",
            Self::Delete => "delete",
        }
    }
}

/// Posição de documento onde o asset é emitido.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AssetPosition {
    /// Cabeçalho do documento.
    Head,
    /// Fim do corpo.
    BodyEnd,
}

impl AssetPosition {
    /// Rótulo estável da posição.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Head => "head",
            Self::BodyEnd => "body_end",
        }
    }
}

/// Espécie de nó da AST.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeKind {
    /// Texto estático.
    Literal,
    /// Elemento da spec.
    Element,
    /// Atributo de um elemento.
    Attr,
    /// Interpolação tipada.
    Expr,
    /// Bloco Rust fechado.
    Block,
    /// Componente Rust.
    Component,
    /// Slot nomeado.
    Slot,
    /// Sequência sem wrapper.
    Fragment,
    /// Metadado de operação.
    Operation,
    /// Chave lógica de asset.
    Asset,
}

impl NodeKind {
    /// Todos os `kind`s, na ordem do contrato.
    pub const ALL: [Self; 10] = [
        Self::Literal,
        Self::Element,
        Self::Attr,
        Self::Expr,
        Self::Block,
        Self::Component,
        Self::Slot,
        Self::Fragment,
        Self::Operation,
        Self::Asset,
    ];

    /// Rótulo estável do `kind`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Literal => "literal",
            Self::Element => "element",
            Self::Attr => "attr",
            Self::Expr => "expr",
            Self::Block => "block",
            Self::Component => "component",
            Self::Slot => "slot",
            Self::Fragment => "fragment",
            Self::Operation => "operation",
            Self::Asset => "asset",
        }
    }

    /// Bit deste `kind` em [`crate::project::KindSet`].
    #[must_use]
    pub const fn bit(self) -> u16 {
        match self {
            Self::Literal => 0x0001,
            Self::Element => 0x0002,
            Self::Attr => 0x0004,
            Self::Expr => 0x0008,
            Self::Block => 0x0010,
            Self::Component => 0x0020,
            Self::Slot => 0x0040,
            Self::Fragment => 0x0080,
            Self::Operation => 0x0100,
            Self::Asset => 0x0200,
        }
    }
}

/// Caminho de uma expressão Rust usada em bloco: segmentos e se é chamada.
///
/// O caminho é dado estrutural, não texto livre de interpolação. O validador
/// `effect.absent` o classifica sem executar nada.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExprPath {
    segments: Vec<Cow<'static, str>>,
    span: SpanCoord,
    call: bool,
}

impl ExprPath {
    /// Cria o caminho a partir de segmentos estáticos.
    #[must_use]
    pub fn new(segments: &'static [&'static str], call: bool) -> Self {
        let segments = segments.iter().map(|text| Cow::Borrowed(*text)).collect();
        Self {
            segments,
            span: SpanCoord::new(1, 1),
            call,
        }
    }

    /// Cria o caminho a partir do texto lido do fonte.
    #[must_use]
    pub const fn parsed(segments: Vec<Cow<'static, str>>, span: SpanCoord, call: bool) -> Self {
        Self {
            segments,
            span,
            call,
        }
    }

    /// Segmentos, da raiz ao último item.
    #[must_use]
    pub fn segments(&self) -> &[Cow<'static, str>] {
        &self.segments
    }

    /// Primeiro segmento, quando existe.
    #[must_use]
    pub fn root(&self) -> Option<&str> {
        self.segments.first().map(AsRef::as_ref)
    }

    /// `true` quando algum segmento é `needle`.
    #[must_use]
    pub fn contains(&self, needle: &str) -> bool {
        self.segments.iter().any(|segment| segment == needle)
    }

    /// Coordenada do primeiro token do caminho.
    #[must_use]
    pub const fn span(&self) -> SpanCoord {
        self.span
    }

    /// `true` quando o caminho termina em chamada.
    #[must_use]
    pub const fn is_call(&self) -> bool {
        self.call
    }
}

/// Ligação declarada na cabeça de um bloco.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Binding {
    /// `@for name in source` ou variável de padrão.
    Value {
        /// Nome ligado.
        name: Name,
        /// Origem do valor.
        source: ExprPath,
    },
    /// Braço de `@match` que liga um padrão.
    Pattern {
        /// Nome ligado.
        name: Name,
        /// Valor casado.
        source: ExprPath,
    },
    /// `@if let Some(name) = source`.
    Optional {
        /// Nome ligado.
        name: Name,
        /// Origem opcional.
        source: ExprPath,
    },
    /// Condição de `@if`.
    Condition(ExprPath),
    /// Valor de `@match`.
    Scrutinee(ExprPath),
}

impl Binding {
    /// Caminho Rust que a ligação avalia, em qualquer variante.
    #[must_use]
    pub const fn path(&self) -> &ExprPath {
        match self {
            Self::Value { source, .. }
            | Self::Pattern { source, .. }
            | Self::Optional { source, .. } => source,
            Self::Condition(path) | Self::Scrutinee(path) => path,
        }
    }
}

/// Interpolação tipada: o tipo escolhe o escape, a posição o contexto.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Expr {
    /// Tipo do valor interpolado.
    pub ty: ExprTy,
    /// Posição na marcação.
    pub pos: Position,
    /// Coordenada do token.
    pub span: SpanCoord,
}

/// Texto estático; nenhuma interpolação mora dentro.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Literal {
    /// Texto como escrito, espaços significativos preservados.
    pub text: &'static str,
}

/// Valor de um atributo.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AttrValue {
    /// Enum literal declarado pela spec.
    Literal(EnumLiteral),
    /// Expressão tipada.
    Expr(Expr),
}

/// Atributo de um elemento.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Attr {
    /// Nome do atributo.
    pub name: AttrName,
    /// Valor tipado ou enum literal.
    pub value: AttrValue,
    /// Coordenada do atributo.
    pub span: SpanCoord,
}

/// Elemento do vocabulário da spec.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Element {
    /// Nome literal conhecido da spec.
    pub name: Name,
    /// Atributos na ordem do autor.
    pub attrs: Vec<Attr>,
    /// Filhos na ordem do autor.
    pub children: Vec<Node>,
}

/// Bloco Rust fechado.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Block {
    /// `@if`, `@else`, `@for` ou `@match`.
    pub kind: BlockKind,
    /// Ligações da cabeça do bloco.
    pub bindings: Vec<Binding>,
    /// Corpo.
    pub body: Vec<Node>,
    /// Coordenada do bloco.
    pub span: SpanCoord,
}

/// Argumento de componente: sempre `nome: valor`, com o valor tipado.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Prop {
    /// Nome da prop.
    pub name: Name,
    /// Valor tipado.
    pub value: Expr,
}

/// Forma declarada na chamada de componente.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ComponentShape {
    /// Bloco simples: todos os nós são filhos.
    Bare,
    /// `props(...)` seguido de bloco de filhos.
    Props,
}

/// Chamada de componente Rust, sem registro dinâmico.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Component {
    /// Caminho do componente.
    pub path: ComponentPath,
    /// Forma da chamada: `props(...)` ou bloco simples.
    pub shape: ComponentShape,
    /// Props em ordem canônica por nome.
    pub props: Vec<Prop>,
    /// Filhos na ordem da autoria.
    pub children: Vec<Node>,
    /// Coordenada do componente.
    pub span: SpanCoord,
}

/// Slot nomeado; vazio não emite wrapper.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Slot {
    /// Nome do slot.
    pub name: SlotName,
    /// Conteúdo do slot.
    pub children: Vec<Node>,
    /// Coordenada do slot.
    pub span: SpanCoord,
}

/// Sequência de nós sem wrapper.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fragment {
    /// Nós na ordem do autor.
    pub children: Vec<Node>,
}

/// Metadado de operação; nunca autoridade.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Operation {
    /// Id no registro fechado.
    pub id: OperationId,
    /// Método HTTP declarado.
    pub method: Method,
    /// Partial que a operação regenera.
    pub partial: Option<PartialId>,
    /// Coordenada da operação.
    pub span: SpanCoord,
}

/// Chave lógica de asset; a URL é resolvida fora da view.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Asset {
    /// Chave no manifesto do consumidor.
    pub key: AssetKey,
    /// Posição de emissão no documento.
    pub pos: AssetPosition,
    /// Coordenada do asset.
    pub span: SpanCoord,
}

/// Nó da AST `template-ast/1`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Node {
    /// Texto estático.
    Literal(Literal),
    /// Elemento.
    Element(Element),
    /// Atributo.
    Attr(Attr),
    /// Interpolação.
    Expr(Expr),
    /// Bloco.
    Block(Block),
    /// Componente.
    Component(Component),
    /// Slot.
    Slot(Slot),
    /// Fragmento.
    Fragment(Fragment),
    /// Operação.
    Operation(Operation),
    /// Asset.
    Asset(Asset),
}

impl Node {
    /// `kind` fechado do nó.
    #[must_use]
    pub const fn kind(&self) -> NodeKind {
        match self {
            Self::Literal(_) => NodeKind::Literal,
            Self::Element(_) => NodeKind::Element,
            Self::Attr(_) => NodeKind::Attr,
            Self::Expr(_) => NodeKind::Expr,
            Self::Block(_) => NodeKind::Block,
            Self::Component(_) => NodeKind::Component,
            Self::Slot(_) => NodeKind::Slot,
            Self::Fragment(_) => NodeKind::Fragment,
            Self::Operation(_) => NodeKind::Operation,
            Self::Asset(_) => NodeKind::Asset,
        }
    }

    /// Coordenada do nó, quando o contrato do `kind` a declara.
    #[must_use]
    pub const fn span(&self) -> Option<SpanCoord> {
        match self {
            Self::Literal(_) | Self::Fragment(_) => None,
            Self::Element(node) => Some(node.name.span()),
            Self::Attr(node) => Some(node.span),
            Self::Expr(node) => Some(node.span),
            Self::Block(node) => Some(node.span),
            Self::Component(node) => Some(node.span),
            Self::Slot(node) => Some(node.span),
            Self::Operation(node) => Some(node.span),
            Self::Asset(node) => Some(node.span),
        }
    }

    /// Filhos diretos que são nós; atributos e props ficam com o pai.
    #[must_use]
    pub fn children(&self) -> &[Self] {
        match self {
            Self::Element(node) => &node.children,
            Self::Block(node) => &node.body,
            Self::Component(node) => &node.children,
            Self::Slot(node) => &node.children,
            Self::Fragment(node) => &node.children,
            Self::Literal(_)
            | Self::Attr(_)
            | Self::Expr(_)
            | Self::Operation(_)
            | Self::Asset(_) => &[],
        }
    }
}

/// Nome de elemento que preserva espaços significativos dentro de si.
#[must_use]
pub fn is_preformatted(name: &Name) -> bool {
    matches!(name.text(), "pre" | "textarea")
}

/// Normaliza whitespace como função pura da AST.
///
/// Espaços entre elementos são descartados; dentro de `pre`/`textarea` (e descendentes)
/// o literal é preservado byte a byte.
#[must_use]
pub fn normalize_whitespace(node: &Node) -> Node {
    normalize_node(node, false)
}

fn normalize_node(node: &Node, preserve: bool) -> Node {
    match node {
        Node::Literal(literal) => Node::Literal(*literal),
        Node::Element(element) => Node::Element(Element {
            name: element.name.clone(),
            attrs: element.attrs.clone(),
            children: normalize_list(
                &element.children,
                preserve || is_preformatted(&element.name),
            ),
        }),
        Node::Fragment(fragment) => Node::Fragment(Fragment {
            children: normalize_list(&fragment.children, preserve),
        }),
        Node::Block(block) => Node::Block(Block {
            kind: block.kind,
            bindings: block.bindings.clone(),
            body: normalize_list(&block.body, preserve),
            span: block.span,
        }),
        Node::Component(component) => Node::Component(Component {
            path: component.path.clone(),
            shape: component.shape,
            props: component.props.clone(),
            children: normalize_list(&component.children, preserve),
            span: component.span,
        }),
        Node::Slot(slot) => Node::Slot(Slot {
            name: slot.name.clone(),
            children: normalize_list(&slot.children, preserve),
            span: slot.span,
        }),
        Node::Attr(attr) => Node::Attr(attr.clone()),
        Node::Expr(expr) => Node::Expr(*expr),
        Node::Operation(operation) => Node::Operation(operation.clone()),
        Node::Asset(asset) => Node::Asset(asset.clone()),
    }
}

fn normalize_list(children: &[Node], preserve: bool) -> Vec<Node> {
    children
        .iter()
        .filter(|child| preserve || !is_discardable_whitespace(child))
        .map(|child| normalize_node(child, preserve))
        .collect()
}

fn is_discardable_whitespace(node: &Node) -> bool {
    match node {
        Node::Literal(literal) => literal.text.chars().all(char::is_whitespace),
        _ => false,
    }
}
