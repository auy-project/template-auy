//! View do agente: parciais nomeados, confirmação tipada e mapeamento de eventos.
//!
//! A view não transporta, autentica nem autoriza. Ela projeta a decisão que o caso de uso
//! devolve; o adaptador verifica a identidade humana e o destino aplica a política.
use crate::interaction::Operation;
use crate::partial::PartialId;
use alloc::string::String;
use html_auy::{Action, AttrVal, CsrfToken, Form, Markup, Method, Text, html};

/// Parte nomeada da interface de agente.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AgentFragment {
    /// Transcrição de mensagens.
    Transcript,
    /// Cartão de ferramenta com estado.
    ToolCard,
    /// Confirmação pendente.
    Confirmation,
    /// Citação de fonte.
    Citation,
    /// Recibo de execução.
    Receipt,
}

impl AgentFragment {
    /// O partial registrado que a view regenera.
    #[must_use]
    pub const fn partial_id(self) -> PartialId {
        match self {
            Self::Transcript => PartialId::AGENT_TRANSCRIPT,
            Self::ToolCard => PartialId::AGENT_TOOL_CARD,
            Self::Confirmation => PartialId::AGENT_CONFIRMATION,
            Self::Citation => PartialId::AGENT_CITATION,
            Self::Receipt => PartialId::AGENT_RECEIPT,
        }
    }
}

/// Evento do adaptador que pede uma regeneração de partial.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AgentStreamEvent {
    /// Chegou texto estável.
    Text,
    /// Ferramenta mudou de estado.
    Tool,
    /// O adaptador pediu confirmação humana.
    InterruptRequested,
    /// A execução terminou.
    RunFinished,
}

impl AgentStreamEvent {
    /// O fragmento determinístico a regenerar.
    #[must_use]
    pub const fn fragment(self) -> AgentFragment {
        match self {
            Self::Text => AgentFragment::Transcript,
            Self::Tool => AgentFragment::ToolCard,
            Self::InterruptRequested => AgentFragment::Confirmation,
            Self::RunFinished => AgentFragment::Receipt,
        }
    }
}

/// Identificador opaco de uma confirmação, ligado à operação pelo adaptador.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ConfirmationId(String);

impl ConfirmationId {
    /// `Some` para 1–64 bytes em `[A-Za-z0-9._:-]`.
    #[must_use]
    pub fn try_new(value: impl Into<String>) -> Option<Self> {
        let value = value.into();
        if value.is_empty()
            || value.len() > 64
            || !value.bytes().all(|byte| {
                byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b':' | b'-')
            })
        {
            return None;
        }
        Some(Self(value))
    }

    /// O identificador sem interpretação.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Decisão da pessoa sobre a confirmação.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ConfirmationDecision {
    /// Aceitar o efeito nomeado.
    Accept,
    /// Recusar sem efeito.
    Reject,
}

impl ConfirmationDecision {
    /// O valor enviado pelo formulário.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Accept => "accept",
            Self::Reject => "reject",
        }
    }
}

/// Pedido tipado de confirmação; não é autorização.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConfirmationRequest {
    confirmation_id: ConfirmationId,
    decision: ConfirmationDecision,
}

impl ConfirmationRequest {
    /// Monta o pedido; o adaptador valida identidade e assurance.
    #[must_use]
    pub const fn new(confirmation_id: ConfirmationId, decision: ConfirmationDecision) -> Self {
        Self {
            confirmation_id,
            decision,
        }
    }

    /// A confirmação decidida.
    #[must_use]
    pub const fn confirmation_id(&self) -> &ConfirmationId {
        &self.confirmation_id
    }

    /// A decisão.
    #[must_use]
    pub const fn decision(&self) -> ConfirmationDecision {
        self.decision
    }
}

/// Resultado devolvido pelo caso de uso.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ConfirmationOutcome {
    /// Efeito aplicado pelo destino.
    Applied,
    /// Recusado pela pessoa.
    Rejected,
    /// Prazo vencido sem decisão.
    Expired,
}

impl ConfirmationOutcome {
    /// O token estável.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Applied => "applied",
            Self::Rejected => "rejected",
            Self::Expired => "expired",
        }
    }
}

/// Recibo determinístico da confirmação.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConfirmationResult {
    confirmation_id: ConfirmationId,
    outcome: ConfirmationOutcome,
}

impl ConfirmationResult {
    /// Recibo do caso de uso.
    #[must_use]
    pub const fn new(confirmation_id: ConfirmationId, outcome: ConfirmationOutcome) -> Self {
        Self {
            confirmation_id,
            outcome,
        }
    }

    /// A confirmação que produziu o recibo.
    #[must_use]
    pub const fn confirmation_id(&self) -> &ConfirmationId {
        &self.confirmation_id
    }

    /// O desfecho.
    #[must_use]
    pub const fn outcome(&self) -> ConfirmationOutcome {
        self.outcome
    }
}

/// Operação que aceita o efeito depois da confirmação humana.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ConfirmAgentEffect;

impl Operation for ConfirmAgentEffect {
    fn id(self) -> &'static str {
        "confirm-agent-effect"
    }
}

/// Operação que recusa o efeito sem aplicá-lo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CancelAgentEffect;

impl Operation for CancelAgentEffect {
    fn id(self) -> &'static str {
        "cancel-agent-effect"
    }
}

/// Formulário nativo de aceite/recusa, com CSRF e id opaco.
///
/// O aceite humano é verificado pelo adaptador; a view só emite os dois caminhos.
#[must_use]
pub fn confirmation_form(
    action: &Action<'_>,
    csrf: CsrfToken<'_>,
    confirmation_id: &ConfirmationId,
    accept: Text<'_>,
    reject: Text<'_>,
) -> Markup {
    let children = html! {
        input type="hidden" name="confirmation_id" value=(AttrVal::new(confirmation_id.as_str()));
        button type="submit" name="decision" value="accept" { (accept) }
        button type="submit" name="decision" value="reject" { (reject) }
    };
    Form::open(action, Method::Post(csrf), children)
}
