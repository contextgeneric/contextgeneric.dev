//! `docs/reference/namespaces/default_impl.md`, *Errors*: two providers register for one type.

use cgp::prelude::*;

use cgp::core::component::DefaultImpls1;

#[cgp_component(Shower)]
#[prefix(@app in DefaultNamespace)]
pub trait CanShow<Value> {
    fn show(&self, value: &Value) -> String;
}

#[cgp_impl(new ShowString)]
#[default_impl(String in DefaultImpls1<ShowerComponent>)]
impl Shower<String> {
    fn show(&self, value: &String) -> String {
        value.clone()
    }
}

#[cgp_impl(new ShowClone)]
#[default_impl(String in DefaultImpls1<ShowerComponent>)]
impl Shower<String> {
    fn show(&self, value: &String) -> String {
        value.clone()
    }
}

fn main() {}
