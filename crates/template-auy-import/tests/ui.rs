//! Provas de compilação: a saída é selada e não existe porta de `String` para markup.

#[test]
fn api_is_sealed() {
    let cases = trybuild::TestCases::new();
    cases.compile_fail("tests/ui/*.rs");
}
