//! `docs/reference/abstract-types/use_type.md`, *Errors*: the signature takes the key for the
//! type.

use cgp::prelude::*;

pub mod types {
    use cgp::prelude::*;

    #[cgp_type]
    pub trait HasScalarType {
        type Scalar;
    }
}

pub mod reset {
    use cgp::prelude::*;

    use super::types::scalar_type_provider::Scalar;

    #[cgp_component(Zero)]
    pub trait CanZero {
        fn zero(&self) -> Scalar;
    }
}

use reset::{Zero, ZeroComponent};
use types::HasScalarType;

#[cgp_impl(new DefaultZero)]
#[use_type(HasScalarType.Scalar)]
impl Zero
where
    Scalar: Default,
{
    fn zero(&self) -> Scalar {
        Scalar::default()
    }
}

fn main() {}
