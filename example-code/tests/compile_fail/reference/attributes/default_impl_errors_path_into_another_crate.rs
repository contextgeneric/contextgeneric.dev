//! `docs/reference/namespaces/default_impl.md`, *Errors*: neither the path nor the namespace
//! belongs to this crate.

use cgp::prelude::*;

#[cgp_component(Shower)]
#[prefix(@app in DefaultNamespace)]
pub trait CanShow<Value> {
    fn show(&self, value: &Value) -> String;
}

#[cgp_impl(new ShowString)]
#[default_impl(@app.ShowerComponent.String in DefaultNamespace)]
impl Shower<String> {
    fn show(&self, value: &String) -> String {
        value.clone()
    }
}

fn main() {}
