//! `docs/reference/namespaces/cgp_namespace.md`, *Joining*: the namespace has a provider for
//! the trait.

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
    }
}

impl CanGreet for App {
    fn greet(&self) -> String {
        "Hi!".to_owned()
    }
}

fn main() {}
