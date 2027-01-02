//! `docs/reference/namespaces/cgp_namespace.md`, *Entries*: the loop writes an entry for every
//! key of the other namespace.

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
    new AppNamespace {
        for <Value, Provider> in DefaultShowers {
            Value: Provider,
        }

        bool: ShowWithDebug,
    }
}

fn main() {}
