//! `docs/reference/abstract-types/index.md`, *Rules for the group*: a `type` statement stands
//! before the entries.

use cgp::prelude::*;

#[cgp_type]
pub trait HasScalarType {
    type Scalar;
}

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_impl(new GreetHello)]
impl Greeter {
    fn greet(&self) {}
}

pub struct App;

delegate_components! {
    App {
        GreeterComponent: GreetHello,

        type scalar_type_provider::Scalar = f64;
    }
}

fn main() {}
