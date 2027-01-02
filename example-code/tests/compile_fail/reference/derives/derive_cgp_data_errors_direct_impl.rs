//! `docs/reference/extensible-data/shapes/derive_cgp_data.md`, *Wiring of an unfinished
//! struct*: the impl is for the finished type alone.

use cgp::prelude::*;

use cgp::core::field::traits::{BuildField, HasBuilder};
#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> String;
}

#[derive(CgpData)]
pub struct App {
    pub name: String,
    pub port: u16,
}

impl CanGreet for App {
    fn greet(&self) -> String {
        self.name.clone()
    }
}

pub fn greet_early() -> String {
    App::builder()
        .build_field(PhantomData::<Symbol!("name")>, "the server".to_owned())
        .greet()
}

fn main() {}
