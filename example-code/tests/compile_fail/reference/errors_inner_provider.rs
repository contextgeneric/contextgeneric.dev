use cgp::prelude::*;

#[cgp_component(AreaCalculator)]
pub trait CanCalculateArea {
    fn area(&self) -> f64;
}

#[cgp_impl(new BaseArea)]
impl AreaCalculator {
    fn area(&self, #[implicit] base_area: f64) -> f64 {
        base_area
    }
}

#[cgp_impl(new ScaledArea<Inner>)]
#[use_provider(Inner: AreaCalculator)]
impl<Inner> AreaCalculator {
    fn area(&self, #[implicit] scale_factor: f64) -> f64 {
        Inner::area(self) * scale_factor * scale_factor
    }
}

#[derive(HasField)]
pub struct Rectangle {
    pub scale_factor: f64,
}

delegate_and_check_components! {
    Rectangle {
        AreaCalculatorComponent: ScaledArea<BaseArea>,
    }
}

fn main() {}
