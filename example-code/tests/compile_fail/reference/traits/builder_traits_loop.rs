//! `docs/reference/extensible-data/builder-traits/index.md`, *Rules for the group*: each step
//! returns another type.

use cgp::prelude::*;

use cgp::core::field::traits::{BuildField, HasBuilder};

#[derive(BuildField)]
pub struct Order {
    pub item: String,
    pub created_at: u64,
}

pub fn last_item(items: Vec<String>) {
    let mut order = Order::builder();

    for item in items {
        order = order.build_field(PhantomData::<Symbol!("item")>, item);
    }
}

fn main() {}
