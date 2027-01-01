//! Code from `docs/reference/extensible-data/builder-functions/finalize.md` — *`#[finalize]`*.

use crate::reference::builder_functions::{App, BuildCache, BuildDatabase, InitConfig};
use cgp::prelude::*;

/// The opening example.
#[cgp_builder]
#[finalize]
#[use_type(HasErrorType.Error)]
#[use_builder(InitConfig, BuildDatabase, BuildCache)]
pub fn load_app(name: &str, cache_size: &str) -> Result<Self, Error> {
    Ok(Self::init_config(name, cache_size)?.build_database().build_cache())
}

/// ## Forms: a composite that takes `self`.
#[cgp_builder]
#[finalize]
#[use_builder(BuildDatabase, BuildCache)]
pub fn finish(self) -> Self::Target {
    self.build_database().build_cache()
}

#[test]
fn both_return_the_finished_application() {
    let app: App = App::load_app("main", "4").unwrap();
    assert_eq!(app.cache.capacity, 4);

    let app: App = App::init_config("main", "2").unwrap().finish();
    assert_eq!(app.cache.capacity, 2);
}

/// ## Forms: one type alone.
#[cgp_builder]
#[finalize]
#[use_builder(BuildDatabase, BuildCache)]
pub fn finish_app(self) -> App {
    self.build_database().build_cache()
}

#[test]
fn a_named_type_works() {
    assert_eq!(App::init_config("main", "2").unwrap().finish_app().cache.capacity, 2);
}
