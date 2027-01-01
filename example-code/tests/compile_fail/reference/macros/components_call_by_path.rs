//! `docs/reference/components/index.md`, *Rules for the group*: a call by path is ambiguous
//! where both traits are imported.

use cgp::prelude::*;

#[cgp_component(Maker)]
pub trait CanMake {
    fn make() -> u32;
}

#[cgp_impl(new MakeOne)]
impl Maker {
    fn make() -> u32 {
        1
    }
}

pub struct App;

delegate_components! {
    App {
        MakerComponent: MakeOne,
    }
}

pub fn call() -> u32 {
    App::make()
}

fn main() {}
