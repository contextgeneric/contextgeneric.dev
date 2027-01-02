//! `docs/reference/namespaces/path.md`, *Errors*: a word with `_` in front is read as a type.

use cgp::prelude::*;

pub type Route = Path!(@_app);

fn main() {}
