//! Leitura fechada de atributos: nomes conhecidos viram campos; o resto é reportado.

#![expect(
    clippy::redundant_pub_crate,
    reason = "`pub(crate)` é a visibilidade real: `pub` aqui viraria `unreachable_pub`"
)]

use html5ever::Attribute;
use std::vec::Vec;

/// Atributos que o importador entende, na primeira ocorrência.
#[derive(Debug, Default)]
pub(crate) struct RawAttributes<'a> {
    pub(crate) id: Option<&'a str>,
    pub(crate) class: Option<&'a str>,
    pub(crate) href: Option<&'a str>,
    pub(crate) src: Option<&'a str>,
    pub(crate) alt: Option<&'a str>,
    pub(crate) width: Option<&'a str>,
    pub(crate) height: Option<&'a str>,
    pub(crate) title: Option<&'a str>,
    pub(crate) rel: Option<&'a str>,
    pub(crate) target: Option<&'a str>,
    pub(crate) referrerpolicy: Option<&'a str>,
    pub(crate) download: Option<&'a str>,
    pub(crate) hreflang: Option<&'a str>,
    pub(crate) link_type: Option<&'a str>,
    pub(crate) style: Option<&'a str>,
}

/// Lê os atributos e devolve os nomes não reconhecidos, sem repetição.
pub(crate) fn parse(attrs: &[Attribute]) -> (RawAttributes<'_>, Vec<&str>) {
    let mut raw = RawAttributes::default();
    let mut unknown = Vec::new();
    for attr in attrs {
        let name = attr.name.local.as_ref();
        let value = attr.value.as_ref();
        match name {
            "id" => raw.id = raw.id.or(Some(value)),
            "class" => raw.class = raw.class.or(Some(value)),
            "href" => raw.href = raw.href.or(Some(value)),
            "src" => raw.src = raw.src.or(Some(value)),
            "alt" => raw.alt = raw.alt.or(Some(value)),
            "width" => raw.width = raw.width.or(Some(value)),
            "height" => raw.height = raw.height.or(Some(value)),
            "title" => raw.title = raw.title.or(Some(value)),
            "rel" => raw.rel = raw.rel.or(Some(value)),
            "target" => raw.target = raw.target.or(Some(value)),
            "referrerpolicy" => raw.referrerpolicy = raw.referrerpolicy.or(Some(value)),
            "download" => raw.download = raw.download.or(Some(value)),
            "hreflang" => raw.hreflang = raw.hreflang.or(Some(value)),
            "type" => raw.link_type = raw.link_type.or(Some(value)),
            "style" => raw.style = raw.style.or(Some(value)),
            other => {
                if !unknown.contains(&other) {
                    unknown.push(other);
                }
            }
        }
    }
    (raw, unknown)
}
