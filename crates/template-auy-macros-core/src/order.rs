//! Ordem canônica das listas da AST.
//!
//! Atributos seguem a ordem da spec injetada, não a ordem de escrita; assets e slots são
//! deduplicados pela chave, preservando a primeira ocorrência. Sem `HashMap`.

use alloc::vec::Vec;

use crate::ast::{Asset, Attr, Element, Slot};
use crate::schema::Schema;

/// Atributos na ordem canônica da spec, estável para nomes repetidos.
#[must_use]
pub fn ordered_attrs<'a>(schema: &Schema, element: &Element, attrs: &'a [Attr]) -> Vec<&'a Attr> {
    let spec = schema.element(element.name.text());
    let rank = |name: &str| -> usize {
        spec.and_then(|spec| {
            spec.attrs
                .iter()
                .position(|candidate| candidate.name == name)
                .or_else(|| {
                    schema
                        .globals()
                        .iter()
                        .position(|candidate| candidate.name == name)
                        .map(|index| spec.attrs.len().saturating_add(index))
                })
        })
        .unwrap_or(usize::MAX)
    };
    let mut indexed: Vec<(usize, &Attr)> = attrs.iter().enumerate().collect();
    indexed.sort_by_key(|(index, attr)| (rank(attr.name.text()), *index));
    indexed.into_iter().map(|(_, attr)| attr).collect()
}

/// Assets deduplicados por `AssetKey`, na ordem da primeira ocorrência.
#[must_use]
pub fn dedup_assets(assets: Vec<Asset>) -> Vec<Asset> {
    let mut out: Vec<Asset> = Vec::new();
    for asset in assets {
        if !out
            .iter()
            .any(|existing| existing.key.text() == asset.key.text())
        {
            out.push(asset);
        }
    }
    out
}

/// Slots deduplicados por nome, na ordem de declaração.
#[must_use]
pub fn dedup_slots(slots: Vec<Slot>) -> Vec<Slot> {
    let mut out: Vec<Slot> = Vec::new();
    for slot in slots {
        if !out
            .iter()
            .any(|existing| existing.name.text() == slot.name.text())
        {
            out.push(slot);
        }
    }
    out
}

/// Classes deduplicadas e ordenadas, como texto canônico.
#[must_use]
pub fn canonical_classes<'a>(classes: impl IntoIterator<Item = &'a str>) -> Vec<&'a str> {
    let mut tokens: Vec<&str> = classes.into_iter().collect();
    tokens.sort_unstable();
    tokens.dedup();
    tokens
}
