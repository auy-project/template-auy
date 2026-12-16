//! Página de contato acessível: shell, campo rotulado, placeholder como dica e botões tipados.
//!
//! Execute com `cargo run -p template-auy --example accessible_form`.

#![expect(
    clippy::expect_used,
    reason = "exemplo: entradas fixas e válidas; o panic é diagnóstico"
)]

use std::io::Write;

use html_auy::{
    Action as FormAction, AttrVal, Autocomplete, CsrfToken, Field, FieldName, FieldState, LUrl,
    Label, Lang, Method, Msg, Page, Regions, ShellData, Text, View as HtmlView, html,
};
use template_auy::prelude::*;

#[derive(Clone, Copy)]
struct FieldLabel;

impl Msg for FieldLabel {
    fn as_str(self) -> &'static str {
        "Mensagem"
    }
}

#[derive(Clone, Copy)]
struct NavLabel;

impl Msg for NavLabel {
    fn as_str(self) -> &'static str {
        "Principal"
    }
}

fn main() {
    let lang = Lang::parse("pt-BR").expect("idioma válido");
    let action = FormAction::new(LUrl::new("/contato").expect("rota"));
    let token = CsrfToken::new("token-do-exemplo").expect("csrf");

    let form = Form::open(
        &action,
        Method::Post(token),
        html! {
            (Field::text(
                FieldName::new("nome"),
                FieldLabel,
                &FieldState::new(AttrVal::new("Ana"))
                    .required(true)
                    .autocomplete(Autocomplete::parse("name").expect("token")),
            ))
            div {
                label for="busca" { Text::new("Busca") }
                input type="search" id="busca" name="busca" placeholder="Ex.: contraste"
                    aria_describedby="busca-help";
                span id="busca-help" { Text::new("O placeholder é uma dica; o rótulo é o nome acessível.") }
            }
            button type="submit" { Text::new("Enviar") }
            button type="reset" { Text::new("Limpar") }
        },
    );

    let header = html! {
        header {
            nav aria_label=(Label::text(NavLabel)) {
                a href=(Href::internal(LUrl::new("/").expect("rota"))) aria_current="page" {
                    Text::new("Início")
                }
            }
        }
    };
    let footer = html! {
        footer { p { Text::new("Exemplo do template-auy") } }
    };
    let main = html! {
        section aria_labelledby="contato" {
            h2 id="contato" { Text::new("Fale conosco") }
            p { Text::new("Todos os controles têm rótulo e os botões declaram o tipo.") }
            (form)
        }
    };
    let data = ShellData::new(Text::new("Contato acessível"), Text::new("Contato"), lang)
        .skip(Text::new("Pular para o conteúdo"))
        .description(Text::new("Exemplo acessível do template-auy."))
        .regions(Regions::new().header(header).footer(footer));
    let page = Page::new(&data, HtmlView::new(main));

    let mut stdout = std::io::stdout();
    if stdout.write_all(page.markup().as_str().as_bytes()).is_err() {
        std::process::exit(1);
    }
}
