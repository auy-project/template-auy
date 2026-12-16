//! Estado em memória: o dado muda por request, a forma compilada não.

use std::sync::{Arc, Mutex, MutexGuard};

/// Item exibido pela tabela e alterado por formulário.
#[derive(Clone, Debug)]
pub struct Item {
    /// Nome digitado.
    pub name: String,
    /// Quantidade.
    pub qty: u32,
    /// Item ativo.
    pub active: bool,
}

/// Estado compartilhado do ambiente de prova.
#[derive(Debug, Default)]
pub struct AppState {
    counter: i64,
    items: Vec<Item>,
}

impl AppState {
    /// Estado inicial com itens de demonstração.
    #[must_use]
    pub fn new() -> Self {
        let mut state = Self::default();
        for (name, qty, active) in [
            ("Parafuso", 12, true),
            ("Porca", 30, true),
            ("Arruela", 8, false),
        ] {
            state.push(name, qty, active);
        }
        state
    }

    /// Contador incrementado por partial.
    pub const fn counter(&self) -> i64 {
        self.counter
    }

    /// Incrementa o contador e devolve o novo valor.
    pub fn increment(&mut self) -> i64 {
        self.counter = self.counter.saturating_add(1);
        self.counter
    }

    /// Itens atuais.
    #[must_use]
    pub fn items(&self) -> &[Item] {
        &self.items
    }

    /// Adiciona um item.
    pub fn add(&mut self, name: &str, qty: u32) {
        self.items.push(Item {
            name: String::from(name),
            qty,
            active: true,
        });
    }

    fn push(&mut self, name: &str, qty: u32, active: bool) {
        self.items.push(Item {
            name: String::from(name),
            qty,
            active,
        });
    }
}

/// Estado compartilhado entre conexões.
pub type Shared = Arc<Mutex<AppState>>;

/// Trava o estado mesmo se uma thread anterior entrou em panic.
pub fn lock(state: &Shared) -> MutexGuard<'_, AppState> {
    match state.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    }
}
