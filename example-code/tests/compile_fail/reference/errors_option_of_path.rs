use std::path::Path;

use cgp::prelude::*;

#[cgp_auto_getter]
pub trait HasConfigPath {
    fn config_path(&self) -> Option<&Path>;
}

fn main() {}
