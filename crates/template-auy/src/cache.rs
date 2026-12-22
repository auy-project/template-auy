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
    /// Resposta que não pode ser armazenada em cache algum (upload, segredo efêmero).
    NoStore,
}

impl CacheClass {
    /// Valor de `Cache-Control` derivado.
    #[must_use]
    pub const fn cache_control(self) -> &'static str {
        match self {
            Self::Public | Self::PartialGet => "public, no-cache",
            Self::Private => "private, no-cache",
            Self::Mutation | Self::NoStore => "no-store",
        }
    }

    /// `true` quando a resposta pode usar `304`.
    #[must_use]
    pub const fn allows_304(self) -> bool {
        !matches!(self, Self::Mutation | Self::NoStore)
    }
}

/// Dimensões fechadas que podem entrar em `Vary`.
/// A ordem canônica é a ordem de declaração deste enum; `Vary` não é
/// ordenado alfabeticamente pelo nome do header.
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

/// Fonte CSP validada: `'self'`, `'none'`, hash ou nonce.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct CspSource(String);

impl CspSource {
    /// Aceita `'self'`, `'none'`, `'sha256-…'`, `'sha384-…'` ou `'nonce-…'`.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let inner = text.strip_prefix('\'')?.strip_suffix('\'')?;
        let valid = if inner == "self" || inner == "none" {
            true
        } else if let Some(digest) = inner.strip_prefix("sha256-") {
            valid_digest(digest, 44)
        } else if let Some(digest) = inner.strip_prefix("sha384-") {
            valid_digest(digest, 64)
        } else if let Some(nonce) = inner.strip_prefix("nonce-") {
            !nonce.is_empty()
                && nonce.chars().all(|ch| {
                    ch.is_ascii_alphanumeric() || matches!(ch, '+' | '/' | '-' | '_' | '=')
                })
        } else {
            false
        };
        if valid {
            Some(Self(String::from(text)))
        } else {
            None
        }
    }

    /// A fonte como vai no header.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

fn valid_digest(digest: &str, length: usize) -> bool {
    digest.len() == length
        && digest
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'/' | b'='))
}

/// CSP estática: fontes validadas por diretiva, sem nonce implícito.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CspPlan {
    script_src: Vec<CspSource>,
    style_src: Vec<CspSource>,
    object_src: Vec<CspSource>,
    base_uri: Vec<CspSource>,
}

impl CspPlan {
    /// Política fechada para HTML público/cacheável.
    #[must_use]
    pub fn self_only() -> Self {
        Self {
            script_src: alloc::vec![literal("'self'")],
            style_src: alloc::vec![literal("'self'")],
            object_src: alloc::vec![literal("'none'")],
            base_uri: alloc::vec![literal("'none'")],
        }
    }

    /// Acrescenta uma fonte a `script-src`.
    #[must_use]
    pub fn script(mut self, source: CspSource) -> Self {
        add(&mut self.script_src, source);
        self
    }

    /// Acrescenta uma fonte a `style-src`.
    #[must_use]
    pub fn style(mut self, source: CspSource) -> Self {
        add(&mut self.style_src, source);
        self
    }

    /// Acrescenta uma fonte a `object-src`.
    #[must_use]
    pub fn object(mut self, source: CspSource) -> Self {
        add(&mut self.object_src, source);
        self
    }

    /// Acrescenta uma fonte a `base-uri`.
    #[must_use]
    pub fn base_uri(mut self, source: CspSource) -> Self {
        add(&mut self.base_uri, source);
        self
    }

    /// Header serializado; diretiva vazia vira `'none'`.
    #[must_use]
    pub fn header(&self) -> String {
        let mut out = String::new();
        write_directive(&mut out, "script-src", &self.script_src);
        out.push_str("; ");
        write_directive(&mut out, "style-src", &self.style_src);
        out.push_str("; ");
        write_directive(&mut out, "object-src", &self.object_src);
        out.push_str("; ");
        write_directive(&mut out, "base-uri", &self.base_uri);
        out
    }
}

fn literal(text: &str) -> CspSource {
    CspSource(String::from(text))
}

fn add(sources: &mut Vec<CspSource>, source: CspSource) {
    if source.as_str() == "'none'" {
        sources.clear();
        return;
    }
    sources.retain(|item| item.as_str() != "'none'");
    if !sources.contains(&source) {
        sources.push(source);
    }
}

fn write_directive(out: &mut String, name: &str, sources: &[CspSource]) {
    out.push_str(name);
    out.push(' ');
    if sources.is_empty() {
        out.push_str("'none'");
        return;
    }
    for (index, source) in sources.iter().enumerate() {
        if index != 0 {
            out.push(' ');
        }
        out.push_str(source.as_str());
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

    /// Remove uma dimensão de `Vary`.
    ///
    /// Use quando outra camada (o Caddy com `encode`) já é dona de
    /// `Accept-Encoding`; remover dimensão inexistente é no-op.
    #[must_use]
    pub fn without_vary(mut self, key: VaryKey) -> Self {
        self.vary.retain(|item| *item != key);
        self
    }

    /// Substitui a CSP estática.
    #[must_use]
    pub fn csp(mut self, csp: CspPlan) -> Self {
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
    pub const fn csp_plan(&self) -> &CspPlan {
        &self.csp
    }
}
