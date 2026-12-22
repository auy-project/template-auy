//! Metadados determinísticos que acompanham o `Markup` de uma view.

use html_auy::{AssetKey, Markup};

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

/// Posição do asset no documento.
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

/// Asset lógico declarado pela view; a URL é resolvida no composition root.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AssetMeta {
    /// Chave no manifesto do consumidor.
    pub key: AssetKey<'static>,
    /// Posição no documento.
    pub position: AssetPosition,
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
    /// Quantidade de elementos `h1` literais na AST da view.
    ///
    /// É um metadado de composição: `TemplatePage` recusa mais de um `h1` no `main`,
    /// recusa `h1` em regiões e só transfere a posse do título ao shell quando o
    /// `main` declara exatamente um. Componentes dinâmicos continuam sujeitos ao
    /// `audit` do documento final.
    pub h1_count: usize,
}

impl View {
    /// `true` quando a view declara exatamente um `h1`.
    #[must_use]
    pub const fn has_single_h1(&self) -> bool {
        self.h1_count == 1
    }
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
