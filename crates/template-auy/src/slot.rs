//! Slots nomeados: metadado declarado pela view.

/// Slot nomeado declarado pela view.
///
/// `empty` é `true` quando o slot não tem conteúdo: nesse caso nenhum elemento wrapper é
/// emitido, o slot projeta nada.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SlotMeta {
    /// Nome do slot, sempre literal na autoria.
    pub name: &'static str,
    /// `true` quando o slot não tem conteúdo e não emite wrapper.
    pub empty: bool,
}
