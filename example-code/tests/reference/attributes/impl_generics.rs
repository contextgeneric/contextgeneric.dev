//! Code from `docs/reference/dependencies/impl_generics.md` — *`#[impl_generics]`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/attributes/`.

/// The example at the top of the page.
pub mod example {
    use core::fmt::Display;

    use cgp::prelude::*;

    #[cgp_fn]
    #[impl_generics(Name: Display)]
    pub fn greet(&self, #[implicit] name: &Name) -> String {
        format!("Hello, {name}!")
    }

    #[derive(HasField)]
    pub struct Person {
        pub name: String,
    }

    #[derive(HasField)]
    pub struct Robot {
        pub name: u32,
    }

    // The page says that another function can use `greet` without the type.
    #[cgp_fn]
    #[uses(Greet)]
    pub fn announce(&self) -> String {
        format!("{} Welcome aboard.", self.greet())
    }

    #[test]
    fn each_field_decides_the_type() {
        assert_eq!(Person { name: "Ada".to_owned() }.greet(), "Hello, Ada!");
        assert_eq!(Robot { name: 7 }.announce(), "Hello, 7! Welcome aboard.");
    }
}

/// ## Forms: the parameters that a field or a bound decides, and a field as the source of another.
pub mod forms {
    use core::fmt::Display;

    use cgp::prelude::*;

    #[cgp_fn]
    #[impl_generics(T)]
    pub fn item_count(&self, #[implicit] items: &Vec<T>) -> usize {
        items.len()
    }

    #[cgp_fn]
    #[impl_generics(const N: usize)]
    pub fn data_length(&self, #[implicit] data: &[u8; N]) -> usize {
        data.len()
    }

    #[cgp_fn]
    #[impl_generics(Item)]
    pub fn total(self) -> u32
    where
        Self: Sized + IntoIterator<Item = Item>,
        Item: Into<u32>,
    {
        self.into_iter().map(Into::into).sum()
    }

    #[cgp_fn]
    #[impl_generics(Config, Database)]
    pub fn database_url(
        &self,
        #[implicit] config: &Config,
        #[implicit(in config)] database: &Database,
        #[implicit(in database)] host: &str,
    ) -> String {
        format!("db://{host}")
    }

    #[cgp_component(Greeter)]
    pub trait CanGreet {
        fn greet(&self) -> String;
    }

    // The provider with a parameter of its own.
    #[cgp_impl(new GreetByName)]
    impl<Name: Display> Greeter {
        fn greet(&self, #[implicit] name: &Name) -> String {
            format!("Hello, {name}!")
        }
    }

    #[derive(HasField)]
    pub struct DatabaseConfig {
        pub host: String,
    }

    #[derive(HasField)]
    pub struct AppConfig {
        pub database: DatabaseConfig,
    }

    #[derive(HasField)]
    pub struct App {
        pub config: AppConfig,
        pub items: Vec<u8>,
        pub data: [u8; 3],
    }

    #[test]
    fn the_parameters_are_decided() {
        let database = DatabaseConfig { host: "localhost".to_owned() };
        let app = App { config: AppConfig { database }, items: vec![1, 2], data: [0; 3] };
        assert_eq!(app.database_url(), "db://localhost");
        assert_eq!(app.item_count(), 2);
        assert_eq!(app.data_length(), 3);
        assert_eq!(vec![1u8, 2].total(), 3);
    }
}
