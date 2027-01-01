//! `docs/reference/extensible-data/extraction/from_variant.md`, *Errors*: the variant is
//! `Failed`.

use cgp::prelude::*;

use cgp::core::field::traits::FromVariant;

#[derive(FromVariant)]
pub enum Download {
    Done(u64),
    Failed(String),
}

pub fn lost() -> Download {
    Download::from_variant(PhantomData::<Symbol!("failed")>, "lost".to_owned())
}

fn main() {}
