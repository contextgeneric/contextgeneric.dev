//! `docs/reference/namespaces/default_impl.md`, *Generic providers*: nothing in the entry fixes
//! the context.

use cgp::prelude::*;

use cgp::core::component::DefaultImpls1;

#[cgp_component(Shower)]
#[prefix(@app in DefaultNamespace)]
pub trait CanShow<Value> {
    fn show(&self, value: &Value) -> String;
}

#[cgp_impl(new ShowString)]
#[default_impl(String in DefaultImpls1<ShowerComponent>)]
impl<Context> Shower<String> for Context {
    fn show(&self, value: &String) -> String {
        value.clone()
    }
}

fn main() {}
