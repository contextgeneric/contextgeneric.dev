//! `docs/reference/extensible-data/builder-traits/index.md`, *Rules for the group*: the item is
//! set two times.

use cgp::prelude::*;

use cgp::core::field::traits::{BuildField, FinalizeBuild, HasBuilder};
pub fn stamp<Partial>(partial: Partial, now: u64) -> Partial::Output
where
    Partial: BuildField<Symbol!("created_at"), Value = u64>,
{
    partial.build_field(PhantomData, now)
}

#[derive(BuildField)]
pub struct Order {
    pub item: String,
    pub created_at: u64,
}

pub fn new_order(item: String, now: u64) -> Order {
    stamp(Order::builder(), now)
        .build_field(PhantomData::<Symbol!("item")>, item)
        .build_field(PhantomData::<Symbol!("item")>, String::new())
        .finalize_build()
}

fn main() {}
