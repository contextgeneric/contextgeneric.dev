use cgp::prelude::*;

#[cgp_type]
pub trait HasScalarType {
    type Scalar;
}

#[cgp_component(Doubler)]
#[use_type(HasScalarType.Scalar)]
pub trait CanDouble {
    fn double(&self, value: Scalar) -> Scalar;
}

#[cgp_impl(new DoubleByAdding)]
#[use_type(HasScalarType.Scalar)]
impl Doubler
where
    Scalar: Copy + core::ops::Add<Output = Scalar>,
{
    fn double(&self, value: Scalar) -> Scalar {
        value + value
    }
}

pub struct App;

delegate_and_check_components! {
    App {
        DoublerComponent: DoubleByAdding,
    }
}

fn main() {}
