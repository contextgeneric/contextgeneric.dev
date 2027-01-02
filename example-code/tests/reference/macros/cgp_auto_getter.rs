//! Code from `docs/reference/fields/cgp_auto_getter.md` — *`#[cgp_auto_getter]`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/macros/`.

/// The example at the top of the page, and the impl by hand of ## Forms.
pub mod example {
    use cgp::prelude::*;

    #[cgp_auto_getter]
    pub trait HasName {
        fn name(&self) -> &str;
    }

    #[derive(HasField)]
    pub struct Person {
        pub name: String,
    }

    fn print_name<T: HasName>(value: &T) {
        println!("{}", value.name());
    }

    pub struct Employee {
        pub full_name: String,
    }

    impl HasName for Employee {
        fn name(&self) -> &str {
            &self.full_name
        }
    }

    #[test]
    fn both_types_have_the_trait() {
        let person = Person { name: "Ada".to_owned() };
        let employee = Employee { full_name: "Grace".to_owned() };
        print_name(&person);
        print_name(&employee);
        assert_eq!((person.name(), employee.name()), ("Ada", "Grace"));
    }
}

/// ### Return types: each form of the table, and those under `&mut self`.
pub mod return_types {
    use cgp::core::field::types::MRef;
    use cgp::prelude::*;

    #[cgp_auto_getter]
    pub trait HasSharedForms {
        fn id(&self) -> &u64;
        fn name(&self) -> &str;
        fn tags(&self) -> &[u8];
        fn limit(&self) -> Option<&u8>;
        fn nickname(&self) -> Option<&str>;
        fn note(&self) -> MRef<'_, String>;
        fn width(&self) -> f64;
    }

    #[cgp_auto_getter]
    pub trait HasMutableForms {
        fn id(&mut self) -> &mut u64;
        fn name(&mut self) -> &mut str;
        fn tags(&mut self) -> &mut [u8];
        fn limit(&mut self) -> Option<&mut u8>;
        fn nickname(&mut self) -> Option<&mut str>;
        fn note(&mut self) -> &String;
    }

    #[derive(HasField)]
    pub struct Item {
        pub id: u64,
        pub name: String,
        pub tags: Vec<u8>,
        pub limit: Option<u8>,
        pub nickname: Option<String>,
        pub note: String,
        pub width: f64,
    }

    pub fn needs_both<T: HasSharedForms + HasMutableForms>() {}

    #[test]
    fn the_item_has_both() {
        needs_both::<Item>();
    }
}

/// ## Errors: the alias that reads a `&'static str` field as an owned value.
pub mod a_written_lifetime {
    use cgp::prelude::*;

    pub type Label = &'static str;

    #[cgp_auto_getter]
    pub trait HasLabel {
        fn label(&self) -> Label;
    }

    #[derive(HasField)]
    pub struct App {
        pub label: &'static str,
    }

    #[test]
    fn the_label_outlives_the_app() {
        let label: &'static str = App { label: "blue" }.label();
        assert_eq!(label, "blue");
    }
}

/// ### A field of another type.
pub mod a_field_of_another_type {
    use cgp::prelude::*;

    #[cgp_type]
    pub trait HasRequestType {
        type Request;
    }

    #[cgp_type]
    pub trait HasUserIdType {
        type UserId;
    }

    #[cgp_auto_getter]
    #[use_type(HasRequestType.Request, HasUserIdType.UserId)]
    pub trait HasSender {
        fn sender(request: &Request) -> &UserId;
    }

    #[derive(HasField)]
    pub struct Transfer {
        pub sender: u64,
    }

    pub struct App;

    impl HasRequestType for App {
        type Request = Transfer;
    }

    impl HasUserIdType for App {
        type UserId = u64;
    }

    #[test]
    fn the_field_of_the_request_is_read() {
        let request = Transfer { sender: 7 };
        assert_eq!(App::sender(&request), &7);
    }
}

/// ### The type of the field, and ### A tag.
pub mod the_type_of_the_field {
    use core::fmt::Display;

    use cgp::prelude::*;

    #[cgp_auto_getter]
    pub trait HasTitle {
        type Title: Display;

        fn title(&self) -> &Self::Title;
    }

    #[cgp_auto_getter]
    pub trait HasPort<Tag> {
        fn port(&self, _tag: PhantomData<Tag>) -> u16;
    }

    #[derive(HasField)]
    pub struct Book {
        pub title: u32,
        pub port: u16,
    }

    fn show<T: HasTitle>(value: &T) -> String {
        value.title().to_string()
    }

    #[test]
    fn the_field_decides_the_type() {
        let book = Book { title: 1984, port: 80 };
        assert_eq!(show(&book), "1984");
        assert_eq!(book.port(PhantomData::<u8>), 80);
    }
}
