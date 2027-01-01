use cgp::prelude::*;

#[cgp_auto_dispatch]
pub trait HasLength {
    fn length(&self) -> usize;
}

impl HasLength for String {
    fn length(&self) -> usize {
        self.len()
    }
}

fn main() {}
