//! Operações, caminhos e permissões são conjuntos fechados de metadados.

use template_auy::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Op {
    Save,
}

impl Operation for Op {
    fn id(self) -> &'static str {
        match self {
            Self::Save => "save",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Permit {
    Write,
}

impl Permission for Permit {
    fn id(self) -> &'static str {
        match self {
            Self::Write => "write",
        }
    }
}

struct Route;

impl Path for Route {
    fn as_str(&self) -> &'static str {
        "/save"
    }
}

struct AddOne;

impl ServerFn<u32, u32> for AddOne {
    type Error = &'static str;

    fn call(input: u32) -> Result<u32, Self::Error> {
        Ok(input.saturating_add(1))
    }
}

#[test]
fn action_is_metadata_and_method_is_closed() {
    let action = Action::new(Op::Save, Method::Get);
    assert_eq!(action.operation_id(), "save");
    assert_eq!(action.method().as_str(), "get");
    assert_eq!(action.partial_id(), None);
    assert_eq!(action.swap(), Swap::None);
    assert_eq!(Permit::Write.id(), "write");
    assert_eq!(Route.as_str(), "/save");
}

#[test]
fn server_fn_is_typed() {
    assert_eq!(AddOne::call(1), Ok(2));
}
