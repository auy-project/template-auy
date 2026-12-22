//! Formulário nativo: método fechado e CSRF moram no tipo de `html-auy`.

pub use html_auy::{CsrfToken, Form, Method, SubmitKey, UploadMethod};

/// Campo CSRF já renderizado pelo shell ou pelo adaptador.
///
/// `Form::open` emite o campo oculto `_token`; este tipo só carrega o token decidido
/// para quem precisa compor o campo fora do formulário.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CsrfField<'a>(CsrfToken<'a>);

impl<'a> CsrfField<'a> {
    /// Envolve um token não vazio.
    #[must_use]
    pub const fn new(token: CsrfToken<'a>) -> Self {
        Self(token)
    }

    /// Valor do campo.
    #[must_use]
    pub const fn as_str(&self) -> &'a str {
        self.0.as_str()
    }
}
