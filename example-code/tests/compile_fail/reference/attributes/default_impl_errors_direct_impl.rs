//! `docs/reference/namespaces/default_impl.md`, *Errors*: a direct impl is no provider.

use cgp::prelude::*;

#[cgp_component(Greeter)]
#[prefix(@app in DefaultNamespace)]
pub trait CanGreet {
    fn greet(&self) -> String;
}

cgp_namespace! {
    new AppNamespace: DefaultNamespace
}

pub struct App;

#[cgp_impl(Self)]
#[default_impl(@app.GreeterComponent in AppNamespace)]
impl CanGreet for App {
    fn greet(&self) -> String {
        "Hi!".to_owned()
    }
}

pub struct Other;

delegate_components! {
    Other {
        namespace AppNamespace;
    }
}

check_components! {
    Other {
        GreeterComponent,
    }
}

fn main() {}
