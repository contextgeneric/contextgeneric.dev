use cgp::prelude::*;

pub struct Gift;

impl Gift {
    pub fn wrap_error(&self, label: &str) -> String {
        format!("wrapped: {label}")
    }
}

#[cgp_fn]
#[handle_error]
pub fn label(&self, gift: &Gift) -> Result<String, Error> {
    Ok(gift.wrap_error("fragile"))
}

fn main() {}
