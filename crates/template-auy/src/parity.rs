//! Paridade de migração: bytes são automáticos; DOM é evidência do consumidor.

/// Modo de comparação.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParityMode {
    /// Comparação byte a byte.
    Bytes,
    /// Comparação de DOM normalizado, feita pelo consumidor.
    Dom,
}

/// Resultado observável.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParityOutcome {
    /// Idêntico.
    Equal,
    /// Divergente.
    Different,
    /// Exige medição humana/do consumidor.
    Manual,
}

/// Relatório de uma comparação.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParityReport {
    mode: ParityMode,
    outcome: ParityOutcome,
    detail: &'static str,
}

impl ParityReport {
    /// Modo usado.
    #[must_use]
    pub const fn mode(self) -> ParityMode {
        self.mode
    }

    /// Resultado.
    #[must_use]
    pub const fn outcome(self) -> ParityOutcome {
        self.outcome
    }

    /// Explicação curta, sem conteúdo do template.
    #[must_use]
    pub const fn detail(self) -> &'static str {
        self.detail
    }
}

/// Compara os bytes canônicos com o baseline congelado.
#[must_use]
pub fn compare_bytes(canonical: &str, baseline: &str) -> ParityReport {
    if canonical == baseline {
        ParityReport {
            mode: ParityMode::Bytes,
            outcome: ParityOutcome::Equal,
            detail: "bytes idênticos ao baseline",
        }
    } else {
        ParityReport {
            mode: ParityMode::Bytes,
            outcome: ParityOutcome::Different,
            detail: "bytes divergem; exige ADR de rota",
        }
    }
}

/// DOM normalizado não é decidido no crate: o consumidor mede e anexa evidência.
#[must_use]
pub const fn compare_dom() -> ParityReport {
    ParityReport {
        mode: ParityMode::Dom,
        outcome: ParityOutcome::Manual,
        detail: "DOM normalizado exige medição do consumidor",
    }
}
