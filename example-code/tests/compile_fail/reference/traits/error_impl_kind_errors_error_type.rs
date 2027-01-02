use core::fmt;

use cgp::core::base::traits::ErrorImplKind;
use cgp::core::base::types::IsUnimplemented;

#[derive(Debug)]
pub struct Rejected(pub u16);

impl fmt::Display for Rejected {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "rejected with {}", self.0)
    }
}

impl core::error::Error for Rejected {}

impl ErrorImplKind for Rejected {
    type Kind = IsUnimplemented;
}

fn main() {}
