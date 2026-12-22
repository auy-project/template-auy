//! Perfil `minified`: golden determinístico, uma linha fora de elementos preservados.

use template_auy_release::{MinifyError, minify_document};

const CANONICAL: &str = "<!DOCTYPE html><html lang=\"pt-BR\"><head><title>LOTEP</title></head><body><main><h1>LOTEP</h1><p>Olá mundo</p></main></body></html>";

#[test]
fn canonical_document_is_unchanged() {
    assert_eq!(minify_document(CANONICAL), Ok(CANONICAL.to_string()));
}

#[test]
fn pretty_document_becomes_one_line_and_drops_comments() {
    let input = "<!DOCTYPE html>\n<html lang=\"pt-BR\">\n  <head>\n    <title>LOTEP</title>\n    <!-- remover -->\n  </head>\n  <body>\n    <a href=\"/a\">Início</a>\n    <a href=\"/b\">Sobre</a>\n  </body>\n</html>\n";
    let minified = minify_document(input).expect("documento válido");
    assert_eq!(
        minified,
        "<!DOCTYPE html> <html lang=\"pt-BR\"> <head> <title>LOTEP</title> </head> <body> <a href=\"/a\">Início</a> <a href=\"/b\">Sobre</a> </body> </html>"
    );
    assert!(!minified.contains('\n'));
    assert!(!minified.contains("remover"));
    assert!(minified.len() < input.len());
    assert_eq!(minify_document(input), Ok(minified));
}

#[test]
fn preserved_elements_keep_whitespace_byte_for_byte() {
    let input = "<div>\n  <pre>  a\n    b\n</pre>\n  <textarea>linha 1\nlinha 2</textarea>\n  <style>a {\n  color: red;\n}</style>\n  <script>const x = \"a\\n\";\n// comentário\n</script>\n</div>";
    let minified = minify_document(input).expect("documento válido");
    assert!(minified.contains("<pre>  a\n    b\n</pre>"));
    assert!(minified.contains("<textarea>linha 1\nlinha 2</textarea>"));
    assert!(minified.contains("<style>a {\n  color: red;\n}</style>"));
    assert!(minified.contains("<script>const x = \"a\\n\";\n// comentário\n</script>"));
    assert!(!minified.starts_with('\n'));
}

#[test]
fn quoted_gt_and_conditional_comment_are_preserved() {
    let input = "<div data-x=\"a > b\">x</div>\n<!--[if IE]><p>legado</p><![endif]-->\n";
    let minified = minify_document(input).expect("documento válido");
    assert_eq!(
        minified,
        "<div data-x=\"a > b\">x</div> <!--[if IE]><p>legado</p><![endif]-->"
    );
}

#[test]
fn multiline_tag_attributes_are_compacted_outside_quotes() {
    let input = "<div\n  class=\"a\"\n  data-x=\"1 > 2\"\n>\ntexto\n</div>";
    assert_eq!(
        minify_document(input),
        Ok("<div class=\"a\" data-x=\"1 > 2\"> texto </div>".to_string())
    );
}

#[test]
fn literal_less_than_is_copied_as_text() {
    assert_eq!(
        minify_document("<p>1 < 2</p>"),
        Ok("<p>1 < 2</p>".to_string())
    );
}

#[test]
fn unterminated_constructs_fail_loudly() {
    assert_eq!(
        minify_document("<p>x</p><!-- sem fim"),
        Err(MinifyError::UnterminatedComment)
    );
    assert_eq!(
        minify_document("<p>x</p><div"),
        Err(MinifyError::UnterminatedTag)
    );
    assert_eq!(
        minify_document("<script>const x = 1;"),
        Err(MinifyError::UnterminatedElement("script"))
    );
    assert_eq!(
        minify_document("<pre>texto"),
        Err(MinifyError::UnterminatedElement("pre"))
    );
}
