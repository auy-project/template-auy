//! Erros de `@asset` congelados no limite da macro.

#[test]
fn asset_ui() {
    let cases = trybuild::TestCases::new();
    cases.compile_fail("tests/ui/asset_*.rs");
}
