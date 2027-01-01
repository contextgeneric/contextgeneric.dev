//! *Implicit arguments*, under *Borrow, copy, and clone*: an owned `String` without `CloneField`.

use cgp::prelude::*;

#[cgp_fn]
pub fn signature(&self, #[implicit] author: String) -> String {
    format!("by {author}")
}

#[derive(HasField)]
pub struct Letter {
    pub author: String,
}

pub fn sign(letter: &Letter) -> String {
    letter.signature()
}

fn main() {}
