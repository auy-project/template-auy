//! Artefato de saída: markup canônico mais metadados que o adaptador publica.

use alloc::vec::Vec;

use html_auy::{ExternalUrl, Href, Lang, Markup, Page};

use crate::asset::AssetPlan;
use crate::asset::StrictPlan;
use crate::cache::CachePlan;
use crate::partial::PartialResponse;

/// Alternativa de idioma ordenada por `lang`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AlternateLink {
    lang: Lang,
    href: ExternalUrl<'static>,
}

impl AlternateLink {
    /// Par `hreflang` + URL absoluta.
    #[must_use]
    pub const fn new(lang: Lang, href: ExternalUrl<'static>) -> Self {
        Self { lang, href }
    }

    /// Idioma.
    #[must_use]
    pub const fn lang(&self) -> Lang {
        self.lang
    }

    /// URL absoluta.
    #[must_use]
    pub const fn href(&self) -> ExternalUrl<'static> {
        self.href
    }
}

/// Dados de SEO determinísticos; `@graph` é versionado no consumidor.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SeoData {
    canonical: Option<Href<'static>>,
    alternates: Vec<AlternateLink>,
    graph_version: Option<&'static str>,
}

impl SeoData {
    /// Sem dados.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            canonical: None,
            alternates: Vec::new(),
            graph_version: None,
        }
    }

    /// Define canonical.
    #[must_use]
    pub fn canonical(mut self, href: Href<'static>) -> Self {
        self.canonical = Some(href);
        self
    }

    /// Acrescenta alternativa; duplicata de idioma é ignorada.
    #[must_use]
    pub fn alternate(mut self, link: AlternateLink) -> Self {
        if !self.alternates.iter().any(|item| item.lang == link.lang) {
            self.alternates.push(link);
            self.alternates
                .sort_by(|left, right| left.lang.as_str().cmp(right.lang.as_str()));
        }
        self
    }

    /// Versão do `@graph` publicada pelo consumidor.
    #[must_use]
    pub const fn graph_version(mut self, version: &'static str) -> Self {
        self.graph_version = Some(version);
        self
    }

    /// Canonical, quando declarado.
    #[must_use]
    pub const fn canonical_href(&self) -> Option<&Href<'static>> {
        self.canonical.as_ref()
    }

    /// Alternativas em ordem de idioma.
    #[must_use]
    pub fn alternates(&self) -> &[AlternateLink] {
        &self.alternates
    }

    /// Versão do grafo.
    #[must_use]
    pub const fn graph(&self) -> Option<&'static str> {
        self.graph_version
    }
}

/// Resultado completo de uma view: bytes e metadados.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rendered {
    markup: Markup,
    cache: CachePlan,
    assets: AssetPlan<StrictPlan>,
    seo: SeoData,
    partial: Option<PartialResponse>,
}

impl Rendered {
    /// Monta o artefato.
    #[must_use]
    pub const fn new(
        markup: Markup,
        cache: CachePlan,
        assets: AssetPlan<StrictPlan>,
        seo: SeoData,
    ) -> Self {
        Self {
            markup,
            cache,
            assets,
            seo,
            partial: None,
        }
    }

    /// Documento completo a partir do `Page` canônico.
    #[must_use]
    pub fn from_page(
        page: Page,
        cache: CachePlan,
        assets: AssetPlan<StrictPlan>,
        seo: SeoData,
    ) -> Self {
        Self::new(page.into_markup(), cache, assets, seo)
    }

    /// Anexa a resposta parcial, quando a view é um fragmento.
    #[must_use]
    pub fn partial(mut self, partial: PartialResponse) -> Self {
        self.partial = Some(partial);
        self
    }

    /// Bytes canônicos.
    #[must_use]
    pub const fn markup(&self) -> &Markup {
        &self.markup
    }

    /// Plano de cache.
    #[must_use]
    pub const fn cache(&self) -> &CachePlan {
        &self.cache
    }

    /// Plano de assets estrito.
    #[must_use]
    pub const fn assets(&self) -> &AssetPlan<StrictPlan> {
        &self.assets
    }

    /// Dados de SEO.
    #[must_use]
    pub const fn seo(&self) -> &SeoData {
        &self.seo
    }

    /// Partial anexado.
    #[must_use]
    pub const fn partial_response(&self) -> Option<&PartialResponse> {
        self.partial.as_ref()
    }
}
