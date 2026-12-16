//! E2E: documento final com o catálogo de campos, controles enriquecidos e auditoria.
#![expect(
    clippy::expect_used,
    reason = "teste e2e: entradas fixas e válidas; o panic é diagnóstico"
)]
#![expect(
    clippy::too_many_lines,
    reason = "a página inteira é o caso de teste; dividir esconderia a composição"
)]

use html_auy::{
    Action as FormAction, AttrVal, Autocomplete, ChoiceOption, ColorValue, CsrfToken, Field,
    FieldName, FieldState, InputType, LUrl, Label, Lang, Method, Msg, Page, RangeValue, Regions,
    SelectOption, ShellData, Text, View as HtmlView, audit, html,
};
use template_auy::prelude::*;

#[derive(Clone, Copy)]
struct M;

#[derive(Clone, Copy)]
struct NavLabel;

impl Msg for NavLabel {
    fn as_str(self) -> &'static str {
        "Principal"
    }
}
impl Msg for M {
    fn as_str(self) -> &'static str {
        "Campo"
    }
}

fn lang() -> Lang {
    Lang::parse("pt-BR").expect("idioma válido")
}

fn form() -> Markup {
    let action = FormAction::new(LUrl::new("/solicitacoes").expect("rota"));
    let token = CsrfToken::new("token-e2e").expect("csrf");

    let text = Field::text(
        FieldName::new("nome"),
        M,
        &FieldState::new(AttrVal::new("Ana"))
            .required(true)
            .autocomplete(Autocomplete::parse("name").expect("token")),
    );
    let email = Field::input(
        FieldName::new("email"),
        M,
        InputType::Email,
        &FieldState::new(AttrVal::new("ana@example.test"))
            .required(true)
            .autocomplete(Autocomplete::parse("email").expect("token"))
            .help(Text::new("Usado só para o recibo."))
            .error(Text::new("Informe um e-mail válido.")),
    );
    let tel = Field::input(
        FieldName::new("telefone"),
        M,
        InputType::Tel,
        &FieldState::new(AttrVal::new("+55 11 99999-0000"))
            .autocomplete(Autocomplete::parse("tel").expect("token")),
    );
    let url = Field::input(
        FieldName::new("site"),
        M,
        InputType::Url,
        &FieldState::new(AttrVal::new("https://example.test")),
    );
    let password = Field::input(
        FieldName::new("senha"),
        M,
        InputType::Password,
        &FieldState::new(AttrVal::new(""))
            .required(true)
            .autocomplete(Autocomplete::parse("new-password").expect("token")),
    );
    let number = Field::input(
        FieldName::new("quantidade"),
        M,
        InputType::Number,
        &FieldState::new(AttrVal::new("2")),
    );
    let date = Field::input(
        FieldName::new("data"),
        M,
        InputType::Date,
        &FieldState::new(AttrVal::new("2026-12-16")),
    );
    let time = Field::input(
        FieldName::new("hora"),
        M,
        InputType::Time,
        &FieldState::new(AttrVal::new("10:30")),
    );
    let datetime = Field::input(
        FieldName::new("quando"),
        M,
        InputType::DateTimeLocal,
        &FieldState::new(AttrVal::new("2026-12-16T10:30")),
    );
    let month = Field::input(
        FieldName::new("mes"),
        M,
        InputType::Month,
        &FieldState::new(AttrVal::new("2026-12")),
    );
    let week = Field::input(
        FieldName::new("semana"),
        M,
        InputType::Week,
        &FieldState::new(AttrVal::new("2026-W51")),
    );
    let color = Field::color(
        FieldName::new("cor"),
        M,
        ColorValue::new("#3366cc").expect("cor válida"),
        &FieldState::new(AttrVal::new("#3366cc")),
    );
    let range = Field::range(
        FieldName::new("nivel"),
        M,
        RangeValue::stepped(0, 10, 2).expect("intervalo válido"),
        &FieldState::new(AttrVal::new("4")),
    );
    let notes = Field::textarea(
        FieldName::new("descricao"),
        M,
        &FieldState::new(AttrVal::new("Linha 1\nLinha 2"))
            .help(Text::new("Detalhe o pedido."))
            .error(Text::new("Descreva com pelo menos 10 caracteres.")),
    );
    let options = [
        SelectOption::new(AttrVal::new("a"), Text::new("Assunto A")).selected(true),
        SelectOption::new(AttrVal::new("b"), Text::new("Assunto B")),
        SelectOption::new(AttrVal::new("c"), Text::new("Indisponível")).disabled(true),
    ];
    let select = Field::select(
        FieldName::new("assunto"),
        M,
        &options,
        &FieldState::new(AttrVal::new("a")),
    )
    .expect("opções selecionáveis");
    let file = Field::file(
        FieldName::new("anexo"),
        M,
        Some(AttrVal::new("image/png, application/pdf")),
        true,
        &FieldState::new(AttrVal::new("ignorado")).required(true),
    );
    let checkbox = Field::checkbox(
        FieldName::new("aceite"),
        M,
        &FieldState::new(AttrVal::new("sim")).checked(true),
    );
    let choices = [
        ChoiceOption::new(AttrVal::new("email"), Text::new("E-mail")),
        ChoiceOption::new(AttrVal::new("telefone"), Text::new("Telefone")),
    ];
    let group = Field::radio_group(
        FieldName::new("contato"),
        M,
        &choices,
        &FieldState::new(AttrVal::new("")).required(true),
    )
    .expect("grupo selecionável");
    let checks = [
        ChoiceOption::new(AttrVal::new("news"), Text::new("Newsletter")).checked(true),
        ChoiceOption::new(AttrVal::new("offers"), Text::new("Ofertas")),
    ];
    let check_group = Field::checkbox_group(
        FieldName::new("preferencias"),
        M,
        &checks,
        &FieldState::new(AttrVal::new("")),
    )
    .expect("grupo selecionável");

    Form::open(
        &action,
        Method::Post(token),
        html! {
            for field in [
                text,
                email,
                tel,
                url,
                password,
                number,
                date,
                time,
                datetime,
                month,
                week,
                color,
                range,
                notes,
                select,
                file,
                checkbox,
                group,
                check_group,
            ] {
                (field)
            }
            div {
                label for="f-busca" { Text::new("Busca") }
                input type="search" id="f-busca" name="busca" placeholder="Ex.: contraste"
                    autocomplete="off" aria_describedby="f-busca-help" inputmode="search";
                span id="f-busca-help" { Text::new("Filtra os artigos; o placeholder é só uma dica.") }
            }
            div {
                label for="f-qtd" { Text::new("Quantidade exata") }
                input type="number" id="f-qtd" name="qtd" min="1" max="9" step="1"
                    placeholder="1 a 9" aria_describedby="f-qtd-help";
                span id="f-qtd-help" { Text::new("Entre 1 e 9 unidades.") }
            }
            button type="submit" aria_describedby="f-enviar-help" {
                Text::new("Enviar solicitação")
            }
            span id="f-enviar-help" { Text::new("Revise os campos antes de enviar.") }
            button type="reset" { Text::new("Restaurar") }
            button type="button" disabled=(true) { Text::new("Indisponível") }
            button type="button" popovertarget="ajuda-popover" { Text::new("Ajuda rápida") }
            div id="ajuda-popover" popover="hint" { Text::new("Preencha os campos obrigatórios.") }
        },
    )
}

fn page() -> Page {
    let header = html! {
        header {
            nav aria_label=(Label::text(NavLabel)) {
                ul {
                    li { a href=(Href::internal(LUrl::new("/").expect("rota"))) aria_current="page" {
                        Text::new("Início")
                    } }
                    li { a href=(Href::internal(LUrl::new("/artigos").expect("rota"))) {
                        Text::new("Artigos")
                    } }
                }
            }
        }
    };
    let footer = html! {
        footer {
            p { Text::new("AUY · exemplo e2e") }
        }
    };
    let main = html! {
        section aria_labelledby="form-title" {
            h2 id="form-title" { Text::new("Solicitação de contato") }
            p { Text::new("Todos os controles têm rótulo; o placeholder não substitui o nome acessível.") }
            (form())
        }
        section aria_labelledby="tabela-title" {
            h2 id="tabela-title" { Text::new("Resumo") }
            table {
                caption { Text::new("Canais disponíveis") }
                thead { tr { th scope="col" { Text::new("Canal") } th scope="col" { Text::new("Prazo") } } }
                tbody {
                    tr { th scope="row" { Text::new("E-mail") } td { Text::new("1 dia") } }
                    tr { th scope="row" { Text::new("Telefone") } td { Text::new("Imediato") } }
                }
            }
        }
        aside aria_labelledby="ajuda-title" {
            h2 id="ajuda-title" { Text::new("Ajuda") }
            details {
                summary { Text::new("Como revisar o formulário?") }
                p { Text::new("Use Tab para percorrer os campos e leia as mensagens ligadas por aria-describedby.") }
            }
        }
    };

    let data = ShellData::new(
        Text::new("Solicitação acessível"),
        Text::new("Solicitação de contato"),
        lang(),
    )
    .skip(Text::new("Pular para o conteúdo"))
    .description(Text::new(
        "Exemplo e2e do template-auy com controles acessíveis.",
    ))
    .regions(Regions::new().header(header).footer(footer));

    Page::new(&data, HtmlView::new(main))
}

fn attr<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let needle = format!("{name}=\"");
    let start = tag.find(&needle)?.saturating_add(needle.len());
    tag.get(start..)?.split('"').next()
}

#[test]
fn final_document_passes_the_accessibility_audit() {
    let html = page();
    let findings = audit::check(html.markup().as_str());
    assert_eq!(findings, Vec::new(), "auditoria: {findings:?}");
}

#[test]
fn every_control_has_a_name_and_resolved_description() {
    let html = page();
    let text = html.markup().as_str();

    for tag in text.split("<input").skip(1) {
        let tag = tag.split('>').next().unwrap_or("");
        if tag.contains("type=\"hidden\"") {
            continue;
        }
        let id = attr(tag, "id").expect("input com id");
        assert!(attr(tag, "name").is_some(), "input sem name: {tag}");
        let named = text.contains(&format!("<label for=\"{id}\""))
            || attr(tag, "aria-label").is_some()
            || attr(tag, "aria-labelledby").is_some();
        assert!(named, "input sem nome acessível: {tag}");
        if attr(tag, "placeholder").is_some() {
            assert!(
                text.contains(&format!("<label for=\"{id}\"")) || attr(tag, "aria-label").is_some(),
                "placeholder usado como rótulo: {tag}"
            );
        }
        if let Some(described) = attr(tag, "aria-describedby") {
            for target in described.split(' ') {
                assert!(
                    text.contains(&format!("id=\"{target}\"")),
                    "aria-describedby aponta para {target} inexistente"
                );
            }
        }
    }

    for tag in text.split("<button").skip(1) {
        let tag = tag.split('>').next().unwrap_or("");
        assert!(attr(tag, "type").is_some(), "button sem type: {tag}");
    }

    assert!(text.contains("<html lang=\"pt-BR\">"));
    assert!(text.contains("<main id=\"main\""));
    assert!(text.contains("class=\"skip-link\" href=\"#main\""));
    assert!(text.contains("Pular para o conteúdo"));
    assert!(text.contains("<h1>Solicitação de contato</h1>"));
    assert!(!text.contains("onclick="));
}
