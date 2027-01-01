use core::num::ParseIntError;

use cgp::prelude::*;

macro_rules! checked {
    ($body:expr) => {
        #[cgp_fn]
        #[handle_error]
        pub fn check(&self) -> Result<u16, Error> {
            $body
        }
    };
}

checked!("80".parse::<u16>().raise_error::<ParseIntError>());

fn main() {}
