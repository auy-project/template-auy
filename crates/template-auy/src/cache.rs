//! Cache, ETag e CSP como metadados: a view não escreve headers.

use alloc::string::String;
use alloc::vec::Vec;

/// Classe de resposta que o adaptador traduz em `Cache-Control`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CacheClass {
    /// Página pública, revalidável por ETag.
    Public,
    /// Página autenticada ou formulário.
    Private,
    /// Fragmento GET cacheável por partial + contexto fechado.
    PartialGet,
    /// Mutação: sem cache público; `303` por padrão.
    Mutation,
}

impl CacheClass {
    /// Valor de `Cache-Control` derivado.
    #[must_use]
    pub const fn cache_control(self) -> &'static str {
        match self {
            Self::Public | Self::PartialGet => "public, no-cache",
            Self::Private => "private, no-cache",
            Self::Mutation => "no-store",
        }
    }

    /// `true` quando a resposta pode usar `304`.
    #[must_use]
    pub const fn allows_304(self) -> bool {
        !matches!(self, Self::Mutation)
    }
}

/// Dimensões fechadas que podem entrar em `Vary`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum VaryKey {
    /// `Accept-Encoding`.
    AcceptEncoding,
    /// Versão da configuração resolvida no root.
    ConfigVersion,
    /// Idioma da superfície.
    Locale,
    /// Tema escolhido.
    Theme,
    /// Preferência de contraste.
    Contrast,
    /// Preferência de movimento.
    Motion,
    /// Escala de texto.
    TextScale,
}

impl VaryKey {
    /// Nome do header.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::AcceptEncoding => "Accept-Encoding",
            Self::ConfigVersion => "X-Auy-Config-Version",
            Self::Locale => "Accept-Language",
            Self::Theme => "Sec-CH-Prefers-Color-Scheme",
            Self::Contrast => "Sec-CH-Prefers-Contrast",
            Self::Motion => "Sec-CH-Prefers-Reduced-Motion",
            Self::TextScale => "X-Auy-Text-Scale",
        }
    }
}

/// ETag já calculado sobre os bytes canônicos.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Sha256(String);

impl Sha256 {
    /// Aceita exatamente 64 dígitos hex minúsculos.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        if text.len() != 64
            || !text
                .as_bytes()
                .iter()
                .all(|byte| byte.is_ascii_digit() || matches!(byte, b'a'..=b'f'))
        {
            return None;
        }
        Some(Self(String::from(text)))
    }

    /// Representação hexadecimal.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// CSP estática, sem nonce por requisição.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CspPlan {
    script_src: &'static str,
    style_src: &'static str,
    object_src: &'static str,
    base_uri: &'static str,
}

impl CspPlan {
    /// Política fechada para HTML público/cacheável.
    #[must_use]
    pub const fn self_only() -> Self {
        Self {
            script_src: "'self'",
            style_src: "'self'",
            object_src: "'none'",
            base_uri: "'none'",
        }
    }

    /// Header serializado; nunca inclui nonce.
    #[must_use]
    pub fn header(self) -> String {
        let mut out = String::new();
        out.push_str("script-src ");
        out.push_str(self.script_src);
        out.push_str("; style-src ");
        out.push_str(self.style_src);
        out.push_str("; object-src ");
        out.push_str(self.object_src);
        out.push_str("; base-uri ");
        out.push_str(self.base_uri);
        out
    }
}

/// Plano de cache derivado do artefato.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CachePlan {
    class: CacheClass,
    etag: Sha256,
    vary: Vec<VaryKey>,
    csp: CspPlan,
}

impl CachePlan {
    /// Plano com `Vary: Accept-Encoding` e CSP self-only.
    #[must_use]
    pub fn new(class: CacheClass, etag: Sha256) -> Self {
        Self {
            class,
            etag,
            vary: alloc::vec![VaryKey::AcceptEncoding],
            csp: CspPlan::self_only(),
        }
    }

    /// Acrescenta uma dimensão de `Vary`, sem repetição e em ordem estável.
    #[must_use]
    pub fn vary(mut self, key: VaryKey) -> Self {
        if !self.vary.contains(&key) {
            self.vary.push(key);
            self.vary.sort();
        }
        self
    }

    /// Substitui a CSP estática.
    #[must_use]
    pub const fn csp(mut self, csp: CspPlan) -> Self {
        self.csp = csp;
        self
    }

    /// Classe de cache.
    #[must_use]
    pub const fn class(&self) -> CacheClass {
        self.class
    }

    /// ETag dos bytes canônicos.
    #[must_use]
    pub const fn etag(&self) -> &Sha256 {
        &self.etag
    }

    /// Dimensões de `Vary`.
    #[must_use]
    pub fn vary_keys(&self) -> &[VaryKey] {
        &self.vary
    }

    /// Valor de `Vary`.
    #[must_use]
    pub fn vary_header(&self) -> String {
        let mut out = String::new();
        for (index, key) in self.vary.iter().enumerate() {
            if index != 0 {
                out.push_str(", ");
            }
            out.push_str(key.as_str());
        }
        out
    }

    /// CSP estática.
    #[must_use]
    pub const fn csp_plan(&self) -> CspPlan {
        self.csp
    }
}
