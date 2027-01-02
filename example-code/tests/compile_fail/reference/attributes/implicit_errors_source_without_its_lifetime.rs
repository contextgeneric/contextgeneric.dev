//! `docs/reference/fields/implicit.md`, *A field of another argument*: the type of the source
//! has to name each lifetime.

use cgp::prelude::*;

#[derive(HasField)]
pub struct Request<'a> {
    pub path: &'a str,
}

#[cgp_fn]
pub fn path_length(&self, request: &Request<'_>, #[implicit(in request)] path: &str) -> usize {
    path.len()
}

fn main() {}
