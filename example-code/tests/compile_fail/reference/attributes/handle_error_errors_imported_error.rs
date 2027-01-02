use std::io::Error;

use cgp::prelude::*;

#[cgp_fn]
#[handle_error]
pub fn connect(&self) -> Result<(), Error> {
    Err(Error::other("offline")).raise_error::<std::io::Error>()
}

fn main() {}
