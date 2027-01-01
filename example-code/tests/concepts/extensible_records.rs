//! Code from `docs/concepts/extensible-records.md` — *Extensible records*.

/// The page except for its two forms of a shape, which the second test has.
pub mod example {
    use cgp::prelude::*;

    #[derive(CgpData)]
    pub struct DatabaseConfig {
        pub database: String,
    }

    #[derive(CgpData)]
    pub struct HttpConfig {
        pub http_timeout: u32,
        pub feature_flag: bool,
    }

    #[derive(CgpData)]
    pub struct App {
        pub database: String,
        pub http_timeout: u32,
        pub feature_flag: bool,
    }

    pub fn copy_by_hand(database: DatabaseConfig, http: HttpConfig) -> App {
        App {
            database: database.database,
            http_timeout: http.http_timeout,
            feature_flag: http.feature_flag,
        }
    }

    use cgp::core::field::impls::CanBuildFrom;
    use cgp::core::field::traits::{FinalizeBuild, HasBuilder};

    pub fn merge(database: DatabaseConfig, http: HttpConfig) -> App {
        App::builder()
            .build_from(database)
            .build_from(http)
            .finalize_build()
    }

    #[test]
    fn both_functions_fill_the_application() {
        let database = || DatabaseConfig {
            database: "postgres://".to_owned(),
        };
        let http = || HttpConfig {
            http_timeout: 30,
            feature_flag: true,
        };

        for app in [copy_by_hand(database(), http()), merge(database(), http())] {
            assert_eq!(app.database, "postgres://");
            assert_eq!(app.http_timeout, 30);
            assert!(app.feature_flag);
        }
    }

    #[derive(CgpData)]
    pub struct Meters(pub f64);

    #[test]
    fn a_shape_is_a_list_of_fields() {
        use cgp::core::field::traits::HasFields;
        use cgp::core::field::types::{Field, Index};

        fn same<T: HasFields<Fields = Fields>, Fields>() {}

        same::<
            HttpConfig,
            Product![Field<Symbol!("http_timeout"), u32>, Field<Symbol!("feature_flag"), bool>],
        >();
        same::<HttpConfig, Struct! { http_timeout: u32, feature_flag: bool }>();
        same::<Meters, Product![Field<Index<0>, f64>]>();
    }

    #[test]
    fn a_field_can_be_read_before_the_record_is_complete() {
        use cgp::core::field::traits::HasField;

        let partial = App::builder().build_from(DatabaseConfig {
            database: "postgres://".to_owned(),
        });
        assert_eq!(
            partial.get_field(PhantomData::<Symbol!("database")>),
            "postgres://"
        );
    }
}
