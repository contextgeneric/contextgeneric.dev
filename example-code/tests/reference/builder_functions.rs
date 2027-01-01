//! Code from `docs/reference/extensible-data/builder-functions/index.md`, the page of the group.

use std::num::ParseIntError;

use cgp::core::field::traits::FinalizeBuild;
use cgp::prelude::*;
use cgp_error_anyhow::UseAnyhowError;

pub struct Config {
    pub name: String,
    pub cache_size: usize,
}

pub struct Database {
    pub url: String,
}

pub struct Cache {
    pub capacity: usize,
}

#[cgp_fn]
#[handle_error]
#[builder(config => init_config)]
pub fn parse_config(name: &str, cache_size: &str) -> Result<Config, Error> {
    let cache_size = cache_size
        .parse()
        .raise_and_wrap_error::<ParseIntError>("invalid cache size {cache_size:?}")?;

    Ok(Config { name: name.to_owned(), cache_size })
}

#[cgp_fn]
#[builder(database => build_database)]
pub fn connect_database(&self, #[implicit] config: &Config) -> Database {
    Database { url: format!("db://{}", config.name) }
}

#[cgp_fn]
#[builder(cache => build_cache)]
pub fn open_cache(&self, #[implicit] config: &Config) -> Cache {
    Cache { capacity: config.cache_size }
}

#[derive(CgpData)]
pub struct App {
    pub config: Config,
    pub database: Database,
    pub cache: Cache,
}

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.core.error: UseAnyhowError,
    }
}

pub fn build_app(name: &str, cache_size: &str) -> anyhow::Result<App> {
    let app = App::init_config(name, cache_size)?
        .build_database()
        .build_cache()
        .finalize_build();

    Ok(app)
}

#[test]
fn the_chain_builds_the_application() {
    let app = build_app("main", "4").unwrap();
    assert_eq!(app.database.url, "db://main");
    assert_eq!(app.cache.capacity, 4);

    let error = build_app("main", "four").err().unwrap();
    assert_eq!(
        format!("{error:#}"),
        r#"invalid cache size "four": invalid digit found in string"#
    );
}

/// ## One call for the whole build
pub mod one_call {
    use super::*;

    #[cgp_builder]
    #[finalize]
    #[use_type(HasErrorType.Error)]
    #[use_builder(InitConfig, BuildDatabase, BuildCache)]
    pub fn load_app(name: &str, cache_size: &str) -> Result<Self, Error> {
        Ok(Self::init_config(name, cache_size)?.build_database().build_cache())
    }

    #[test]
    fn one_call_builds_it() {
        let app = App::load_app("main", "4").unwrap();
        assert_eq!(app.cache.capacity, 4);
    }
}

/// ## A partly built application: a second application takes the steps that it has fields for.
pub mod a_second_application {
    use super::*;

    #[derive(CgpData)]
    pub struct Worker {
        pub config: Config,
        pub cache: Cache,
    }

    delegate_components! {
        Worker {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
        }
    }

    pub fn build_worker() -> anyhow::Result<Worker> {
        Ok(Worker::init_config("jobs", "2")?.build_cache().finalize_build())
    }

    #[test]
    fn the_worker_is_built() {
        assert_eq!(build_worker().unwrap().cache.capacity, 2);
    }
}
