//! `docs/reference/namespaces/default_impl.md`, *Generic providers*: nothing in the entry fixes
//! the parameter.

use cgp::prelude::*;

use core::fmt::Display;

use cgp::core::component::DefaultImpls1;

#[cgp_component(Shower)]
#[prefix(@app in DefaultNamespace)]
pub trait CanShow<Value> {
    fn show(&self, value: &Value) -> String;
}

#[cgp_impl(new ShowWithDisplay)]
#[default_impl(String in DefaultImpls1<ShowerComponent>)]
impl<Value> Shower<Value>
where
    Value: Display,
{
    fn show(&self, value: &Value) -> String {
        value.to_string()
    }
}

fn main() {}
