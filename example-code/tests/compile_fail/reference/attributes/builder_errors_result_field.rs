use cgp::core::field::traits::{FinalizeBuild, HasBuilder};
use cgp::prelude::*;

#[cgp_fn]
#[builder(outcome => build_outcome)]
pub fn last_outcome(&self) -> Result<u8, String> {
    Err("not run yet".to_owned())
}

#[derive(CgpData)]
pub struct Report {
    pub outcome: Result<u8, String>,
}

fn main() {
    let _ = Report::builder().build_outcome().unwrap().finalize_build();
}
