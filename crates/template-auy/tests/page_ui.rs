//! Erros de composição de página congelados no limite do tipo.

#[test]
fn page_ui() {
    let cases = trybuild::TestCases::new();
    cases.compile_fail("tests/ui/page_*.rs");
}
