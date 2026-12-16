//! Operações, caminhos e permissões: metadados fechados, nunca autoridade.

use html_auy::{Method, Swap};

use crate::partial::PartialId;

/// Operação nomeada pelo consumidor.
pub trait Operation {
    /// Id canônico no registro fechado.
    fn id(self) -> &'static str;
}

/// Caminho já registrado pelo consumidor/adaptador.
pub trait Path {
    /// Caminho emitido.
    fn as_str(&self) -> &'static str;
}

/// Permissão exigida por uma operação; quem decide é o middleware.
pub trait Permission {
    /// Id da permissão.
    fn id(self) -> &'static str;
}

/// Ligação tipada entre operação, método, partial e troca.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Action {
    operation: &'static str,
    method: Method<'static>,
    partial: Option<PartialId>,
    swap: Swap,
}

impl Action {
    /// Ação sem partial: o adaptador responde página inteira ou `303`.
    #[must_use]
    pub fn new(operation: impl Operation, method: Method<'static>) -> Self {
        Self {
            operation: operation.id(),
            method,
            partial: None,
            swap: Swap::None,
        }
    }

    /// Ação que atualiza um partial nomeado.
    #[must_use]
    pub const fn partial(mut self, partial: PartialId, swap: Swap) -> Self {
        self.partial = Some(partial);
        self.swap = swap;
        self
    }

    /// Id da operação.
    #[must_use]
    pub const fn operation_id(self) -> &'static str {
        self.operation
    }

    /// Método fechado; `Post`/`Put`/`Patch`/`Delete` carregam o CSRF.
    #[must_use]
    pub const fn method(self) -> Method<'static> {
        self.method
    }

    /// Partial atualizado, quando há.
    #[must_use]
    pub const fn partial_id(self) -> Option<PartialId> {
        self.partial
    }

    /// Estratégia de troca; `None` não troca o alvo.
    #[must_use]
    pub const fn swap(self) -> Swap {
        self.swap
    }
}

/// Chamada executada no servidor, com entrada e saída tipadas.
pub trait ServerFn<In, Out> {
    /// Erro do domínio; a view não o converte em texto livre.
    type Error;

    /// Executa a operação.
    ///
    /// # Errors
    /// Propaga o erro do domínio sem alteração.
    fn call(input: In) -> Result<Out, Self::Error>;
}
