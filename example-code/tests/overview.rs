//! Code from `docs/overview.md`, the feature tour.
//!
//! The Overview is a standalone page rather than a section, so it gets its own test binary, as the
//! Quickstart and the front page do. One module per key feature, in the page's order, then one for
//! each example under *Beyond choosing implementations*. The first features run the profile-picture
//! scenario under the names the `cgp` README uses; the clients and the pool are stand-ins defined
//! below, because the page shows only their types.

/// Stand-in for the AWS SDK's S3 client, which the page names as `aws_sdk_s3::Client`.
pub mod aws_sdk_s3 {
    pub struct Client;

    impl Client {
        pub fn get_object(&self, bucket_id: &str, object_id: &str) -> anyhow::Result<Vec<u8>> {
            Ok(format!("s3://{bucket_id}/{object_id}").into_bytes())
        }
    }
}

/// Stand-in for the Google Cloud Storage client, which the page names as
/// `google_cloud_storage::client::Storage`.
pub mod google_cloud_storage {
    pub mod client {
        pub struct Storage;

        impl Storage {
            pub fn read_object(&self, bucket_id: &str, object_id: &str) -> anyhow::Result<Vec<u8>> {
                Ok(format!("gs://{bucket_id}/{object_id}").into_bytes())
            }
        }
    }
}

/// ## One Interface, Many Implementations
pub mod one_interface_many_implementations {
    use cgp::prelude::*;

    use super::{aws_sdk_s3, google_cloud_storage};

    #[cgp_component(StorageObjectFetcher)]
    pub trait CanFetchStorageObject {
        fn fetch_storage_object(&self, object_id: &str) -> anyhow::Result<Vec<u8>>;
    }

    #[cgp_impl(new FetchS3Object)]
    impl StorageObjectFetcher {
        fn fetch_storage_object(
            &self,
            #[implicit] storage_client: &aws_sdk_s3::Client,
            #[implicit] bucket_id: &str,
            object_id: &str,
        ) -> anyhow::Result<Vec<u8>> {
            // The page elides the request to Amazon S3.
            storage_client.get_object(bucket_id, object_id)
        }
    }

    // The page names this provider in prose.
    #[cgp_impl(new FetchGCloudObject)]
    impl StorageObjectFetcher {
        fn fetch_storage_object(
            &self,
            #[implicit] storage_client: &google_cloud_storage::client::Storage,
            #[implicit] bucket_id: &str,
            object_id: &str,
        ) -> anyhow::Result<Vec<u8>> {
            storage_client.read_object(bucket_id, object_id)
        }
    }

    // The page names this provider in prose.
    #[cgp_impl(new FetchLocalObject)]
    impl StorageObjectFetcher {
        fn fetch_storage_object(
            &self,
            #[implicit] local_dir: &str,
            object_id: &str,
        ) -> anyhow::Result<Vec<u8>> {
            Ok(std::fs::read(format!("{local_dir}/{object_id}"))?)
        }
    }

    #[derive(HasField)]
    pub struct App {
        pub storage_client: aws_sdk_s3::Client,
        pub bucket_id: String,
    }

    #[derive(HasField)]
    pub struct GCloudApp {
        pub storage_client: google_cloud_storage::client::Storage,
        pub bucket_id: String,
    }

    #[derive(HasField)]
    pub struct TestApp {
        pub local_dir: String,
    }

    delegate_components! {
        App {
            StorageObjectFetcherComponent: FetchS3Object,
        }
    }

    delegate_components! {
        GCloudApp {
            StorageObjectFetcherComponent: FetchGCloudObject,
        }
    }

    delegate_components! {
        TestApp {
            StorageObjectFetcherComponent: FetchLocalObject,
        }
    }

    mod check_contexts {
        use super::*;
        check_components! { App { StorageObjectFetcherComponent } }
        check_components! { #[check_trait(CheckGCloudApp)] GCloudApp { StorageObjectFetcherComponent } }
        check_components! { #[check_trait(CheckTestApp)] TestApp { StorageObjectFetcherComponent } }
    }

    #[test]
    fn each_context_fetches_through_its_own_provider() {
        let app = App {
            storage_client: aws_sdk_s3::Client,
            bucket_id: "pictures".to_owned(),
        };
        let gcloud = GCloudApp {
            storage_client: google_cloud_storage::client::Storage,
            bucket_id: "pictures".to_owned(),
        };
        let test = TestApp {
            local_dir: env!("CARGO_MANIFEST_DIR").to_owned(),
        };

        assert_eq!(
            app.fetch_storage_object("ada.png").unwrap(),
            b"s3://pictures/ada.png".to_vec()
        );
        assert_eq!(
            gcloud.fetch_storage_object("ada.png").unwrap(),
            b"gs://pictures/ada.png".to_vec()
        );
        assert!(test.fetch_storage_object("Cargo.toml").is_ok());
        assert!(test.fetch_storage_object("no-such-object").is_err());
    }
}

/// ## Zero-Cost Abstraction
///
/// The page shows the impl that `App`'s wiring amounts to. It cannot sit beside the wiring, which
/// already implements the trait for `App`, so this module defines an unwired `App` of its own.
pub mod zero_cost_abstraction {
    use cgp::prelude::*;

    use super::aws_sdk_s3;
    use super::one_interface_many_implementations::{
        CanFetchStorageObject, FetchS3Object, StorageObjectFetcher,
    };

    #[derive(HasField)]
    pub struct App {
        pub storage_client: aws_sdk_s3::Client,
        pub bucket_id: String,
    }

    impl CanFetchStorageObject for App {
        fn fetch_storage_object(&self, object_id: &str) -> anyhow::Result<Vec<u8>> {
            <FetchS3Object as StorageObjectFetcher<App>>::fetch_storage_object(self, object_id)
        }
    }

    #[test]
    fn the_hand_written_impl_calls_the_provider() {
        let app = App {
            storage_client: aws_sdk_s3::Client,
            bucket_id: "pictures".to_owned(),
        };
        assert_eq!(
            app.fetch_storage_object("ada.png").unwrap(),
            b"s3://pictures/ada.png".to_vec()
        );
    }
}

/// ## Type-Safe Wiring
///
/// The page shows `App` without its `bucket_id` field, which the check rejects: the trybuild
/// fixture `tests/compile_fail/overview/type_safe_wiring_missing_field.rs`. Here the field is
/// present, so the same check passes.
pub mod type_safe_wiring {
    use cgp::prelude::*;

    use super::aws_sdk_s3;
    use super::one_interface_many_implementations::{FetchS3Object, StorageObjectFetcherComponent};

    #[derive(HasField)]
    pub struct App {
        pub storage_client: aws_sdk_s3::Client,
        pub bucket_id: String,
    }

    delegate_components! {
        App {
            StorageObjectFetcherComponent: FetchS3Object,
        }
    }

    check_components! {
        App {
            StorageObjectFetcherComponent,
        }
    }
}

/// ## Abstract Over Every Dependency
pub mod abstract_over_every_dependency {
    use core::num::ParseIntError;

    use cgp::prelude::*;
    use cgp_error_anyhow::UseAnyhowError;
    use cgp_log_tracing::LogToTracingComponents;

    #[cgp_fn]
    #[handle_error]
    #[handle_log]
    pub fn parse_port(&self, raw: &str) -> Result<u16, Error> {
        if raw.is_empty() {
            return Err(raise_error!("no port given"));
        }

        let port = raw
            .parse::<u16>()
            .raise_and_wrap_error::<ParseIntError>("invalid port {raw:?}")?;

        log_info!(port = port; "parsed the port");
        Ok(port)
    }

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            @cgp.core.log: LogToTracingComponents,
        }
    }

    #[test]
    fn the_error_is_an_anyhow_error() {
        assert_eq!(App.parse_port("8080").unwrap(), 8080);

        let error: anyhow::Error = App.parse_port("80a").unwrap_err();
        assert_eq!(
            format!("{error:#}"),
            r#"invalid port "80a": invalid digit found in string"#
        );
    }
}

/// ## Still Ordinary Rust
pub mod still_ordinary_rust {
    use cgp::prelude::*;

    /// Stand-in for the `sqlx` pool the page names.
    pub struct PgPool;

    pub struct UserId(pub u64);

    pub struct User {
        pub name: String,
        pub profile_picture_object_id: Option<String>,
    }

    #[cgp_fn]
    pub fn get_user(
        &self,
        #[implicit] database: &PgPool,
        user_id: &UserId,
    ) -> anyhow::Result<User> {
        // The page elides the query on `database`.
        let _ = database;
        Ok(User {
            name: format!("user {}", user_id.0),
            profile_picture_object_id: None,
        })
    }

    #[derive(HasField)]
    pub struct App {
        pub database: PgPool,
    }

    #[test]
    fn a_context_with_the_field_gains_the_method() {
        let app = App { database: PgPool };
        let user = app.get_user(&UserId(7)).unwrap();
        assert_eq!(user.name, "user 7");
        assert!(user.profile_picture_object_id.is_none());
    }
}

/// ### A provider from a configuration file. The providers are those of the page on runtime choice.
pub mod a_provider_from_a_configuration_file {
    use std::sync::Arc;

    use cgp::core::component::{AsDyn, UseDyn};
    use cgp::prelude::*;
    use cgp_error_anyhow::UseAnyhowError;

    #[cgp_component(Notifier)]
    #[derive_dyn]
    #[use_type(HasErrorType.Error)]
    pub trait CanNotify {
        fn notify(&self, recipient: &str, message: &str) -> Result<String, Error>;
    }

    #[cgp_impl(new NotifyByEmail)]
    #[use_type(HasErrorType.Error)]
    impl Notifier {
        fn notify(
            &self,
            #[implicit] smtp_relay: &str,
            recipient: &str,
            message: &str,
        ) -> Result<String, Error> {
            Ok(format!("email via {smtp_relay} to {recipient}: {message}"))
        }
    }

    #[cgp_impl(new NotifyBySlack)]
    #[use_type(HasErrorType.Error)]
    impl Notifier {
        fn notify(
            &self,
            #[implicit] slack_channel: &str,
            recipient: &str,
            message: &str,
        ) -> Result<String, Error> {
            Ok(format!(
                "slack in {slack_channel} to @{recipient}: {message}"
            ))
        }
    }

    #[derive(HasField)]
    pub struct App {
        pub smtp_relay: String,
        pub slack_channel: String,
        pub notifier: Arc<dyn DynNotifier<App> + Send + Sync>,
    }

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            NotifierComponent: UseDyn<Symbol!("notifier")>,
        }
    }

    /// A value of a test's own.
    struct Silent;

    impl DynNotifier<App> for Silent {
        fn notify(&self, _app: &App, _recipient: &str, _message: &str) -> anyhow::Result<String> {
            Ok(String::new())
        }
    }

    #[test]
    fn the_field_decides() {
        let app = |notifier| App {
            smtp_relay: "smtp".to_owned(),
            slack_channel: "#ops".to_owned(),
            notifier,
        };
        let email = app(Arc::new(AsDyn::<NotifyByEmail>::new()));
        let slack = app(Arc::new(AsDyn::<NotifyBySlack>::new()));

        assert_eq!(
            email.notify("ada", "hi").unwrap(),
            "email via smtp to ada: hi"
        );
        assert_eq!(
            slack.notify("ada", "hi").unwrap(),
            "slack in #ops to @ada: hi"
        );
        assert_eq!(app(Arc::new(Silent)).notify("ada", "hi").unwrap(), "");
    }
}

/// ### An application built from functions. The page shows one step and the chain.
pub mod an_application_built_from_functions {
    use core::num::ParseIntError;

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
        Ok(Config {
            name: name.to_owned(),
            cache_size: cache_size.parse().raise_error::<ParseIntError>()?,
        })
    }

    #[cgp_fn]
    #[builder(database => build_database)]
    pub fn connect_database(&self, #[implicit] config: &Config) -> Database {
        Database {
            url: format!("db://{}", config.name),
        }
    }

    #[cgp_fn]
    #[builder(cache => build_cache)]
    pub fn open_cache(&self, #[implicit] config: &Config) -> Cache {
        Cache {
            capacity: config.cache_size,
        }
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
    fn the_chain_sets_every_field() {
        let app = build_app("shop", "64").unwrap();

        assert_eq!(app.config.name, "shop");
        assert_eq!(app.database.url, "db://shop");
        assert_eq!(app.cache.capacity, 64);
        assert!(build_app("shop", "many").is_err());
    }
}

/// ### A struct with types from the application.
pub mod a_struct_with_types_from_the_application {
    use cgp::prelude::*;

    #[cgp_type]
    pub trait HasCurrencyType {
        type Currency;
    }

    #[cgp_type]
    pub trait HasQuantityType {
        type Quantity: PartialOrd;
    }

    #[cgp_module]
    #[use_type(HasCurrencyType.Currency, HasQuantityType.Quantity)]
    pub mod transfers {
        use super::{HasCurrencyType, HasQuantityType};

        pub struct Amount {
            pub currency: Currency,
            pub quantity: Quantity,
        }

        pub fn within_limit(&self, #[implicit] max_quantity: &Quantity, amount: &Amount) -> bool {
            amount.quantity <= *max_quantity
        }
    }

    #[derive(HasField)]
    pub struct App {
        pub max_quantity: u64,
    }

    delegate_components! {
        App {
            type currency_type_provider::Currency = String;
            type quantity_type_provider::Quantity = u64;
        }
    }

    #[test]
    fn the_application_names_the_types() {
        let app = App { max_quantity: 10 };
        let amount = |quantity| Amount::<App> {
            currency: "EUR".to_owned(),
            quantity,
        };

        assert!(app.within_limit(&amount(10)));
        assert!(!app.within_limit(&amount(11)));
    }
}

/// ### A provider for each enum variant.
pub mod a_provider_for_each_enum_variant {
    use core::f64::consts::PI;

    use cgp::core::component::UseDispatch;
    use cgp::prelude::*;

    pub struct Circle {
        pub radius: f64,
    }

    pub struct Rectangle {
        pub width: f64,
        pub height: f64,
    }

    #[cgp_component(AreaCalculator)]
    #[derive_dispatch]
    pub trait CanCalculateArea<Shape> {
        fn area(&self, #[dispatch] shape: &Shape) -> f64;
    }

    #[cgp_impl(new CircleArea)]
    impl AreaCalculator<Circle> {
        fn area(&self, circle: &Circle) -> f64 {
            PI * circle.radius * circle.radius
        }
    }

    #[cgp_impl(new RectangleArea)]
    impl AreaCalculator<Rectangle> {
        fn area(&self, rectangle: &Rectangle) -> f64 {
            rectangle.width * rectangle.height
        }
    }

    #[derive(CgpData)]
    pub enum AnyShape {
        Circle(Circle),
        Rectangle(Rectangle),
    }

    pub struct DrawingApp;

    delegate_components! {
        DrawingApp {
            open AreaCalculatorComponent;

            @AreaCalculatorComponent.Circle: CircleArea,
            @AreaCalculatorComponent.Rectangle: RectangleArea,
            @AreaCalculatorComponent.AnyShape: UseDispatch,
        }
    }

    check_components! {
        DrawingApp {
            AreaCalculatorComponent: [Circle, Rectangle, AnyShape],
        }
    }

    #[test]
    fn each_variant_reaches_its_provider() {
        let circle = AnyShape::Circle(Circle { radius: 1.0 });
        let rectangle = AnyShape::Rectangle(Rectangle {
            width: 2.0,
            height: 3.0,
        });

        assert_eq!(DrawingApp.area(&circle), PI);
        assert_eq!(DrawingApp.area(&rectangle), 6.0);
    }
}
