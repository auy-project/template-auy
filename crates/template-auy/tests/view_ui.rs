//! Erros de `view!` congelados no limite da macro.

#[test]
fn view_ui() {
    let cases = trybuild::TestCases::new();
    cases.compile_fail("tests/ui/view_*.rs");
}
