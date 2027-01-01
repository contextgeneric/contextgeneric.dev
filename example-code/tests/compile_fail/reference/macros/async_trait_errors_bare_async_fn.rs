//! `docs/reference/components/async_trait.md`, *Expansion*: the lint that the attribute allows.

use cgp::prelude::*;

#[deny(async_fn_in_trait)]
pub trait CanFetch {
    async fn fetch(&self, id: &str) -> Vec<u8>;
}

fn main() {}
