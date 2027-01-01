//! `docs/reference/namespaces/cgp_namespace.md`, *Errors*: the namespace has an entry for the
//! path.

use cgp::prelude::*;

#[cgp_component(Greeter)]
#[prefix(@app in DefaultNamespace)]
pub trait CanGreet {
    fn greet(&self) -> String;
}

#[cgp_impl(new GreetHello)]
impl Greeter {
    fn greet(&self) -> String {
        "Hello!".to_owned()
    }
}

cgp_namespace! {
    new AppNamespace: DefaultNamespace {
        @app.GreeterComponent: GreetHello,
    }
}

pub struct App;

delegate_components! {
    App {
        namespace AppNamespace;

        @app.GreeterComponent: GreetHello,
    }
}

fn main() {}
