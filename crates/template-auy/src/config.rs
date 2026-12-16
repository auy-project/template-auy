//! Configuração da view resolvida no composition root: só valores, nunca estrutura.

use html_auy::Lang;

/// Tema escolhido antes da primeira pintura.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Theme {
    /// Tema claro.
    Light,
    /// Tema escuro.
    Dark,
}

impl Theme {
    /// Todos os temas, na ordem canônica.
    pub const ALL: [Self; 2] = [Self::Light, Self::Dark];

    /// Token estável do valor.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }
}

/// Contraste preferido pelo leitor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Contrast {
    /// Contraste padrão.
    Normal,
    /// Contraste reforçado.
    More,
    /// Contraste reduzido.
    Less,
}

impl Contrast {
    /// Todos os valores, na ordem canônica.
    pub const ALL: [Self; 3] = [Self::Normal, Self::More, Self::Less];

    /// Token estável do valor.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::More => "more",
            Self::Less => "less",
        }
    }
}

/// Preferência de movimento.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Motion {
    /// Animação completa.
    Full,
    /// Movimento reduzido.
    Reduced,
}

impl Motion {
    /// Todos os valores, na ordem canônica.
    pub const ALL: [Self; 2] = [Self::Full, Self::Reduced];

    /// Token estável do valor.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Full => "full",
            Self::Reduced => "reduced",
        }
    }
}

/// Escala de texto escolhida pelo leitor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextScale {
    /// Texto compacto.
    Compact,
    /// Texto padrão.
    Normal,
    /// Texto ampliado.
    Large,
}

impl TextScale {
    /// Todos os valores, na ordem canônica.
    pub const ALL: [Self; 3] = [Self::Compact, Self::Normal, Self::Large];

    /// Token estável do valor.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Compact => "compact",
            Self::Normal => "normal",
            Self::Large => "large",
        }
    }
}

/// Configuração já resolvida: o template recebe valores imutáveis, não features.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ViewConfig {
    /// Idioma do documento.
    pub lang: Lang,
    /// Tema.
    pub theme: Theme,
    /// Contraste.
    pub contrast: Contrast,
    /// Movimento.
    pub motion: Motion,
    /// Escala de texto.
    pub text_scale: TextScale,
}

impl ViewConfig {
    /// Configuração com os valores padrão e o idioma dado.
    #[must_use]
    pub const fn new(lang: Lang) -> Self {
        Self {
            lang,
            theme: Theme::Light,
            contrast: Contrast::Normal,
            motion: Motion::Full,
            text_scale: TextScale::Normal,
        }
    }

    /// Troca o idioma.
    #[must_use]
    pub const fn lang(mut self, lang: Lang) -> Self {
        self.lang = lang;
        self
    }

    /// Troca o tema.
    #[must_use]
    pub const fn theme(mut self, theme: Theme) -> Self {
        self.theme = theme;
        self
    }

    /// Troca o contraste.
    #[must_use]
    pub const fn contrast(mut self, contrast: Contrast) -> Self {
        self.contrast = contrast;
        self
    }

    /// Troca a preferência de movimento.
    #[must_use]
    pub const fn motion(mut self, motion: Motion) -> Self {
        self.motion = motion;
        self
    }

    /// Troca a escala de texto.
    #[must_use]
    pub const fn text_scale(mut self, text_scale: TextScale) -> Self {
        self.text_scale = text_scale;
        self
    }
}

impl Default for ViewConfig {
    fn default() -> Self {
        Self::new(Lang::EN)
    }
}
