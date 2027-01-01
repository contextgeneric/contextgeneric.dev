//! `docs/reference/handlers/dispatch/build_and_set_field.md`, *A field from another*: `sensor`
//! is set too late.

use cgp::prelude::*;

use cgp::core::field::traits::HasField;
use cgp::extra::dispatch::{BuildAndSetField, BuildWithHandlers};
use cgp::extra::handler::ComputerComponent;

#[derive(CgpData)]
pub struct Settings {
    pub sensor: String,
    pub width: usize,
}

#[cgp_producer]
pub fn roof() -> String {
    "/dev/roof".to_owned()
}

#[cgp_computer]
pub fn width_of_name<Partial>(partial: &Partial) -> usize
where
    Partial: HasField<Symbol!("sensor"), Value = String>,
{
    partial.get_field(PhantomData).len()
}

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.extra.handler.ComputerComponent: BuildWithHandlers<Settings, Product![
            BuildAndSetField<Symbol!("width"), WidthOfName>,
            BuildAndSetField<Symbol!("sensor"), Roof>,
        ]>,
    }
}

check_components! {
    App {
        ComputerComponent: ((), ()),
    }
}

fn main() {}
