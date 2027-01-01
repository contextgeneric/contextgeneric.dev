//! Code from `docs/reference/extensible-data/shapes/derive_cgp_data.md` — *`#[derive(CgpData)]`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/derives/`.

/// The example at the top of the page.
pub mod example {
    use cgp::prelude::*;

    #[derive(CgpData)]
    pub struct Person {
        pub first_name: String,
        pub last_name: String,
    }

    #[derive(CgpData)]
    pub enum Shape {
        Circle(Circle),
        Rectangle(Rectangle),
    }

    pub struct Circle {
        pub radius: f64,
    }

    pub struct Rectangle {
        pub width: f64,
        pub height: f64,
    }
}

/// ## Forms: the names, the variants, and types without parts.
pub mod forms {
    use cgp::core::field::traits::{BuildField, FinalizeBuild, FromVariant, HasBuilder, HasField};
    use cgp::core::field::types::{Index, Nil};
    use cgp::prelude::*;

    #[derive(CgpData)]
    pub struct Entry {
        pub r#type: u8,
    }

    #[derive(CgpData)]
    pub struct Pair(pub u8, pub u16);

    #[derive(CgpData)]
    pub struct Unit;

    #[derive(CgpData)]
    pub enum Never {}

    #[derive(Debug, PartialEq, CgpData)]
    pub enum Status {
        Closed,
        Gone(),
        Lost {},
    }

    #[derive(CgpData)]
    pub struct Page<'a, T>
    where
        T: Clone,
    {
        pub title: &'a str,
        pub items: Vec<T>,
    }

    #[test]
    fn each_name_is_a_type() {
        assert_eq!(
            *Entry { r#type: 3 }.get_field(PhantomData::<Symbol!("type")>),
            3
        );
        assert_eq!(*Pair(1, 2).get_field(PhantomData::<Index<0>>), 1);
    }

    #[test]
    fn empty_variants_hold_nil() {
        assert_eq!(
            Status::from_variant(PhantomData::<Symbol!("Closed")>, Nil),
            Status::Closed
        );
        assert_eq!(
            Status::from_variant(PhantomData::<Symbol!("Gone")>, Nil),
            Status::Gone()
        );
        assert_eq!(
            Status::from_variant(PhantomData::<Symbol!("Lost")>, Nil),
            Status::Lost {}
        );
    }

    #[test]
    fn types_with_parameters_and_without_fields() {
        let Unit = Unit::builder().finalize_build();
        let page: Page<u8> = Page::builder()
            .build_field(PhantomData::<Symbol!("title")>, "first")
            .build_field(PhantomData::<Symbol!("items")>, vec![1])
            .finalize_build();

        assert_eq!(page.items, [1]);
        assert_eq!(page.title, "first");
    }
}

/// ## Wiring of an unfinished struct.
pub mod wiring_of_an_unfinished_struct {
    use cgp::core::field::traits::{BuildField, HasBuilder};
    use cgp::prelude::*;

    #[cgp_component(Greeter)]
    pub trait CanGreet {
        fn greet(&self) -> String;
    }

    #[cgp_impl(new GreetHello)]
    impl Greeter {
        fn greet(&self, #[implicit] name: &str) -> String {
            format!("Hello from {name}!")
        }
    }

    #[derive(CgpData)]
    pub struct App {
        pub name: String,
        pub port: u16,
    }

    delegate_components! {
        App {
            GreeterComponent: GreetHello,
        }
    }

    pub fn greet_early() -> String {
        App::builder()
            .build_field(PhantomData::<Symbol!("name")>, "the server".to_owned())
            .greet()
    }

    check_components! {
        App {
            GreeterComponent,
        }
    }

    #[test]
    fn the_unfinished_app_greets() {
        assert_eq!(greet_early(), "Hello from the server!");
    }
}
