//! `docs/reference/extensible-data/shapes/index.md`, *Rules for the group*: `CgpData` includes
//! `HasField`.

use cgp::prelude::*;

#[derive(CgpData, HasField)]
pub struct Person {
    pub name: String,
}

fn main() {}
