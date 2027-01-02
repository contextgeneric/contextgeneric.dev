//! `docs/reference/namespaces/cgp_namespace.md`, *Errors*: a loop reads a namespace, and not a
//! table.

use cgp::prelude::*;

use core::fmt::{Debug, Display};

#[cgp_component(Shower)]
#[prefix(@app in DefaultNamespace)]
pub trait CanShow<Value> {
    fn show(&self, value: &Value) -> String;
}

#[cgp_impl(new ShowWithDisplay)]
impl<Value> Shower<Value>
where
    Value: Display,
{
    fn show(&self, value: &Value) -> String {
        value.to_string()
    }
}

#[cgp_impl(new ShowWithDebug)]
impl<Value> Shower<Value>
where
    Value: Debug,
{
    fn show(&self, value: &Value) -> String {
        format!("{value:?}")
    }
}

delegate_components! {
    new DefaultShowers {
        [String, u64]: ShowWithDisplay,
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

fn main() {}
