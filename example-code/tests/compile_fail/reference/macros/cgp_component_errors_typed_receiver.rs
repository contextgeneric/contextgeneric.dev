//! `docs/reference/components/cgp_component.md`, *Items of the trait*: a typed receiver loses its type. This is an
//! open bug.

use cgp::prelude::*;

use std::rc::Rc;

#[cgp_component(Runner)]
pub trait CanRun {
    fn run(self: Rc<Self>);
}

fn main() {}
