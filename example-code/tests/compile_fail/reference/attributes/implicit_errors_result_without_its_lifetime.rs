//! `docs/reference/fields/implicit.md`, *A field of another argument*: Rust ties the result to
//! `&self`.

use cgp::prelude::*;

#[cgp_fn]
pub fn host_of<Config>(&self, config: &Config, #[implicit(in config)] host: &String) -> &String {
    host
}

fn main() {}
