//! `docs/reference/namespaces/cgp_namespace.md`, *Entries*: the statement answers every key, so
//! no entry can stand beside it.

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
        namespace DefaultShowers;

        bool: ShowWithDebug,
    }
}

fn main() {}
