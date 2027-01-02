//! Code from `docs/reference/extensible-data/builder-functions/cgp_builder.md` — *`#[cgp_builder]`*.

use crate::reference::builder_functions::{
    App, BuildCache, BuildDatabase, Cache, InitConfig,
};
use cgp::core::field::traits::FinalizeBuild;
use cgp::prelude::*;

/// The opening example.
#[cgp_builder]
#[use_builder(BuildDatabase, BuildCache => Built)]
pub fn build_storage(self) -> Built {
    self.build_database().build_cache()
}

pub fn build_app() -> anyhow::Result<App> {
    Ok(App::init_config("main", "4")?.build_storage().finalize_build())
}

#[test]
fn a_composite_is_a_step() {
    assert_eq!(build_app().unwrap().cache.capacity, 4);
}

/// ### Receivers: one that starts a build, and a composite in a composite.
pub mod receivers {
    use super::*;

    #[cgp_builder]
    #[use_type(HasErrorType.Error)]
    #[use_builder(InitConfig, BuildStorage => Built)]
    pub fn init_app(name: &str, cache_size: &str) -> Result<Built, Error> {
        Ok(Self::init_config(name, cache_size)?.build_storage())
    }

    #[test]
    fn the_first_step_is_an_initializer() {
        let app = App::init_app("main", "4").unwrap().finalize_build();
        assert_eq!(app.database.url, "db://main");
    }
}

/// ### Errors of the steps: a conversion for a step with an error of its own.
pub mod errors_of_the_steps {
    use std::num::ParseIntError;

    use super::*;

    #[cgp_fn]
    #[builder(cache => build_sized_cache)]
    pub fn parse_cache(&self, size: &str) -> Result<Cache, ParseIntError> {
        Ok(Cache { capacity: size.parse()? })
    }

    #[cgp_builder]
    #[use_type(HasErrorType.Error)]
    #[use_builder(InitConfig, BuildDatabase, BuildSizedCache => Built)]
    pub fn init_with_cache(name: &str, size: &str) -> Result<Built, Error>
    where
        Error: From<ParseIntError>,
    {
        Ok(Self::init_config(name, "1")?.build_database().build_sized_cache(size)?)
    }

    #[test]
    fn the_error_is_converted() {
        assert_eq!(App::init_with_cache("main", "8").unwrap().finalize_build().cache.capacity, 8);
        assert!(App::init_with_cache("main", "x").is_err());
    }
}

/// ### Several chains.
pub mod several_chains {
    use super::*;

    #[cgp_fn]
    #[builder(cache => build_default_cache)]
    pub fn default_cache(&self) -> Cache {
        Cache { capacity: 16 }
    }

    #[cgp_builder]
    #[use_builder(BuildDatabase => WithDatabase, BuildCache => Built)]
    #[use_builder(BuildDatabase => WithDatabase, BuildDefaultCache => Built)]
    pub fn build_rest(self, configured: bool) -> Built {
        let with_database: WithDatabase = self.build_database();

        if configured {
            with_database.build_cache()
        } else {
            with_database.build_default_cache()
        }
    }

    #[test]
    fn a_run_takes_one_chain() {
        let build = |configured| {
            App::init_config("main", "4").unwrap().build_rest(configured).finalize_build()
        };
        assert_eq!(build(true).cache.capacity, 4);
        assert_eq!(build(false).cache.capacity, 16);
    }
}

/// ### Errors: a declared step that the body leaves out compiles.
pub mod a_step_left_out {
    use super::*;

    #[cgp_builder]
    #[use_builder(BuildDatabase => WithDatabase, BuildCache => Built)]
    pub fn build_half(self) -> WithDatabase {
        self.build_database()
    }

    #[test]
    fn the_cache_is_still_missing() {
        let half = App::init_config("main", "4").unwrap().build_half();
        assert_eq!(half.build_cache().finalize_build().cache.capacity, 4);
    }
}
