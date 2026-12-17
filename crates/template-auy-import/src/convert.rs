//! DOM de terceiro → `Markup` tipado. Cada braço usa `html!`; nada é reemitido cru.

#![expect(
    clippy::redundant_pub_crate,
    reason = "`pub(crate)` é a visibilidade real: `pub` aqui viraria `unreachable_pub`"
)]

use html_auy::legacy::{InlineScript, InlineStyle};
use html_auy::{
    Alt, AttrVal, ClassList, HeightPx, Id, Lang, List, Markup, ReferrerPolicy, Rel, Render, Src,
    Target, Text, View, WidthPx, html,
};
use html5ever::{Attribute, ParseOpts, parse_document};
use markup5ever_rcdom::{Handle, NodeData, RcDom};
use std::string::{String, ToString};
use std::vec::Vec;
use tendril::TendrilSink;

use crate::report::ImportAction;
use crate::{
    ImportError, ImportMetadata, ImportReport, Imported, Importer, UnknownElement, attributes,
    parse_href,
};

const HTML_NS: &str = "http://www.w3.org/1999/xhtml";

pub(crate) fn run(importer: &Importer, source: &str) -> Result<Imported, ImportError> {
    let mut bytes = source.as_bytes();
    let dom = parse_document(RcDom::default(), ParseOpts::default())
        .from_utf8()
        .read_from(&mut bytes)
        .map_err(|_| ImportError::parse())?;
    let mut converter = Converter {
        importer,
        report: ImportReport::new(),
        nodes: 0,
    };
    let (view, metadata) = converter.document(&dom)?;
    Ok(Imported::new(view, metadata, converter.report))
}

struct Converter<'a> {
    importer: &'a Importer,
    report: ImportReport,
    nodes: usize,
}

struct Common<'a> {
    id: Option<Id<'a>>,
    class: Option<ClassList>,
    title: Option<Text<'a>>,
}

impl Converter<'_> {
    fn document(&mut self, dom: &RcDom) -> Result<(View, ImportMetadata), ImportError> {
        let mut metadata = ImportMetadata::new();
        let mut body = None;
        if let Some(html) = Self::find_html(&dom.document)? {
            if let NodeData::Element { attrs, .. } = &html.data {
                let Ok(attrs) = attrs.try_borrow() else {
                    return Err(ImportError::dom());
                };
                metadata.lang = attr_value(&attrs, "lang").and_then(Lang::parse);
            }
            let Ok(children) = html.children.try_borrow() else {
                return Err(ImportError::dom());
            };
            for child in children.iter() {
                let NodeData::Element { name, .. } = &child.data else {
                    continue;
                };
                match name.local.as_ref() {
                    "head" => self.head(child, &mut metadata)?,
                    "body" => body = Some(child.clone()),
                    _ => {}
                }
            }
        }
        let main = match body {
            Some(body) => self.children(&body, 0)?,
            None => self.children(&dom.document, 0)?,
        };
        Ok((View::new(main), metadata))
    }

    fn find_html(document: &Handle) -> Result<Option<Handle>, ImportError> {
        let Ok(children) = document.children.try_borrow() else {
            return Err(ImportError::dom());
        };
        Ok(children
            .iter()
            .find(|child| {
                matches!(&child.data, NodeData::Element { name, .. } if name.local.as_ref() == "html")
            })
            .cloned())
    }

    fn head(&mut self, node: &Handle, metadata: &mut ImportMetadata) -> Result<(), ImportError> {
        let Ok(children) = node.children.try_borrow() else {
            return Err(ImportError::dom());
        };
        for child in children.iter() {
            if !self.spend_node() {
                return Ok(());
            }
            let NodeData::Element { name, attrs, .. } = &child.data else {
                continue;
            };
            let tag = name.local.as_ref();
            let Ok(attrs) = attrs.try_borrow() else {
                return Err(ImportError::dom());
            };
            match tag {
                "title" => {
                    if metadata.title.is_none() {
                        let text = self.text_content(child, 0)?;
                        let trimmed = text.trim();
                        metadata.title = (!trimmed.is_empty()).then(|| trimmed.to_string());
                    }
                }
                "meta" => {
                    let is_description = attr_value(&attrs, "name")
                        .is_some_and(|name| name.eq_ignore_ascii_case("description"));
                    if is_description && let Some(content) = attr_value(&attrs, "content") {
                        metadata.description = Some(content.to_string());
                    }
                }
                "link" => self.head_link(&attrs, metadata),
                "base" => self.report.record(
                    "import.head.base",
                    "base",
                    ImportAction::Dropped,
                    "Resolva as URLs antes de importar; o importador não aplica base.",
                ),
                "script" => {
                    if attr_value(&attrs, "src").is_some() {
                        self.report.record(
                            "import.asset.static_required",
                            "script[src]",
                            ImportAction::Dropped,
                            "Declare o script em AssetManifest/AssetPlan.",
                        );
                    } else {
                        self.report.record(
                            "import.head.script",
                            "script",
                            ImportAction::Dropped,
                            "Mova o script para o corpo ou trate no adaptador de head.",
                        );
                    }
                }
                "style" => self.report.record(
                    "import.head.style",
                    "style",
                    ImportAction::Dropped,
                    "Mova o CSS para uma folha tipada ou use a porta legada no corpo.",
                ),
                _ => {}
            }
        }
        Ok(())
    }

    fn head_link(&mut self, attrs: &[Attribute], metadata: &mut ImportMetadata) {
        let rel = attr_value(attrs, "rel");
        let Some(rel) = rel else {
            return;
        };
        if rel
            .split_whitespace()
            .any(|token| token.eq_ignore_ascii_case("canonical"))
        {
            if let Some(href) = attr_value(attrs, "href") {
                if parse_href(href).is_some() {
                    metadata.canonical = Some(href.to_string());
                } else {
                    self.report.record(
                        "import.url.invalid",
                        "link[rel=canonical]",
                        ImportAction::Dropped,
                        "Use URL relativa válida ou http(s) absoluta.",
                    );
                }
            }
            return;
        }
        if rel.split_whitespace().any(|token| {
            token.eq_ignore_ascii_case("stylesheet") || token.eq_ignore_ascii_case("icon")
        }) {
            self.report.record(
                "import.asset.static_required",
                "link[rel]",
                ImportAction::Dropped,
                "Declare o asset em AssetManifest/AssetPlan.",
            );
        }
    }

    fn children(&mut self, node: &Handle, depth: usize) -> Result<Markup, ImportError> {
        let Ok(children) = node.children.try_borrow() else {
            return Err(ImportError::dom());
        };
        let mut parts = Vec::with_capacity(children.len());
        for child in children.iter() {
            if self.exhausted() {
                break;
            }
            parts.push(self.node(child, depth)?);
        }
        Ok(Markup::concat(parts))
    }

    fn node(&mut self, node: &Handle, depth: usize) -> Result<Markup, ImportError> {
        if depth > self.importer.get_policy().get_max_depth() {
            self.report.record(
                "import.limit.depth",
                "documento",
                ImportAction::Truncated,
                "Reduza o aninhamento ou aumente ImportPolicy::max_depth.",
            );
            return Ok(empty_markup());
        }
        if !self.spend_node() {
            return Ok(empty_markup());
        }
        match &node.data {
            NodeData::Document => self.children(node, depth),
            NodeData::Text { contents } => {
                let Ok(text) = contents.try_borrow() else {
                    return Err(ImportError::dom());
                };
                Ok(Text::new(&text).render())
            }
            NodeData::Element { name, attrs, .. } => {
                let tag = name.local.as_ref();
                if name.ns.as_ref() != HTML_NS {
                    self.report.record(
                        "import.namespace.unsupported",
                        tag,
                        ImportAction::Dropped,
                        "SVG e MathML não entram no vocabulário HTML tipado.",
                    );
                    return Ok(empty_markup());
                }
                let Ok(attrs) = attrs.try_borrow() else {
                    return Err(ImportError::dom());
                };
                let attrs = attrs.as_slice();
                if tag == "script" {
                    return self.script(attrs, node, depth);
                }
                if tag == "style" {
                    return self.style(attrs, node, depth);
                }
                if tag == "ul" || tag == "ol" {
                    return self.list(tag, attrs, node, depth);
                }
                let children = self.children(node, depth.saturating_add(1))?;
                self.element(tag, attrs, children)
            }
            _ => Ok(empty_markup()),
        }
    }

    fn script(
        &mut self,
        attrs: &[Attribute],
        node: &Handle,
        depth: usize,
    ) -> Result<Markup, ImportError> {
        let (raw, unknown) = attributes::parse(attrs);
        self.unknown_attributes("script", &unknown);
        if raw.src.is_some() {
            self.report.record(
                "import.asset.static_required",
                "script[src]",
                ImportAction::Dropped,
                "Declare o script em AssetManifest/AssetPlan.",
            );
            return Ok(empty_markup());
        }
        if attr_value(attrs, "type")
            .is_some_and(|kind| kind.eq_ignore_ascii_case("application/ld+json"))
        {
            self.report.record(
                "import.script.json_ld",
                "script[type=json-ld]",
                ImportAction::Dropped,
                "Use SeoData ou JsonForScript no consumidor.",
            );
            return Ok(empty_markup());
        }
        let code = self.text_content(node, depth.saturating_add(1))?;
        let Some(policy) = self.importer.legacy_policy() else {
            self.report.record(
                "import.legacy.script",
                "script",
                ImportAction::Dropped,
                "Declare Importer::legacy(LegacyPolicy) ou extraia o script.",
            );
            return Ok(empty_markup());
        };
        match InlineScript::new(&code, policy.clone()).render(self.report.legacy_mut()) {
            Ok(markup) => {
                self.report.record(
                    "import.legacy.script",
                    "script",
                    ImportAction::Legacy,
                    "Inclua o hash/nonce do relatório na CSP.",
                );
                Ok(markup)
            }
            Err(error) => {
                self.report
                    .record(error.code(), "script", ImportAction::Dropped, error.hint());
                Ok(empty_markup())
            }
        }
    }

    fn style(
        &mut self,
        attrs: &[Attribute],
        node: &Handle,
        depth: usize,
    ) -> Result<Markup, ImportError> {
        let (_, unknown) = attributes::parse(attrs);
        self.unknown_attributes("style", &unknown);
        let css = self.text_content(node, depth.saturating_add(1))?;
        let Some(policy) = self.importer.legacy_policy() else {
            self.report.record(
                "import.legacy.style",
                "style",
                ImportAction::Dropped,
                "Declare Importer::legacy(LegacyPolicy) ou mova o CSS para uma folha.",
            );
            return Ok(empty_markup());
        };
        match InlineStyle::new(&css, policy.clone()).render(self.report.legacy_mut()) {
            Ok(markup) => {
                self.report.record(
                    "import.legacy.style",
                    "style",
                    ImportAction::Legacy,
                    "Inclua o hash/nonce do relatório na CSP.",
                );
                Ok(markup)
            }
            Err(error) => {
                self.report
                    .record(error.code(), "style", ImportAction::Dropped, error.hint());
                Ok(empty_markup())
            }
        }
    }

    fn text_content(&mut self, node: &Handle, depth: usize) -> Result<String, ImportError> {
        if depth > self.importer.get_policy().get_max_depth() {
            self.report.record(
                "import.limit.depth",
                "texto",
                ImportAction::Truncated,
                "Reduza o aninhamento ou aumente ImportPolicy::max_depth.",
            );
            return Ok(String::new());
        }
        if !self.spend_node() {
            return Ok(String::new());
        }
        if let NodeData::Text { contents } = &node.data {
            let Ok(text) = contents.try_borrow() else {
                return Err(ImportError::dom());
            };
            return Ok(text.to_string());
        }
        let Ok(children) = node.children.try_borrow() else {
            return Err(ImportError::dom());
        };
        let mut out = String::new();
        for child in children.iter() {
            if self.exhausted() {
                break;
            }
            out.push_str(&self.text_content(child, depth.saturating_add(1))?);
        }
        Ok(out)
    }

    #[expect(
        clippy::too_many_lines,
        reason = "o mapeamento é uma tabela; dividir esconde a allowlist"
    )]
    fn element(
        &mut self,
        tag: &str,
        attrs: &[Attribute],
        children: Markup,
    ) -> Result<Markup, ImportError> {
        let (raw, unknown) = attributes::parse(attrs);
        self.unknown_attributes(tag, &unknown);
        if raw.style.is_some() {
            self.report.record(
                "import.attribute.style",
                &format!("{tag}[style]"),
                ImportAction::Dropped,
                "Use classe ou html_auy::legacy::StyleAttribute no adaptador.",
            );
        }
        let common = self.common(&raw);
        let markup = match tag {
            "a" => {
                let href = raw.href.and_then(|value| {
                    let href = parse_href(value);
                    if href.is_none() {
                        self.report.record(
                            "import.url.invalid",
                            "a[href]",
                            ImportAction::Dropped,
                            "Use URL relativa válida ou http(s) absoluta.",
                        );
                    }
                    href
                });
                if let Some(href) = href {
                    let rel = raw.rel.and_then(|value| self.parse_rel(value));
                    let target = raw.target.and_then(|value| self.parse_target(value));
                    let rel = if target == Some(Target::Blank) {
                        Some(self.ensure_blank_rel(rel))
                    } else {
                        rel
                    };
                    let referrerpolicy = raw
                        .referrerpolicy
                        .and_then(|value| self.parse_referrerpolicy(value));
                    let download = raw.download.map(AttrVal::new);
                    let hreflang = raw.hreflang.map(AttrVal::new);
                    let link_type = raw.link_type.map(AttrVal::new);
                    html! {
                        a href=(href) rel?=(rel) target?=(target) referrerpolicy?=(referrerpolicy)
                            download?=(download) hreflang?=(hreflang) type?=(link_type)
                            id?=(common.id) class?=(common.class) title?=(common.title) {
                            (children)
                        }
                    }
                } else {
                    self.report.record(
                        "import.a.without_href",
                        "a",
                        ImportAction::Unwrapped,
                        "Use href válido ou um span.",
                    );
                    children
                }
            }
            "img" => {
                let src = raw.src.and_then(Src::parse);
                let alt = match raw.alt {
                    Some("") => Some(Alt::decorative()),
                    Some(value) => Alt::new(value),
                    None => None,
                };
                let width = raw
                    .width
                    .and_then(|value| value.parse::<u32>().ok())
                    .map(WidthPx::new);
                let height = raw
                    .height
                    .and_then(|value| value.parse::<u32>().ok())
                    .map(HeightPx::new);
                if src.is_none() {
                    self.report.record(
                        "import.url.invalid",
                        "img[src]",
                        ImportAction::Dropped,
                        "Use src relativo ou http(s) absoluto.",
                    );
                }
                if alt.is_none() {
                    self.report.record(
                        "import.img.alt_missing",
                        "img",
                        ImportAction::Dropped,
                        "Declare alt; vazio só quando a imagem é decorativa.",
                    );
                }
                match (src, alt) {
                    (Some(src), Some(alt)) => html! {
                        picture {
                            img src=(src) alt=(alt) width?=(width) height?=(height)
                                id?=(common.id) class?=(common.class);
                        }
                    },
                    _ => empty_markup(),
                }
            }
            "button" => {
                let kind = attr_value(attrs, "type").unwrap_or("submit");
                match kind {
                    "button" => {
                        html! { button type="button" id?=(common.id) class?=(common.class) { (children) } }
                    }
                    "reset" => {
                        html! { button type="reset" id?=(common.id) class?=(common.class) { (children) } }
                    }
                    _ => {
                        html! { button type="submit" id?=(common.id) class?=(common.class) { (children) } }
                    }
                }
            }
            "div" => {
                html! { div id?=(common.id) class?=(common.class) title?=(common.title) { (children) } }
            }
            "span" => {
                html! { span id?=(common.id) class?=(common.class) title?=(common.title) { (children) } }
            }
            "p" => {
                html! { p id?=(common.id) class?=(common.class) title?=(common.title) { (children) } }
            }
            "section" => {
                self.report.record(
                    "import.section.without_name",
                    "section",
                    ImportAction::Unwrapped,
                    "section sem nome acessível vira div; declare o landmark no consumidor.",
                );
                html! { div id?=(common.id) class?=(common.class) title?=(common.title) { (children) } }
            }
            "article" => {
                html! { article id?=(common.id) class?=(common.class) title?=(common.title) { (children) } }
            }
            "header" => {
                html! { header id?=(common.id) class?=(common.class) title?=(common.title) { (children) } }
            }
            "footer" => {
                html! { footer id?=(common.id) class?=(common.class) title?=(common.title) { (children) } }
            }
            "nav" => {
                html! { nav id?=(common.id) class?=(common.class) title?=(common.title) { (children) } }
            }
            "aside" => {
                html! { aside id?=(common.id) class?=(common.class) title?=(common.title) { (children) } }
            }
            "figure" => {
                html! { figure id?=(common.id) class?=(common.class) title?=(common.title) { (children) } }
            }
            "figcaption" => {
                html! { figcaption id?=(common.id) class?=(common.class) title?=(common.title) { (children) } }
            }
            "blockquote" => {
                html! { blockquote id?=(common.id) class?=(common.class) title?=(common.title) { (children) } }
            }
            "pre" => {
                html! { pre id?=(common.id) class?=(common.class) title?=(common.title) { (children) } }
            }
            "code" => {
                html! { code id?=(common.id) class?=(common.class) title?=(common.title) { (children) } }
            }
            "small" => {
                html! { small id?=(common.id) class?=(common.class) title?=(common.title) { (children) } }
            }
            "strong" => {
                html! { strong id?=(common.id) class?=(common.class) title?=(common.title) { (children) } }
            }
            "em" => {
                html! { em id?=(common.id) class?=(common.class) title?=(common.title) { (children) } }
            }
            "h1" => {
                html! { h1 id?=(common.id) class?=(common.class) title?=(common.title) { (children) } }
            }
            "h2" => {
                html! { h2 id?=(common.id) class?=(common.class) title?=(common.title) { (children) } }
            }
            "h3" => {
                html! { h3 id?=(common.id) class?=(common.class) title?=(common.title) { (children) } }
            }
            "h4" => {
                html! { h4 id?=(common.id) class?=(common.class) title?=(common.title) { (children) } }
            }
            "h5" => {
                html! { h5 id?=(common.id) class?=(common.class) title?=(common.title) { (children) } }
            }
            "h6" => {
                html! { h6 id?=(common.id) class?=(common.class) title?=(common.title) { (children) } }
            }
            "br" => html! { br; },
            "hr" => html! { hr; },
            "main" | "html" | "head" | "body" => children,
            _ => return self.unknown(tag, children),
        };
        Ok(markup)
    }

    fn list(
        &mut self,
        tag: &str,
        attrs: &[Attribute],
        node: &Handle,
        depth: usize,
    ) -> Result<Markup, ImportError> {
        let (raw, unknown) = attributes::parse(attrs);
        self.unknown_attributes(tag, &unknown);
        if raw.style.is_some() {
            self.report.record(
                "import.attribute.style",
                &format!("{tag}[style]"),
                ImportAction::Dropped,
                "Use classe ou html_auy::legacy::StyleAttribute no adaptador.",
            );
        }
        let common = self.common(&raw);
        let items = self.list_items(node, depth.saturating_add(1))?;
        let mut list = if tag == "ul" {
            List::unordered()
        } else {
            List::ordered()
        };
        if let Some(id) = common.id {
            list = list.id(id);
        }
        if let Some(class) = common.class {
            list = list.class(class);
        }
        if let Some(title) = common.title {
            list = list.title(title);
        }
        for item in items {
            list = list.item(item);
        }
        Ok(list.render())
    }

    fn list_items(&mut self, node: &Handle, depth: usize) -> Result<Vec<Markup>, ImportError> {
        let Ok(children) = node.children.try_borrow() else {
            return Err(ImportError::dom());
        };
        let mut items = Vec::new();
        for child in children.iter() {
            if self.exhausted() {
                break;
            }
            match &child.data {
                NodeData::Element { name, attrs, .. } if name.local.as_ref() == "li" => {
                    let Ok(attrs) = attrs.try_borrow() else {
                        return Err(ImportError::dom());
                    };
                    let (raw, unknown) = attributes::parse(&attrs);
                    self.unknown_attributes("li", &unknown);
                    for (_, name) in [
                        (raw.id.is_some(), "id"),
                        (raw.class.is_some(), "class"),
                        (raw.title.is_some(), "title"),
                        (raw.style.is_some(), "style"),
                    ]
                    .into_iter()
                    .filter(|(present, _)| *present)
                    {
                        self.report.record(
                            "import.attribute.dropped",
                            &format!("li[{name}]"),
                            ImportAction::Dropped,
                            "Declare o atributo no mapa do importador ou trate no consumidor.",
                        );
                    }
                    items.push(self.children(child, depth)?);
                }
                NodeData::Text { contents } => {
                    let Ok(text) = contents.try_borrow() else {
                        return Err(ImportError::dom());
                    };
                    if !text.trim().is_empty() {
                        self.report.record(
                            "import.list.text",
                            "ul",
                            ImportAction::Unwrapped,
                            "Texto solto em lista virou item; revise a semântica.",
                        );
                        items.push(Text::new(&text).render());
                    }
                }
                _ => {
                    let markup = self.node(child, depth)?;
                    if !markup.is_empty() {
                        self.report.record(
                            "import.list.child",
                            "ul",
                            ImportAction::Unwrapped,
                            "Filho não-li virou item; revise a semântica.",
                        );
                        items.push(markup);
                    }
                }
            }
        }
        Ok(items)
    }

    fn parse_rel<'a>(&mut self, value: &'a str) -> Option<Rel<'a>> {
        let parsed = Rel::parse(value);
        if parsed.is_none() {
            self.report.record(
                "import.a.rel",
                "a[rel]",
                ImportAction::Dropped,
                "Token de rel inválido, vazio ou opener.",
            );
        }
        parsed
    }

    fn parse_target(&mut self, value: &str) -> Option<Target> {
        let parsed = Target::parse(value);
        if parsed.is_none() {
            self.report.record(
                "import.a.target",
                "a[target]",
                ImportAction::Dropped,
                "Use _self, _blank, _parent ou _top.",
            );
        }
        parsed
    }

    fn parse_referrerpolicy(&mut self, value: &str) -> Option<ReferrerPolicy> {
        let parsed = ReferrerPolicy::parse(value);
        if parsed.is_none() {
            self.report.record(
                "import.a.referrerpolicy",
                "a[referrerpolicy]",
                ImportAction::Dropped,
                "Política desconhecida ou legada; use uma das restritivas.",
            );
        }
        parsed
    }

    fn ensure_blank_rel<'a>(&mut self, rel: Option<Rel<'a>>) -> Rel<'a> {
        let had_noopener = rel.as_ref().is_some_and(|rel| rel.contains("noopener"));
        let rel = rel.unwrap_or_else(Rel::empty).for_blank();
        if !had_noopener {
            self.report.record(
                "import.a.rel",
                "a[rel]",
                ImportAction::Kept,
                "target=\"_blank\" ganhou rel=\"noopener noreferrer\".",
            );
        }
        rel
    }

    fn common<'a>(&mut self, raw: &attributes::RawAttributes<'a>) -> Common<'a> {
        let class = self.class(raw.class);
        Common {
            id: raw.id.map(Id::new),
            class,
            title: raw.title.map(Text::new),
        }
    }

    fn class(&mut self, value: Option<&str>) -> Option<ClassList> {
        value.and_then(|value| {
            let class = ClassList::try_new(value.split_whitespace());
            if class.is_none() {
                self.report.record(
                    "import.attribute.class_invalid",
                    "class",
                    ImportAction::Dropped,
                    "Use tokens sem espaço, controle ou vazio.",
                );
            }
            class
        })
    }

    fn unknown_attributes(&mut self, tag: &str, names: &[&str]) {
        for name in names {
            self.report.record(
                "import.attribute.dropped",
                &format!("{tag}[{name}]"),
                ImportAction::Dropped,
                "Declare o atributo no mapa do importador ou trate no consumidor.",
            );
        }
    }

    fn unknown(&mut self, tag: &str, children: Markup) -> Result<Markup, ImportError> {
        match self.importer.get_policy().get_unknown() {
            UnknownElement::Unwrap => {
                self.report.record(
                    "import.element.unwrapped",
                    tag,
                    ImportAction::Unwrapped,
                    "Mapeie o elemento ou trate o conteúdo no consumidor.",
                );
                Ok(children)
            }
            UnknownElement::Drop => {
                self.report.record(
                    "import.element.dropped",
                    tag,
                    ImportAction::Dropped,
                    "Mapeie o elemento se o conteúdo importa.",
                );
                Ok(empty_markup())
            }
            UnknownElement::Error => Err(ImportError::unsupported()),
        }
    }

    fn exhausted(&mut self) -> bool {
        if self.nodes < self.importer.get_policy().get_max_nodes() {
            return false;
        }
        if !self.report.truncated() {
            self.report.record(
                "import.limit.nodes",
                "documento",
                ImportAction::Truncated,
                "Reduza a entrada ou aumente ImportPolicy::max_nodes.",
            );
        }
        true
    }

    fn spend_node(&mut self) -> bool {
        if self.exhausted() {
            return false;
        }
        self.nodes = self.nodes.saturating_add(1);
        true
    }
}

fn empty_markup() -> Markup {
    Markup::concat(core::iter::empty::<Markup>())
}

fn attr_value<'a>(attrs: &'a [Attribute], name: &str) -> Option<&'a str> {
    attrs
        .iter()
        .find(|attr| attr.name.local.as_ref() == name)
        .map(|attr| attr.value.as_ref())
}
