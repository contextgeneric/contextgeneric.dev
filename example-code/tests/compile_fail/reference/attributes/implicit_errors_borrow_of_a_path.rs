//! `docs/reference/fields/implicit.md`, *The type of the argument*: no field can be a `Path`.

use cgp::prelude::*;

use std::path::{Path, PathBuf};

#[cgp_fn]
pub fn is_absolute(&self, #[implicit] path: &Path) -> bool {
    path.is_absolute()
}

#[derive(HasField)]
pub struct File {
    pub path: PathBuf,
}

pub fn check(file: &File) -> bool {
    file.is_absolute()
}

fn main() {}
