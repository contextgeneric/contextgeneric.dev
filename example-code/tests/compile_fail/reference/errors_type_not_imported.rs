use cgp::prelude::*;

#[cgp_fn]
pub fn check_port(&self, port: u16) -> Result<u16, Self::Error> {
    Ok(port)
}

fn main() {}
