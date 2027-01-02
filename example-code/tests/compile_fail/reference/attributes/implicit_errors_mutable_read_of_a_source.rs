//! `docs/reference/fields/implicit.md`, *A field of another argument*: the read is never
//! mutable.

use cgp::prelude::*;

#[cgp_fn]
pub fn reset<Config>(&self, config: &mut Config, #[implicit(in config)] port: &mut u16) {
    *port = 0;
}

fn main() {}
