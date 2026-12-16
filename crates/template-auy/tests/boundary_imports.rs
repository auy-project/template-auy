//! A view não expõe tipos de transporte, sessão, principal ou roteador.

#[test]
fn boundary_imports() {
    let cases = trybuild::TestCases::new();
    cases.compile_fail("tests/ui/boundary_imports.rs");
}
