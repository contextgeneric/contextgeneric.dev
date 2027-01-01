//! Code from `docs/concepts/application-builders.md` — *Application builders*.

/// The constructor at the top of the page.
pub mod one_constructor {
    // The page names these types and does not show them.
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

    pub struct App {
        pub config: Config,
        pub database: Database,
        pub cache: Cache,
    }

    impl App {
        pub fn new(name: &str, cache_size: &str) -> anyhow::Result<Self> {
            let config = Config {
                name: name.to_owned(),
                cache_size: cache_size.parse()?,
            };
            let database = Database {
                url: format!("db://{}", config.name),
            };
            let cache = Cache {
                capacity: config.cache_size,
            };

            Ok(Self {
                config,
                database,
                cache,
            })
        }
    }

    #[test]
    fn the_constructor_sets_each_field() {
        let app = App::new("main", "4").unwrap();

        assert_eq!(
            (app.database.url.as_str(), app.cache.capacity),
            ("db://main", 4)
        );
        assert!(App::new("main", "four").is_err());
    }
}

/// ## One function for each field, and the sections after it
pub mod one_function_for_each_field {
    use cgp::prelude::*;

    // The page names these types and does not show them.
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

    use core::num::ParseIntError;

    #[cgp_fn]
    #[handle_error]
    #[builder(config => init_config)]
    pub fn parse_config(name: &str, cache_size: &str) -> Result<Config, Error> {
        let cache_size = cache_size
            .parse()
            .raise_and_wrap_error::<ParseIntError>("invalid cache size {cache_size:?}")?;

        Ok(Config {
            name: name.to_owned(),
            cache_size,
        })
    }

    #[cgp_fn]
    #[handle_log]
    #[builder(database => build_database)]
    pub fn connect_database(&self, #[implicit] config: &Config) -> Database {
        let url = format!("db://{}", config.name);
        log_info!(%url; "connecting");

        Database { url }
    }

    #[cgp_fn]
    #[builder(cache => build_cache)]
    pub fn open_cache(&self, #[implicit] config: &Config) -> Cache {
        Cache {
            capacity: config.cache_size,
        }
    }

    use cgp::core::field::traits::FinalizeBuild;

    #[derive(CgpData)]
    pub struct App {
        pub config: Config,
        pub database: Database,
        pub cache: Cache,
    }

    pub fn build_app(name: &str, cache_size: &str) -> anyhow::Result<App> {
        let app = App::init_config(name, cache_size)?
            .build_database()
            .build_cache()
            .finalize_build();

        Ok(app)
    }

    #[derive(CgpData)]
    pub struct Worker {
        pub config: Config,
        pub cache: Cache,
    }

    pub fn build_worker() -> anyhow::Result<Worker> {
        Ok(Worker::init_config("jobs", "2")?
            .build_cache()
            .finalize_build())
    }

    use cgp_error_anyhow::UseAnyhowError;
    use cgp_log_tracing::LogToTracingComponents;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            @cgp.core.log: LogToTracingComponents,
        }
    }

    delegate_components! {
        Worker {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
        }
    }

    #[cgp_builder]
    #[finalize]
    #[use_type(HasErrorType.Error)]
    #[use_builder(InitConfig, BuildDatabase, BuildCache)]
    pub fn load_app(name: &str, cache_size: &str) -> Result<Self, Error> {
        Ok(Self::init_config(name, cache_size)?
            .build_database()
            .build_cache())
    }

    use cgp::extra::dispatch::BuildAndMergeOutputs;
    use cgp::extra::handler::{CanCompute, ComputerComponent};

    #[derive(CgpData)]
    pub struct ConfigPart {
        pub config: Config,
    }

    #[derive(CgpData)]
    pub struct StoragePart {
        pub database: Database,
        pub cache: Cache,
    }

    #[cgp_producer]
    pub fn demo_config() -> ConfigPart {
        ConfigPart {
            config: Config {
                name: "demo".to_owned(),
                cache_size: 1,
            },
        }
    }

    #[cgp_producer]
    pub fn local_storage() -> StoragePart {
        StoragePart {
            database: Database {
                url: "db://localhost".to_owned(),
            },
            cache: Cache { capacity: 1 },
        }
    }

    pub struct DemoBuilder;

    delegate_components! {
        DemoBuilder {
            namespace DefaultNamespace;

            @cgp.extra.handler.ComputerComponent:
                BuildAndMergeOutputs<App, Product![DemoConfig, LocalStorage]>,
        }
    }

    pub fn demo_app() -> App {
        DemoBuilder.compute(PhantomData::<()>, ())
    }

    #[test]
    fn both_ways_build_the_same_application() {
        for app in [
            build_app("main", "4").unwrap(),
            App::load_app("main", "4").unwrap(),
        ] {
            assert_eq!(app.config.name, "main");
            assert_eq!(
                (app.database.url.as_str(), app.cache.capacity),
                ("db://main", 4)
            );
        }
    }

    #[test]
    fn a_step_fails_before_the_application_exists() {
        let error = build_app("main", "four").err().unwrap();

        assert_eq!(
            format!("{error:#}"),
            "invalid cache size \"four\": invalid digit found in string"
        );
    }

    #[test]
    fn the_other_applications_build() {
        assert_eq!(build_worker().unwrap().cache.capacity, 2);
        assert_eq!(demo_app().database.url, "db://localhost");
    }
}
