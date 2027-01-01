//! `docs/reference/fields/implicit.md`, *The type of the argument*: an option of an unsized
//! type is refused.

use cgp::prelude::*;

#[cgp_fn]
pub fn tag_count(&self, #[implicit] tags: Option<&[u8]>) -> usize {
    tags.map_or(0, |tags| tags.len())
}

fn main() {}
