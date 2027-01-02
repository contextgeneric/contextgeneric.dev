//! `docs/reference/namespaces/cgp_namespace.md`, *Errors*: both loops have the same form of
//! key.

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

cgp_namespace! {
    new DefaultShowers {
        [String, u64]: ShowWithDisplay,
    }
}

cgp_namespace! {
    new MoreShowers {
        bool: ShowWithDebug,
    }
}

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        for <Value, Provider> in DefaultShowers {
            @app.ShowerComponent.Value: Provider,
        }

        for <Value, Provider> in MoreShowers {
            @app.ShowerComponent.Value: Provider,
        }
    }
}

fn main() {}
