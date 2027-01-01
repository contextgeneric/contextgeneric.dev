//! `docs/reference/dependencies/impl_generics.md`, *Errors*: a parameter that no field decides.

use core::fmt::Display;

use cgp::prelude::*;

// error[E0207]: the type parameter `Name` is not constrained by the impl trait, self type, or
//               predicates
#[cgp_fn]
#[impl_generics(Name: Display)]
pub fn greet(&self) -> String {
    "Hello!".to_owned()
}

fn main() {}
