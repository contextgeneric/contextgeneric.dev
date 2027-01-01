use core::fmt::Display;

use cgp::prelude::*;

#[cgp_fn]
pub fn show<Value: Display>(&self, value: Value) -> String {
    format!("{value}")
}

pub struct App;

fn main() {
    App.show::<u8>(1);
}
