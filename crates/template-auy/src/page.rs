//! Composição segura de documento: `TemplatePage` delega a emissão ao `html_auy::Page`.
//!
//! Nenhum byte de HTML nasce aqui: `view!` já produziu `Markup`; este módulo só decide
//! regiões, posse do `h1`, posição de assets e devolve `Rendered` com erro estruturado.
//! Regiões repetidas não compilam (type-state por `const` booleano); região ausente é
//! omitida; conflito entre regiões da página e do shell falha explicitamente.

use core::fmt;

use html_auy::{Assets, Markup, Page, Regions, ShellData, View as HtmlView};

use crate::asset::{AssetKey, AssetPlan, AssetPlanError, StrictPlan};
use crate::cache::CachePlan;
use crate::metadata::{AssetPosition, View};
use crate::rendered::{Rendered, SeoData};

const REPRODUCE: &str = "cargo test -p template-auy --test page";

/// Erro estruturado da composição de página; nunca contém valor do chamador.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TemplatePageError {
    code: &'static str,
    message: &'static str,
    reproduce: &'static str,
    hint: &'static str,
    retryable: bool,
}

impl TemplatePageError {
    const fn new(code: &'static str, message: &'static str, hint: &'static str) -> Self {
        Self {
            code,
            message,
            reproduce: REPRODUCE,
            hint,
            retryable: false,
        }
    }

    const fn from_plan(error: AssetPlanError) -> Self {
        Self {
            code: error.code(),
            message: error.message(),
            reproduce: error.reproduce(),
            hint: error.hint(),
            retryable: error.retryable(),
        }
    }

    const fn asset_missing() -> Self {
        Self::new(
            "asset.missing",
            "Um asset declarado pela página não está no plano estrito.",
            "Inclua a chave em AssetManifest/AssetPlan antes de chamar TemplatePage::finish.",
        )
    }

    const fn asset_position() -> Self {
        Self::new(
            "page.asset_position",
            "A mesma chave de asset foi declarada em posições diferentes.",
            "Uma chave, uma posição: use head ou body_end em todas as views.",
        )
    }

    const fn region_conflict() -> Self {
        Self::new(
            "page.region_conflict",
            "A região existe tanto no TemplatePage quanto no ShellData.",
            "Defina a região em um único lugar; o shell não é sobrescrito em silêncio.",
        )
    }

    const fn heading() -> Self {
        Self::new(
            "page.heading",
            "O h1 está duplicado no main ou foi declarado em uma região.",
            "Coloque no máximo um h1 no main; regiões não podem declarar h1; sem h1 no main, o shell mantém o título.",
        )
    }

    /// Código fechado do erro.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        self.code
    }

    /// Mensagem curta e estável.
    #[must_use]
    pub const fn message(&self) -> &'static str {
        self.message
    }

    /// Comando que reproduz a falha.
    #[must_use]
    pub const fn reproduce(&self) -> &'static str {
        self.reproduce
    }

    /// Próximo passo determinístico.
    #[must_use]
    pub const fn hint(&self) -> &'static str {
        self.hint
    }

    /// `true` quando repetir a mesma entrada pode mudar o resultado.
    #[must_use]
    pub const fn retryable(&self) -> bool {
        self.retryable
    }
}

impl fmt::Display for TemplatePageError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.message)
    }
}

impl core::error::Error for TemplatePageError {}

/// Página composta por regiões tipadas e um `View` principal.
///
/// Os parâmetros `const` são o estado de presença das quatro regiões, na ordem
/// `(header, before_main, after_main, footer)`. Cada setter só existe quando a região
/// ainda está ausente (`false`), então chamar o mesmo setter duas vezes não compila.
/// O tipo padrão é a página vazia de regiões; `new` exige o `main` como `View` (não
/// aceita `Markup`, `String` ou `&str`).
#[derive(Debug, Clone, PartialEq, Eq)]
#[must_use = "TemplatePage sem finish() não produz Rendered"]
pub struct TemplatePage<
    const HEADER: bool = false,
    const BEFORE_MAIN: bool = false,
    const AFTER_MAIN: bool = false,
    const FOOTER: bool = false,
> {
    main: View,
    header: Option<View>,
    before_main: Option<View>,
    after_main: Option<View>,
    footer: Option<View>,
}

impl TemplatePage {
    /// Página com o `main` obrigatório e nenhuma região.
    pub const fn new(main: View) -> Self {
        Self {
            main,
            header: None,
            before_main: None,
            after_main: None,
            footer: None,
        }
    }
}

impl<const BEFORE_MAIN: bool, const AFTER_MAIN: bool, const FOOTER: bool>
    TemplatePage<false, BEFORE_MAIN, AFTER_MAIN, FOOTER>
{
    /// Define o cabeçalho do site uma única vez.
    pub fn header(mut self, view: View) -> TemplatePage<true, BEFORE_MAIN, AFTER_MAIN, FOOTER> {
        self.header = Some(view);
        TemplatePage {
            main: self.main,
            header: self.header,
            before_main: self.before_main,
            after_main: self.after_main,
            footer: self.footer,
        }
    }
}

impl<const HEADER: bool, const AFTER_MAIN: bool, const FOOTER: bool>
    TemplatePage<HEADER, false, AFTER_MAIN, FOOTER>
{
    /// Define o conteúdo anterior ao `main` uma única vez.
    pub fn before_main(mut self, view: View) -> TemplatePage<HEADER, true, AFTER_MAIN, FOOTER> {
        self.before_main = Some(view);
        TemplatePage {
            main: self.main,
            header: self.header,
            before_main: self.before_main,
            after_main: self.after_main,
            footer: self.footer,
        }
    }
}

impl<const HEADER: bool, const BEFORE_MAIN: bool, const FOOTER: bool>
    TemplatePage<HEADER, BEFORE_MAIN, false, FOOTER>
{
    /// Define o conteúdo posterior ao `main` uma única vez.
    pub fn after_main(mut self, view: View) -> TemplatePage<HEADER, BEFORE_MAIN, true, FOOTER> {
        self.after_main = Some(view);
        TemplatePage {
            main: self.main,
            header: self.header,
            before_main: self.before_main,
            after_main: self.after_main,
            footer: self.footer,
        }
    }
}

impl<const HEADER: bool, const BEFORE_MAIN: bool, const AFTER_MAIN: bool>
    TemplatePage<HEADER, BEFORE_MAIN, AFTER_MAIN, false>
{
    /// Define o rodapé do site uma única vez.
    pub fn footer(mut self, view: View) -> TemplatePage<HEADER, BEFORE_MAIN, AFTER_MAIN, true> {
        self.footer = Some(view);
        TemplatePage {
            main: self.main,
            header: self.header,
            before_main: self.before_main,
            after_main: self.after_main,
            footer: self.footer,
        }
    }
}

impl<const HEADER: bool, const BEFORE_MAIN: bool, const AFTER_MAIN: bool, const FOOTER: bool>
    TemplatePage<HEADER, BEFORE_MAIN, AFTER_MAIN, FOOTER>
{
    /// Fecha a composição e delega `<html>`/`<head>`/`<body>` ao `Page` do `html-auy`.
    ///
    /// O plano precisa estar no estado estrito e conter toda chave declarada pelas views.
    /// Assets `body_end` vão para o fim do `<body>`; os demais vão para o `<head>`; assets
    /// do plano não declarados pelas views são tratados como `head`. O `main` só assume
    /// o `h1` do shell quando tem exatamente um; mais de um `h1` no `main` ou `h1` em
    /// região falha com `page.heading`; sem `h1` no `main`, o `h1` do shell é mantido.
    ///
    /// # Errors
    ///
    /// [`TemplatePageError`] com `asset.plan.*`, `asset.missing`, `page.asset_position`,
    /// `page.region_conflict` ou `page.heading`; a mensagem não repete valores do chamador.
    pub fn finish(
        self,
        shell: &ShellData<'_>,
        cache: CachePlan,
        seo: SeoData,
        assets: AssetPlan<StrictPlan>,
    ) -> Result<Rendered, TemplatePageError> {
        let Self {
            main,
            header,
            before_main,
            after_main,
            footer,
        } = self;

        let mut positions: alloc::vec::Vec<(AssetKey<'static>, AssetPosition)> =
            alloc::vec::Vec::new();
        collect_view(&main, true, &mut positions)?;
        for region in [&header, &before_main, &after_main, &footer]
            .into_iter()
            .flatten()
        {
            collect_view(region, false, &mut positions)?;
        }

        drop(assets.strict().map_err(TemplatePageError::from_plan)?);
        let resolved = assets.resolve().map_err(TemplatePageError::from_plan)?;
        for (key, _) in &positions {
            if !resolved.iter().any(|item| item.key() == *key) {
                return Err(TemplatePageError::asset_missing());
            }
        }

        let mut head_assets = Assets::new();
        let mut body_assets = Assets::new();
        for item in resolved.iter() {
            let position = positions
                .iter()
                .find(|(key, _)| *key == item.key())
                .map_or(AssetPosition::Head, |(_, position)| *position);
            match position {
                AssetPosition::Head => head_assets.insert(item.asset()),
                AssetPosition::BodyEnd => body_assets.insert(item.asset()),
            }
        }

        let shell_regions = shell.get_regions();
        let header_markup = merge_region(header, shell_regions.get_header())?;
        let before_markup = merge_region(before_main, shell_regions.get_before_main())?;
        let after_markup = merge_region(after_main, shell_regions.get_after_main())?;
        let footer_markup = merge_region(footer, shell_regions.get_footer())?;

        let mut regions = Regions::new();
        if let Some(markup) = header_markup {
            regions = regions.header(markup);
        }
        if let Some(markup) = before_markup {
            regions = regions.before_main(markup);
        }
        if let Some(markup) = after_markup {
            regions = regions.after_main(markup);
        }
        if let Some(markup) = footer_markup {
            regions = regions.footer(markup);
        }

        let main_owns_heading = main.has_single_h1();
        let mut html_view = HtmlView::new(main.into_markup());
        if main_owns_heading {
            html_view = html_view.with_own_heading();
        }

        let data = shell
            .clone()
            .assets(head_assets)
            .body_assets(body_assets)
            .regions(regions);
        let page = Page::new(&data, html_view);
        Ok(Rendered::from_page(page, cache, assets, seo))
    }
}

fn collect_view(
    view: &View,
    main: bool,
    positions: &mut alloc::vec::Vec<(AssetKey<'static>, AssetPosition)>,
) -> Result<(), TemplatePageError> {
    if main {
        if view.h1_count > 1 {
            return Err(TemplatePageError::heading());
        }
    } else if view.h1_count > 0 {
        return Err(TemplatePageError::heading());
    }
    for meta in view.assets {
        if let Some((_, position)) = positions.iter().find(|(key, _)| *key == meta.key) {
            if *position != meta.position {
                return Err(TemplatePageError::asset_position());
            }
        } else {
            positions.push((meta.key, meta.position));
        }
    }
    Ok(())
}

fn merge_region(
    page: Option<View>,
    shell: Option<&Markup>,
) -> Result<Option<Markup>, TemplatePageError> {
    match (page, shell) {
        (Some(view), None) => Ok(Some(view.into_markup())),
        (None, Some(markup)) => Ok(Some(markup.clone())),
        (None, None) => Ok(None),
        (Some(_), Some(_)) => Err(TemplatePageError::region_conflict()),
    }
}
