//! `docs/reference/abstract-types/use_type.md`, *Errors*: a parameter of a method has the name
//! of the import.

use cgp::prelude::*;

#[cgp_component(Returner)]
pub trait CanReturn {
    fn same<Error>(&self, error: Error) -> Error;
}

#[cgp_impl(new ReturnSame)]
#[use_type(HasErrorType.Error)]
impl Returner {
    fn same<Error>(&self, error: Error) -> Error {
        error
    }
}

fn main() {}
