//! `docs/reference/handlers/components/cgp_computer.md`, *Fallible functions*: the macro cannot
//! see the error type.

use cgp::prelude::*;

use anyhow::Result;

#[cgp_computer]
pub fn check(value: u8) -> Result<u8> {
    Ok(value)
}

fn main() {}
