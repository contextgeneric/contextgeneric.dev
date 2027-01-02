//! `docs/reference/dependencies/use_provider.md`, *Errors*: `self.area()` in a provider of the
//! area asks the table, which names the same provider.

use cgp::prelude::*;

#[cgp_component(AreaCalculator)]
pub trait CanCalculateArea {
    fn area(&self) -> f64;
}

#[cgp_impl(new ScaledArea)]
#[uses(CanCalculateArea)]
impl AreaCalculator {
    fn area(&self, #[implicit] scale: f64) -> f64 {
        self.area() * scale * scale
    }
}

#[derive(HasField)]
pub struct Room {
    pub scale: f64,
}

delegate_components! {
    Room {
        AreaCalculatorComponent: ScaledArea,
    }
}

check_components! {
    Room {
        AreaCalculatorComponent,
    }
}

fn main() {}
