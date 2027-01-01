//! `docs/reference/abstract-types/cgp_type.md`, *Errors*: two traits differ only in capitals.

use cgp::prelude::*;

#[cgp_type]
pub trait HasHTTPType {
    type HTTP;
}

#[cgp_type]
pub trait HasHttpType {
    type Http;
}

fn main() {}
