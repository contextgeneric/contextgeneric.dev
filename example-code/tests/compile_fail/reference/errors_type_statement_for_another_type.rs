use std::fmt::Error;

use cgp::prelude::*;

pub struct App;

delegate_components! {
    App {
        type Error = String;
    }
}

fn main() {}
