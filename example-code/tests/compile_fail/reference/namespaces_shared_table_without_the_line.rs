//! `docs/reference/namespaces/index.md`, *Rules for the group*: the keys of the shared table
//! are paths, and it does not join the namespace.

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

delegate_components! {
    new AppComponents {
        @app.GreeterComponent: GreetHello,
    }
}

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @app: AppComponents,
    }
}

check_components! {
    App {
        GreeterComponent,
    }
}

fn main() {}
