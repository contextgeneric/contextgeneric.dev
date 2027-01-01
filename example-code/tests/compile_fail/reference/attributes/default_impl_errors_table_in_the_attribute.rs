//! `docs/reference/namespaces/default_impl.md`, *Expansion*: the macro adds the table.

use cgp::prelude::*;

use cgp::core::component::DefaultImpls1;

#[cgp_component(Shower)]
#[prefix(@app in DefaultNamespace)]
pub trait CanShow<Value> {
    fn show(&self, value: &Value) -> String;
}

pub struct App;

#[cgp_impl(new ShowString)]
#[default_impl(String in DefaultImpls1<ShowerComponent, App>)]
impl Shower<String> {
    fn show(&self, value: &String) -> String {
        value.clone()
    }
}

fn main() {}
