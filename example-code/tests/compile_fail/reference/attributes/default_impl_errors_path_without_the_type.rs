//! `docs/reference/namespaces/default_impl.md`, *Errors*: the key lacks the type of the
//! parameter.

use cgp::prelude::*;

#[cgp_component(Shower)]
#[prefix(@app in DefaultNamespace)]
pub trait CanShow<Value> {
    fn show(&self, value: &Value) -> String;
}

cgp_namespace! {
    new AppNamespace: DefaultNamespace
}

#[cgp_impl(new ShowString)]
#[default_impl(@app.ShowerComponent in AppNamespace)]
impl Shower<String> {
    fn show(&self, value: &String) -> String {
        value.clone()
    }
}

pub struct App;

delegate_components! {
    App {
        namespace AppNamespace;
    }
}

check_components! {
    App {
        ShowerComponent: String,
    }
}

fn main() {}
