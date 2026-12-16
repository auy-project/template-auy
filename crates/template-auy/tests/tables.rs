//! Tabela estrutural do `html-auy` composta numa `view!`, com linhas vindas de dados em runtime.

use html_auy::{
    Caption, DataCell, HeaderCell, Label, Msg, Phrasing, Render, Row, Table, TableBody, TableHead,
    Text,
};
use template_auy::prelude::*;

#[derive(Clone, Copy)]
struct ScrollLabel;

impl Msg for ScrollLabel {
    fn as_str(self) -> &'static str {
        "Tabela de vendas"
    }
}

#[test]
fn table_rows_from_runtime_data_compose_into_view() {
    let Some(caption) = Caption::new(Phrasing::text(Text::new("Vendas por mês"))) else {
        return;
    };
    let head = TableHead::new(Row::new(
        HeaderCell::column(Phrasing::text(Text::new("Mês"))).into(),
    ));
    let mut body = TableBody::new();
    for (month, amount) in [("Janeiro", "R$ 50"), ("Fevereiro", "R$ 60")] {
        let Some(row) = Row::from_cells([
            HeaderCell::row(Phrasing::text(Text::new(month))).into(),
            DataCell::new(Text::new(amount).render()).into(),
        ]) else {
            return;
        };
        body = body.row(row);
    }
    let Ok(markup) = Table::new(caption, head, body)
        .scrollable(Label::text(ScrollLabel))
        .render()
    else {
        return;
    };
    let view = view! { (markup) };
    assert_eq!(view.as_str(), markup.as_str());
    assert!(view.as_str().contains("<th scope=\"col\">Mês</th>"));
    assert!(view.as_str().contains("<th scope=\"row\">Fevereiro</th>"));
}
