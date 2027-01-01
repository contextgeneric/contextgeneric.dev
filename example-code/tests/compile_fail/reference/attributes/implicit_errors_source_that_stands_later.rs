//! `docs/reference/fields/implicit.md`, *A field of another argument*: the source has to stand
//! earlier.

use cgp::prelude::*;

#[cgp_fn]
pub fn host_length<Config>(
    &self,
    #[implicit(in config)] host: &str,
    config: &Config,
) -> usize {
    host.len()
}

fn main() {}
