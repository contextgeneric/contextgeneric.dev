//! `docs/reference/extensible-data/optional-fields/set_optional.md`, *Errors*: the field is not
//! optional.

use cgp::prelude::*;

use cgp::core::field::traits::HasBuilder;
use cgp::extra::field::impls::SetOptional;

#[derive(CgpData)]
pub struct Login {
    pub host: String,
    pub user: String,
}

pub fn set(host: String) {
    Login::builder().set(PhantomData::<Symbol!("host")>, host);
}

fn main() {}
