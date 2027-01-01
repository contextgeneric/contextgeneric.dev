//! `docs/reference/checking/check_components.md`, *Errors*: the error for the name of the type
//! stands at the component.

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_impl(new GreetAny)]
impl Greeter {
    fn greet(&self) {}
}

pub struct App;

delegate_components! {
    App {
        GreeterComponent: GreetAny,
    }
}

check_components! {
    Ap {
        GreeterComponent,
    }
}

fn main() {}
