//! *Namespaces*, under *One entry for a whole path*: `open` on a component that has a prefix.

use cgp::prelude::*;

#[cgp_component(Shower)]
#[prefix(@app in DefaultNamespace)]
pub trait CanShow<Value> {
    fn show(&self, value: &Value) -> String;
}

pub struct ReportApp;

delegate_components! {
    ReportApp {
        namespace DefaultNamespace;
        open ShowerComponent;

        @ShowerComponent.String: ShowText,
        @ShowerComponent.u64: ShowNumber,
    }
}

#[cgp_impl(new ShowText)]
impl Shower<String> {
    fn show(&self, value: &String) -> String {
        value.clone()
    }
}

#[cgp_impl(new ShowNumber)]
impl Shower<u64> {
    fn show(&self, value: &u64) -> String {
        value.to_string()
    }
}

fn main() {}
