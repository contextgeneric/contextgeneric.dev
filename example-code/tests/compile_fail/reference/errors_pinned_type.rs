use cgp::prelude::*;

#[cgp_type]
pub trait HasScalarType {
    type Scalar;
}

#[cgp_component(AreaCalculator)]
#[use_type(HasScalarType.Scalar)]
pub trait CanCalculateArea {
    fn area(&self) -> Scalar;
}

#[cgp_impl(new FixedArea)]
#[use_type(HasScalarType.{Scalar = f64})]
impl AreaCalculator {
    fn area(&self) -> Scalar {
        1.0
    }
}

pub struct Rectangle;

delegate_and_check_components! {
    Rectangle {
        type scalar_type_provider::Scalar = u32;

        AreaCalculatorComponent: FixedArea,
    }
}

fn main() {}
