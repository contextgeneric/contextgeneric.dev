//! `docs/reference/handlers/dispatch/downcast_and_handle.md`, *Forms*: the payloads are
//! references.

use cgp::prelude::*;

use cgp::extra::dispatch::{
    DowncastAndHandle, ExtractFieldAndHandle, HandleFieldValue, MatchWithHandlersRef,
};
use cgp::extra::handler::ComputerComponent;

#[derive(CgpData)]
pub enum Message {
    Temperature(f64),
    Storm(String),
    Frost,
}

#[derive(CgpData)]
pub enum Alarm {
    Storm(String),
    Frost,
}

#[cgp_computer]
pub fn show<Value: core::fmt::Display>(value: Value) -> String {
    value.to_string()
}

#[cgp_computer]
pub fn show_alarm(alarm: Alarm) -> String {
    match alarm {
        Alarm::Storm(name) => format!("storm {name}"),
        Alarm::Frost => "frost".to_owned(),
    }
}

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.extra.handler.ComputerComponent: MatchWithHandlersRef<Product![
            ExtractFieldAndHandle<Symbol!("Temperature"), HandleFieldValue<Show>>,
            DowncastAndHandle<Alarm, ShowAlarm>,
        ]>,
    }
}

check_components! {
    App {
        ComputerComponent: <'a> ((), &'a Message),
    }
}

fn main() {}
