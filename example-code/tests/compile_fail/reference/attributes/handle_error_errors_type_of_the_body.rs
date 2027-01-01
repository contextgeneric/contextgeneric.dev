use cgp::prelude::*;

#[cgp_fn]
#[handle_error]
pub fn parse_port(&self, raw: &str) -> Result<u16, Error> {
    use core::num::ParseIntError;

    raw.parse::<u16>().raise_error::<ParseIntError>()
}

fn main() {}
