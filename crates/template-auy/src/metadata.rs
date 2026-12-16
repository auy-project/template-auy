//! Metadados determinísticos que acompanham o `Markup` de uma view.

use crate::slot::SlotMeta;
use html_auy::Markup;

/// Operação declarada na view; metadado, nunca autoridade.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperationMeta {
    /// Id no registro fechado do consumidor.
    pub id: &'static str,
    /// Método HTTP declarado.
    pub method: &'static str,
    /// Partial regenerado, quando há.
    pub partial: Option<&'static str>,
}

/// Asset lógico declarado pela view; a URL é resolvida no composition root.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AssetMeta {
    /// Chave no manifesto do consumidor.
    pub key: &'static str,
    /// Posição de documento (`head`/`body_end`).
    pub position: &'static str,
}

/// Resultado de `view!`: bytes canônicos mais metadados na ordem da AST.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct View {
    /// HTML canônico produzido por `html-auy`.
    pub markup: Markup,
    /// Operações declaradas.
    pub operations: &'static [OperationMeta],
    /// Assets declarados e deduplicados por chave.
    pub assets: &'static [AssetMeta],
    /// Slots declarados e deduplicados por nome.
    pub slots: &'static [SlotMeta],
}

impl View {
    /// O HTML como texto.
    #[must_use]
    pub fn as_str(&self) -> &str {
        self.markup.as_str()
    }

    /// Consome a view e devolve o `Markup`.
    #[must_use]
    pub fn into_markup(self) -> Markup {
        self.markup
    }
}
