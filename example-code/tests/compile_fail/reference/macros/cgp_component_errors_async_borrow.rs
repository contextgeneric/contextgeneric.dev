//! `docs/reference/components/cgp_component.md`, *Items of the trait*: an `async fn` cannot return a borrow of an
//! own type. This is an open bug.

use cgp::prelude::*;

#[async_trait]
#[cgp_component(Reader)]
pub trait CanRead {
    type Out;

    async fn read(&self) -> &Self::Out;
}

fn main() {}
