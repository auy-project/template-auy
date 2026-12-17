//! Relatório e erros do importador: códigos fechados, contagens e legado.

use core::fmt;

use html_auy::legacy::{LegacyKind, LegacyReport};
use std::string::{String, ToString};
use std::vec::Vec;
use template_auy::{CspPlan, CspSource};

/// O que aconteceu com um nó ou atributo.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ImportAction {
    /// Entrou no markup.
    Kept,
    /// O invólucro saiu; os filhos entraram.
    Unwrapped,
    /// Não entrou.
    Dropped,
    /// Entrou pela porta legada explícita.
    Legacy,
    /// O limite de profundidade ou de nós cortou o restante.
    Truncated,
}

impl ImportAction {
    /// Nome estável para relatório.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Kept => "kept",
            Self::Unwrapped => "unwrapped",
            Self::Dropped => "dropped",
            Self::Legacy => "legacy",
            Self::Truncated => "truncated",
        }
    }
}

/// Aviso agregado sobre um elemento ou atributo.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImportWarning {
    code: &'static str,
    element: String,
    action: ImportAction,
    hint: &'static str,
}

impl ImportWarning {
    /// Código fechado.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        self.code
    }

    /// Elemento ou `elemento[atributo]`.
    #[must_use]
    pub fn element(&self) -> &str {
        &self.element
    }

    /// Ação aplicada.
    #[must_use]
    pub const fn action(&self) -> ImportAction {
        self.action
    }

    /// Próximo passo.
    #[must_use]
    pub const fn hint(&self) -> &'static str {
        self.hint
    }
}

/// Resultado acumulado de uma importação.
#[derive(Debug)]
pub struct ImportReport {
    warnings: Vec<ImportWarning>,
    seen: Vec<(String, String)>,
    kept: usize,
    unwrapped: usize,
    dropped: usize,
    truncated: bool,
    legacy: LegacyReport,
}

impl ImportReport {
    pub(crate) const fn new() -> Self {
        Self {
            warnings: Vec::new(),
            seen: Vec::new(),
            kept: 0,
            unwrapped: 0,
            dropped: 0,
            truncated: false,
            legacy: LegacyReport::new(),
        }
    }

    /// Avisos únicos, na ordem do documento.
    #[must_use]
    pub fn warnings(&self) -> &[ImportWarning] {
        &self.warnings
    }

    /// Nós e atributos que entraram.
    #[must_use]
    pub const fn kept(&self) -> usize {
        self.kept
    }

    /// Invólucros removidos mantendo filhos.
    #[must_use]
    pub const fn unwrapped(&self) -> usize {
        self.unwrapped
    }

    /// Nós ou atributos descartados.
    #[must_use]
    pub const fn dropped(&self) -> usize {
        self.dropped
    }

    /// `true` quando um limite cortou o restante.
    #[must_use]
    pub const fn truncated(&self) -> bool {
        self.truncated
    }

    /// Inline mantido pela porta legada.
    #[must_use]
    pub const fn legacy(&self) -> &LegacyReport {
        &self.legacy
    }

    /// Fontes CSP dos inline mantidos.
    pub fn csp_sources(&self) -> impl Iterator<Item = &str> + '_ {
        self.legacy.csp_sources()
    }

    /// CSP que cobre os inline mantidos: hash ou nonce por tipo de conteúdo.
    #[must_use]
    pub fn csp_plan(&self) -> CspPlan {
        let mut plan = CspPlan::self_only();
        for warning in self.legacy.warnings() {
            let source = warning.csp().and_then(CspSource::parse).or_else(|| {
                warning
                    .nonce()
                    .and_then(|nonce| CspSource::parse(&format!("'nonce-{nonce}'")))
            });
            let Some(source) = source else {
                continue;
            };
            plan = match warning.kind() {
                LegacyKind::Script => plan.script(source),
                LegacyKind::Style | LegacyKind::StyleAttribute => plan.style(source),
            };
        }
        plan
    }

    /// `true` quando nada foi descartado, desembrulhado ou truncado e não há legado.
    #[must_use]
    pub const fn is_lossless(&self) -> bool {
        self.warnings.is_empty()
    }

    pub(crate) fn record(
        &mut self,
        code: &'static str,
        element: &str,
        action: ImportAction,
        hint: &'static str,
    ) {
        match action {
            ImportAction::Kept | ImportAction::Legacy => {
                self.kept = self.kept.saturating_add(1);
            }
            ImportAction::Unwrapped => self.unwrapped = self.unwrapped.saturating_add(1),
            ImportAction::Dropped => self.dropped = self.dropped.saturating_add(1),
            ImportAction::Truncated => {
                self.truncated = true;
                self.dropped = self.dropped.saturating_add(1);
            }
        }
        let key = (code.to_string(), element.to_string());
        if self.seen.contains(&key) {
            return;
        }
        self.seen.push(key);
        self.warnings.push(ImportWarning {
            code,
            element: element.to_string(),
            action,
            hint,
        });
    }

    pub(crate) const fn legacy_mut(&mut self) -> &mut LegacyReport {
        &mut self.legacy
    }
}

/// Erro estruturado: código fechado, sem conteúdo do chamador.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ImportError {
    code: &'static str,
    message: &'static str,
    hint: &'static str,
}

impl ImportError {
    pub(crate) const fn parse() -> Self {
        Self {
            code: "import.parse.failed",
            message: "O HTML legado não pôde ser lido.",
            hint: "Verifique a codificação e o tamanho da entrada.",
        }
    }

    pub(crate) const fn dom() -> Self {
        Self {
            code: "import.dom.borrow",
            message: "A árvore do parser não pôde ser percorrida.",
            hint: "Reporte o documento que reproduz; o parser não deve falhar aqui.",
        }
    }

    pub(crate) const fn unsupported() -> Self {
        Self {
            code: "import.element.unsupported",
            message: "A política estrita encontrou um elemento não mapeado.",
            hint: "Use UnknownElement::Unwrap ou Drop para migrar e ler o relatório.",
        }
    }

    /// Código fechado.
    #[must_use]
    pub const fn code(self) -> &'static str {
        self.code
    }

    /// Mensagem estável.
    #[must_use]
    pub const fn message(self) -> &'static str {
        self.message
    }

    /// Próximo passo.
    #[must_use]
    pub const fn hint(self) -> &'static str {
        self.hint
    }
}

impl fmt::Display for ImportError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}: {}", self.code, self.message)
    }
}

impl std::error::Error for ImportError {}
