//! `docs/reference/namespaces/cgp_namespace.md`, *Errors*: the loop does not see the entry for
//! `str`.

use cgp::prelude::*;

use core::fmt::{Debug, Display};

#[cgp_component(Shower)]
#[prefix(@app in DefaultNamespace)]
pub trait CanShow<Value: ?Sized> {
    fn show(&self, value: &Value) -> String;
}

#[cgp_impl(new ShowWithDisplay)]
impl<Value: ?Sized> Shower<Value>
where
    Value: Display,
{
    fn show(&self, value: &Value) -> String {
        value.to_string()
    }
}

#[cgp_impl(new ShowWithDebug)]
impl<Value: ?Sized> Shower<Value>
where
    Value: Debug,
{
    fn show(&self, value: &Value) -> String {
        format!("{value:?}")
    }
}

cgp_namespace! {
    new DefaultShowers {
        str: ShowWithDisplay,
    }
}

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        for <Value, Provider> in DefaultShowers {
            @app.ShowerComponent.Value: Provider,
        }
    }
}

check_components! {
    App {
        ShowerComponent: str,
    }
}

fn main() {}
