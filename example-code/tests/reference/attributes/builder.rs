//! Code from `docs/reference/extensible-data/builder-functions/builder.md` — *`#[builder]`*.

/// The opening example, and the names that a program imports.
pub mod example {
    use cgp::core::field::traits::{FinalizeBuild, HasBuilder};
    use cgp::prelude::*;

    #[cgp_fn]
    #[builder(address => build_address)]
    pub fn format_address(&self, #[implicit] host: &str, port: u16) -> String {
        format!("{host}:{port}")
    }

    #[derive(CgpData)]
    pub struct Server {
        pub host: String,
        pub address: String,
    }

    pub fn build_server() -> Server {
        Server::builder()
            .build_field(PhantomData::<Symbol!("host")>, "localhost".to_owned())
            .build_address(8080)
            .finalize_build()
    }

    use cgp::core::field::traits::BuildField;

    #[test]
    fn the_address_is_built_from_the_host() {
        assert_eq!(build_server().address, "localhost:8080");
    }
}

/// ### The target: a tuple index, a raw identifier, and the fields of a record.
pub mod the_target {
    use cgp::core::field::traits::FinalizeBuild;
    use cgp::prelude::*;

    pub struct Config {
        pub name: String,
    }

    pub struct Database {
        pub url: String,
    }

    pub struct Cache {
        pub capacity: usize,
    }

    #[derive(CgpData)]
    pub struct Storage {
        pub database: Database,
        pub cache: Cache,
    }

    #[cgp_fn]
    #[builder(config => init_config)]
    pub fn parse_config(text: &str) -> Config {
        Config { name: text.trim().to_owned() }
    }

    #[cgp_fn]
    #[builder(.. => build_storage)]
    pub fn open_storage(&self, #[implicit] config: &Config) -> Storage {
        Storage {
            database: Database { url: format!("db://{}", config.name) },
            cache: Cache { capacity: 16 },
        }
    }

    #[derive(CgpData)]
    pub struct App {
        pub config: Config,
        pub database: Database,
        pub cache: Cache,
    }

    pub fn build_app(text: &str) -> App {
        App::init_config(text).build_storage().finalize_build()
    }

    #[cgp_fn]
    #[builder(0 => init_first)]
    pub fn make_first() -> u8 {
        1
    }

    #[cgp_fn]
    #[builder(r#type => build_type)]
    pub fn make_type(&self) -> u8 {
        2
    }

    #[derive(CgpData)]
    pub struct Single(pub u8);

    #[derive(CgpData)]
    pub struct Typed {
        pub r#type: u8,
    }

    #[test]
    fn each_target_is_built() {
        use cgp::core::field::traits::HasBuilder;

        assert_eq!(build_app(" main ").database.url, "db://main");
        assert_eq!(Single::init_first().finalize_build().0, 1);
        assert_eq!(Typed::builder().build_type().finalize_build().r#type, 2);
    }
}

/// ### The receiver: `&mut self`, and an initializer that reads another argument.
pub mod the_receiver {
    use cgp::core::field::traits::FinalizeBuild;
    use cgp::prelude::*;

    #[derive(HasField)]
    pub struct Settings {
        pub host: String,
    }

    #[cgp_fn]
    #[builder(host => init_host)]
    pub fn read_host(settings: &Settings, #[implicit(in settings)] host: &str) -> String {
        host.to_owned()
    }

    #[cgp_fn]
    #[builder(port => build_port)]
    pub fn choose_port(&mut self) -> u16 {
        8080
    }

    #[derive(CgpData)]
    pub struct Server {
        pub host: String,
        pub port: u16,
    }

    #[test]
    fn both_receivers_build() {
        let settings = Settings { host: "localhost".to_owned() };
        let server = Server::init_host(&settings).build_port().finalize_build();
        assert_eq!((server.host.as_str(), server.port), ("localhost", 8080));
    }
}

/// ### The return type: an async function that can fail, and a field whose type is a `Result`.
pub mod the_return_type {
    use cgp::core::field::traits::{FinalizeBuild, HasBuilder};
    use cgp::prelude::*;

    #[cgp_fn]
    #[async_trait]
    #[builder(length => build_length)]
    pub async fn read_length(&self, text: &str) -> Result<usize, String> {
        if text.is_empty() { Err("no text".to_owned()) } else { Ok(text.len()) }
    }

    pub type Outcome = Result<u8, String>;

    #[cgp_fn]
    #[builder(outcome => build_outcome)]
    pub fn last_outcome(&self) -> Outcome {
        Err("not run yet".to_owned())
    }

    #[derive(CgpData)]
    pub struct Report {
        pub length: usize,
        pub outcome: Result<u8, String>,
    }

    #[test]
    fn the_wrapper_of_the_function_stays() {
        let report = futures::executor::block_on(Report::builder().build_length("abc"))
            .unwrap()
            .build_outcome()
            .finalize_build();
        assert_eq!(report.length, 3);
        assert_eq!(report.outcome, Err("not run yet".to_owned()));
    }
}

/// ### What a step can insert: a borrow with a named lifetime, and a step of a CGP module.
pub mod what_a_step_can_insert {
    use cgp::core::field::traits::{FinalizeBuild, HasBuilder};
    use cgp::prelude::*;

    #[cgp_fn]
    #[builder(title => build_title)]
    pub fn first_line<'a>(&self, text: &'a str) -> &'a str {
        text.lines().next().unwrap_or("")
    }

    #[derive(CgpData)]
    pub struct Page<'a> {
        pub title: &'a str,
    }

    #[test]
    fn a_borrowed_value_is_inserted() {
        assert_eq!(Page::builder().build_title("One\nTwo").finalize_build().title, "One");
    }

    #[cgp_type]
    pub trait HasCurrencyType {
        type Currency;
    }

    #[cgp_module]
    #[use_type(HasCurrencyType.Currency)]
    pub mod prices {
        use super::HasCurrencyType;

        pub struct Price {
            pub currency: Currency,
            pub cents: u64,
        }

        #[builder(price => build_price)]
        pub fn price_of(&self, currency: Currency, cents: u64) -> Price {
            Price { currency, cents }
        }
    }

    #[derive(CgpData)]
    pub struct Offer {
        pub price: Price<Offer>,
    }

    delegate_components! {
        Offer {
            type currency_type_provider::Currency = String;
        }
    }

    #[test]
    fn a_type_of_a_module_is_inserted() {
        let offer = Offer::builder().build_price("EUR".to_owned(), 5).finalize_build();
        assert_eq!((offer.price.currency.as_str(), offer.price.cents), ("EUR", 5));
    }
}
