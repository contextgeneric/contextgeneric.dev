use cgp::prelude::*;

#[cgp_fn]
#[handle_error]
pub fn parse_port(&self, text: &str) -> Result<u16, Error> {
    text.parse::<u16>().raise_error()
}

fn main() {}
