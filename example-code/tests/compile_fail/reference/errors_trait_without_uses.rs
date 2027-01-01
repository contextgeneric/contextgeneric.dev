use cgp::prelude::*;

#[cgp_fn]
pub fn get_count(&self, #[implicit] count: u64) -> u64 {
    count
}

#[cgp_fn]
pub fn describe(&self, #[implicit] name: &str) -> String {
    format!("{name} ({})", self.get_count())
}

fn main() {}
