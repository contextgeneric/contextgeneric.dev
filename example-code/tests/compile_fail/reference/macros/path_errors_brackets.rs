//! `docs/reference/namespaces/path.md`, *Forms*: the macro takes no brackets.

use cgp::prelude::*;

pub type Route = Path!(@app.[auth, api]);

fn main() {}
