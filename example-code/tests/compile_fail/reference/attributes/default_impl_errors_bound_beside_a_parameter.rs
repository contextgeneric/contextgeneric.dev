//! `docs/reference/namespaces/default_impl.md`, *Errors*: the error does not name `Debug`.

use cgp::prelude::*;

use core::fmt::Debug;

use cgp::core::component::DefaultImpls1;

#[cgp_component(Shower)]
#[prefix(@app in DefaultNamespace)]
pub trait CanShow<Value> {
    fn show(&self, value: &Value) -> String;
}

#[cgp_impl(new ShowList)]
#[default_impl(Vec<T> in DefaultImpls1<ShowerComponent>)]
impl<T: Debug> Shower<Vec<T>> {
    fn show(&self, value: &Vec<T>) -> String {
        format!("{value:?}")
    }
}

pub struct Secret;

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        for <Value, Provider> in DefaultImpls1<ShowerComponent> {
            @app.ShowerComponent.Value: Provider,
        }
    }
}

check_components! {
    App {
        ShowerComponent: Vec<Secret>,
    }
}

fn main() {}
