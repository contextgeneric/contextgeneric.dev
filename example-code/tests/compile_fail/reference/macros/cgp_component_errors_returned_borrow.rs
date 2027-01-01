//! `docs/reference/components/cgp_component.md`, *Errors*: a returned borrow beside a second borrowed
//! argument needs a written lifetime. This is an open bug.

use cgp::prelude::*;

#[cgp_component(Finder)]
pub trait CanFind {
    fn find(&self, key: &str) -> &str;
}

fn main() {}
