//! Partial nomeado: o modelo de troca vem de `html-auy`, não de uma segunda engine.

pub use html_auy::{Partial, Swap};

use html_auy::{Id, Markup};

/// Nome fechado de um fragmento registrado.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PartialId(&'static str);

impl PartialId {
    /// Valida um nome curto: letra inicial, `[a-z0-9._-]`, até 64 bytes.
    #[must_use]
    pub fn new(id: &'static str) -> Option<Self> {
        let mut chars = id.chars();
        let first = chars.next()?;
        if !first.is_ascii_lowercase() || id.len() > 64 {
            return None;
        }
        if !chars.all(|ch| {
            ch.is_ascii_lowercase() || ch.is_ascii_digit() || matches!(ch, '.' | '_' | '-')
        }) {
            return None;
        }
        Some(Self(id))
    }

    /// Nome canônico.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        self.0
    }

    /// Transcrição do agente: mensagens como texto semântico escapado.
    pub const AGENT_TRANSCRIPT: Self = Self("agent.transcript");
    /// Cartão de ferramenta: operação, estado de domínio e resultado como dado.
    pub const AGENT_TOOL_CARD: Self = Self("agent.tool-card");
    /// Confirmação pendente de efeito consequente.
    pub const AGENT_CONFIRMATION: Self = Self("agent.confirmation");
    /// Citação: referência de fonte, sem abrir o conteúdo.
    pub const AGENT_CITATION: Self = Self("agent.citation");
    /// Recibo de execução concluída.
    pub const AGENT_RECEIPT: Self = Self("agent.receipt");
}

/// Gatilho que pede a atualização de um partial.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Trigger {
    /// Submissão de formulário.
    Submit,
    /// Carga inicial.
    Load,
    /// Entrada em viewport.
    Intersection,
}

/// Resposta parcial do servidor: markup, alvo, troca e foco/região viva.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartialResponse {
    id: PartialId,
    partial: Partial<'static>,
    live: Option<Id<'static>>,
}

impl PartialResponse {
    /// Envolve um `Partial` já composto.
    #[must_use]
    pub const fn new(id: PartialId, partial: Partial<'static>) -> Self {
        Self {
            id,
            partial,
            live: None,
        }
    }

    /// Aponta a região viva persistente que recebe o anúncio.
    #[must_use]
    pub fn live_region(mut self, id: Id<'static>) -> Self {
        self.live = Some(id);
        self
    }

    /// Nome do fragmento.
    #[must_use]
    pub const fn id(&self) -> PartialId {
        self.id
    }

    /// Modelo de troca.
    #[must_use]
    pub const fn partial(&self) -> &Partial<'static> {
        &self.partial
    }

    /// Região viva, quando declarada.
    #[must_use]
    pub const fn live(&self) -> Option<&Id<'static>> {
        self.live.as_ref()
    }

    /// Markup principal.
    #[must_use]
    pub const fn markup(&self) -> Option<&Markup> {
        self.partial.main().markup()
    }
}
