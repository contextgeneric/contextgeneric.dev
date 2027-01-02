//! `docs/reference/handlers/components/computer_ref.md`, *Forms*: the output has no lifetime to
//! name.

use cgp::prelude::*;

use cgp::extra::handler::{ComputerRef, ComputerRefComponent};

#[cgp_impl(new FirstWord)]
impl<Code> ComputerRef<Code, str> {
    type Output = &str;

    fn compute_ref(&self, _code: PhantomData<Code>, text: &str) -> &str {
        text.split(' ').next().unwrap_or(text)
    }
}

fn main() {}
