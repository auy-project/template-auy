//! Importador de migração: HTML legado vira `View` tipada com relatório.
//!
//! Este crate é ferramenta, não núcleo: ele é o único ponto do workspace que conhece um
//! parser HTML de terceiro. A saída é sempre `html_auy::Markup`, construída por `html!`;
//! tags e atributos fora da allowlist são descartados e reportados, nunca reemitidos.
//!
//! ```no_run
//! use template_auy_import::Importer;
//!
//! let imported = Importer::new().import("<p>Olá</p>")?;
//! assert!(imported.report().is_lossless());
//! # Ok::<(), template_auy_import::ImportError>(())
//! ```

mod attributes;
mod convert;
mod report;

use html_auy::{ExternalUrl, Href, LUrl, Lang, Text, View};
use template_auy::{AssetPlan, CachePlan, Rendered, SeoData, StrictPlan};

pub use report::{ImportAction, ImportError, ImportReport, ImportWarning};

/// Como tratar um elemento que o importador não mapeia.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnknownElement {
    /// Mantém os filhos e descarta o invólucro, com aviso.
    Unwrap,
    /// Descarta o elemento e os filhos, com aviso.
    Drop,
    /// Falha com [`ImportError`].
    Error,
}

impl UnknownElement {
    /// Nome estável para relatório.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Unwrap => "unwrap",
            Self::Drop => "drop",
            Self::Error => "error",
        }
    }
}

/// Limites e política de elementos desconhecidos.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ImportPolicy {
    unknown: UnknownElement,
    max_depth: usize,
    max_nodes: usize,
}

impl ImportPolicy {
    /// Padrão: desconhecidos desembrulhados, profundidade 256, 100 mil nós.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            unknown: UnknownElement::Unwrap,
            max_depth: 256,
            max_nodes: 100_000,
        }
    }

    /// Define o tratamento de desconhecidos.
    #[must_use]
    pub const fn unknown(mut self, value: UnknownElement) -> Self {
        self.unknown = value;
        self
    }

    /// Teto de aninhamento; o excesso é truncado e reportado.
    #[must_use]
    pub const fn max_depth(mut self, value: usize) -> Self {
        self.max_depth = value;
        self
    }

    /// Teto de nós visitados; o excesso é truncado e reportado.
    #[must_use]
    pub const fn max_nodes(mut self, value: usize) -> Self {
        self.max_nodes = value;
        self
    }

    /// Tratamento de desconhecidos.
    #[must_use]
    pub const fn get_unknown(&self) -> UnknownElement {
        self.unknown
    }

    /// Teto de aninhamento.
    #[must_use]
    pub const fn get_max_depth(&self) -> usize {
        self.max_depth
    }

    /// Teto de nós.
    #[must_use]
    pub const fn get_max_nodes(&self) -> usize {
        self.max_nodes
    }
}

impl Default for ImportPolicy {
    fn default() -> Self {
        Self::new()
    }
}

/// Dados do documento legado, já validados como valores tipados.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ImportMetadata {
    title: Option<String>,
    lang: Option<Lang>,
    description: Option<String>,
    canonical: Option<String>,
}

impl ImportMetadata {
    pub(crate) const fn new() -> Self {
        Self {
            title: None,
            lang: None,
            description: None,
            canonical: None,
        }
    }

    /// Título do documento.
    #[must_use]
    pub fn title(&self) -> Option<Text<'_>> {
        self.title.as_deref().map(Text::new)
    }

    /// Idioma declarado em `<html lang>`.
    #[must_use]
    pub const fn lang(&self) -> Option<Lang> {
        self.lang
    }

    /// Descrição de `<meta name="description">`.
    #[must_use]
    pub fn description(&self) -> Option<Text<'_>> {
        self.description.as_deref().map(Text::new)
    }

    /// Canonical validado, interno ou externo.
    #[must_use]
    pub fn canonical(&self) -> Option<Href<'_>> {
        self.canonical.as_deref().and_then(parse_href)
    }
}

/// Resultado selado do importador: `View` tipada, metadados e relatório.
#[derive(Debug)]
pub struct Imported {
    view: View,
    metadata: ImportMetadata,
    report: ImportReport,
}

impl Imported {
    pub(crate) const fn new(view: View, metadata: ImportMetadata, report: ImportReport) -> Self {
        Self {
            view,
            metadata,
            report,
        }
    }

    /// A view importada.
    #[must_use]
    pub const fn view(&self) -> &View {
        &self.view
    }

    /// Metadados do documento.
    #[must_use]
    pub const fn metadata(&self) -> &ImportMetadata {
        &self.metadata
    }

    /// Relatório do que entrou, saiu ou foi truncado.
    #[must_use]
    pub const fn report(&self) -> &ImportReport {
        &self.report
    }

    /// Separa as partes.
    #[must_use]
    pub fn into_parts(self) -> (View, ImportMetadata, ImportReport) {
        (self.view, self.metadata, self.report)
    }

    /// Liga a view importada ao plano de cache, assets e SEO de `template-auy`.
    #[must_use]
    pub fn into_rendered(
        self,
        cache: CachePlan,
        assets: AssetPlan<StrictPlan>,
        seo: SeoData,
    ) -> Rendered {
        Rendered::new(self.view.main().clone(), cache, assets, seo)
    }
}

/// Ponto de entrada: política de importação e porta legada opcional.
#[derive(Clone, Debug, Default)]
pub struct Importer {
    policy: ImportPolicy,
    legacy: Option<html_auy::legacy::LegacyPolicy>,
}

impl Importer {
    /// Importador com a política padrão e sem inline legado.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            policy: ImportPolicy::new(),
            legacy: None,
        }
    }

    /// Substitui a política.
    #[must_use]
    pub const fn policy(mut self, value: ImportPolicy) -> Self {
        self.policy = value;
        self
    }

    /// Autoriza inline legado com uma política explícita.
    #[must_use]
    pub fn legacy(mut self, value: html_auy::legacy::LegacyPolicy) -> Self {
        self.legacy = Some(value);
        self
    }

    /// Política atual.
    #[must_use]
    pub const fn get_policy(&self) -> ImportPolicy {
        self.policy
    }

    /// Política legada, quando declarada.
    #[must_use]
    pub const fn legacy_policy(&self) -> Option<&html_auy::legacy::LegacyPolicy> {
        self.legacy.as_ref()
    }

    /// Importa o HTML.
    ///
    /// # Errors
    /// [`ImportError`] quando o parser falha, a árvore não pode ser lida ou a política
    /// estrita encontra um elemento não mapeado.
    pub fn import(&self, source: &str) -> Result<Imported, ImportError> {
        convert::run(self, source)
    }
}

pub(crate) fn parse_href(value: &str) -> Option<Href<'_>> {
    if value.starts_with("http://") || value.starts_with("https://") {
        ExternalUrl::parse(value).map(Href::external)
    } else {
        LUrl::new(value).map(Href::internal)
    }
}
