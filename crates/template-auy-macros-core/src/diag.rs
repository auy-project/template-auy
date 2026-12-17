//! Diagnóstico estruturado: código fechado, mensagem, span, reprodução e dica.
//!
//! Um erro que vem de nó carrega [`SpanCoord`]; o envelope é o mesmo da CLI e do
//! `compile_error!` da macro. Nenhuma mensagem ecoa valor sensível do autor.

use crate::ast::SpanCoord;

/// Conjunto fechado de códigos de erro.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiagCode {
    /// Sintaxe ou forma de nó inválida.
    TemplateParse,
    /// Elemento fora da spec.
    ElementUnknown,
    /// Atributo fora da spec ou inválido para o elemento.
    AttributeUnknown,
    /// Conteúdo-modelo violado.
    ChildrenInvalid,
    /// Tipo incompatível com posição de texto.
    EscapeTextInvalid,
    /// Tipo incompatível com posição de URL.
    EscapeUrlInvalid,
    /// Tipo incompatível com posição de classe.
    EscapeClassInvalid,
    /// Efeito (I/O, relógio, id, caminho, aleatoriedade) no template.
    EffectPresent,
    /// Versão de AST desconhecida no replay.
    AstVersion,
    /// `kind` sem projetor registrado.
    AstExhaustive,
    /// Uso de escape removido da API.
    ApiRemoved,
    /// Chave de asset ausente do manifesto.
    AssetMissing,
    /// Declaração `@asset` inválida (chave, posição ou colocação).
    AssetDeclaration,
    /// Mesma chave de asset declarada em posições diferentes.
    AssetDuplicate,
    /// `PartialId` ausente do registro.
    PartialUnregistered,
    /// Operação ausente do registro.
    OperationUnknown,
    /// `Swap` inválido para o destino.
    SwapInvalid,
    /// Permissão não declarada pela operação.
    PermissionUndeclared,
    /// Tentativa de avaliação no cliente.
    ClientEval,
    /// Foco ausente no destino do swap.
    FocusMissing,
    /// Prop de componente repetida.
    PropDuplicate,
    /// Prop de componente fora da ordem canônica.
    PropOrder,
    /// Valor literal fora do conjunto da spec.
    EnumLiteralInvalid,
}

impl DiagCode {
    /// Todos os códigos, na ordem do contrato.
    pub const ALL: [Self; 23] = [
        Self::TemplateParse,
        Self::ElementUnknown,
        Self::AttributeUnknown,
        Self::ChildrenInvalid,
        Self::EscapeTextInvalid,
        Self::EscapeUrlInvalid,
        Self::EscapeClassInvalid,
        Self::EffectPresent,
        Self::AstVersion,
        Self::AstExhaustive,
        Self::ApiRemoved,
        Self::AssetMissing,
        Self::AssetDeclaration,
        Self::AssetDuplicate,
        Self::PartialUnregistered,
        Self::OperationUnknown,
        Self::SwapInvalid,
        Self::PermissionUndeclared,
        Self::ClientEval,
        Self::FocusMissing,
        Self::PropDuplicate,
        Self::PropOrder,
        Self::EnumLiteralInvalid,
    ];

    /// Rótulo estável do código, idêntico ao da CLI.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::TemplateParse => "template.parse",
            Self::ElementUnknown => "element.unknown",
            Self::AttributeUnknown => "attribute.unknown",
            Self::ChildrenInvalid => "children.invalid",
            Self::EscapeTextInvalid => "escape.text.invalid",
            Self::EscapeUrlInvalid => "escape.url.invalid",
            Self::EscapeClassInvalid => "escape.class.invalid",
            Self::EffectPresent => "effect.present",
            Self::AstVersion => "ast.version",
            Self::AstExhaustive => "ast.exhaustive",
            Self::ApiRemoved => "api.removed",
            Self::AssetMissing => "asset.missing",
            Self::AssetDeclaration => "asset.declaration",
            Self::AssetDuplicate => "asset.duplicate",
            Self::PartialUnregistered => "partial.unregistered",
            Self::OperationUnknown => "operation.unknown",
            Self::SwapInvalid => "swap.invalid",
            Self::PermissionUndeclared => "permission.undeclared",
            Self::ClientEval => "client.eval",
            Self::FocusMissing => "focus.missing",
            Self::PropDuplicate => "prop.duplicate",
            Self::PropOrder => "prop.order",
            Self::EnumLiteralInvalid => "enum.literal.invalid",
        }
    }

    /// `true` para os códigos que interrompem validadores seguintes.
    #[must_use]
    pub const fn is_fatal(self) -> bool {
        matches!(self, Self::TemplateParse | Self::AstVersion)
    }
}

/// Erro estruturado do núcleo e da macro.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TemplateDiag {
    /// Código do conjunto fechado.
    pub code: DiagCode,
    /// Mensagem curta, sem valor sensível ecoado.
    pub message: &'static str,
    /// Span obrigatório quando o erro vem de um nó com coordenada.
    pub span: Option<SpanCoord>,
    /// Comando que existe e reproduz o erro.
    pub reproduce: &'static str,
    /// Próxima ação, quando há uma.
    pub hint: Option<&'static str>,
    /// `true` quando repetir pode resolver (nunca para erro de compilação).
    pub retryable: bool,
}

impl TemplateDiag {
    /// Erro global, sem span de nó.
    #[must_use]
    pub const fn new(
        code: DiagCode,
        message: &'static str,
        span: Option<SpanCoord>,
        reproduce: &'static str,
    ) -> Self {
        Self {
            code,
            message,
            span,
            reproduce,
            hint: None,
            retryable: false,
        }
    }

    /// Erro com span de nó.
    #[must_use]
    pub const fn node(
        code: DiagCode,
        message: &'static str,
        span: SpanCoord,
        reproduce: &'static str,
    ) -> Self {
        Self::new(code, message, Some(span), reproduce)
    }

    /// Acrescenta a dica.
    #[must_use]
    pub const fn with_hint(mut self, hint: &'static str) -> Self {
        self.hint = Some(hint);
        self
    }

    /// Marca o erro como repetível.
    #[must_use]
    pub const fn retryable(mut self) -> Self {
        self.retryable = true;
        self
    }
}
