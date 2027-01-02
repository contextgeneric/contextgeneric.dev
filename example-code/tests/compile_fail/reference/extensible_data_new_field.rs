//! `docs/reference/extensible-data/index.md`, *Example*: nothing sets the new field.

use cgp::prelude::*;

use cgp::core::field::impls::CanBuildFrom;
use cgp::core::field::traits::{BuildField, FinalizeBuild, HasBuilder};
#[derive(CgpData)]
pub struct Person {
    pub first_name: String,
    pub last_name: String,
}

#[derive(CgpData)]
pub struct Employee {
    pub employee_id: u64,
    pub email: String,
    pub first_name: String,
    pub last_name: String,
}

pub fn hire(person: Person, employee_id: u64) -> Employee {
    Employee::builder()
        .build_from(person)
        .build_field(PhantomData::<Symbol!("employee_id")>, employee_id)
        .finalize_build()
}

fn main() {}
