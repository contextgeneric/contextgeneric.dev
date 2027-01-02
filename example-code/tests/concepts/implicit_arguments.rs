//! Code from `docs/concepts/implicit-arguments.md` — *Implicit arguments*.

/// The top of the page, and ## One function for every struct with the fields
pub mod one_function_for_every_struct {
    use cgp::prelude::*;

    #[cgp_fn]
    pub fn rectangle_area(&self, #[implicit] width: f64, #[implicit] height: f64) -> f64 {
        width * height
    }

    #[derive(HasField)]
    pub struct Rectangle {
        pub width: f64,
        pub height: f64,
    }

    pub fn print_area(rectangle: &Rectangle) {
        println!("{}", rectangle.rectangle_area());
    }

    #[derive(HasField)]
    pub struct Picture {
        pub title: String,
        pub width: f64,
        pub height: f64,
    }

    #[test]
    fn both_structs_have_the_method() {
        assert_eq!(
            Rectangle {
                width: 2.0,
                height: 3.0
            }
            .rectangle_area(),
            6.0
        );

        let picture = Picture {
            title: "Sunset".to_owned(),
            width: 2.0,
            height: 3.0,
        };
        assert_eq!(picture.rectangle_area(), 6.0);
    }
}

/// ## Implicit arguments in a provider
pub mod in_a_provider {
    use cgp::prelude::*;

    #[cgp_component(Greeter)]
    pub trait CanGreet {
        fn greet(&self) -> String;
    }

    #[cgp_impl(new GreetByName)]
    impl Greeter {
        fn greet(&self, #[implicit] name: &str) -> String {
            format!("Hello, {name}!")
        }
    }

    #[derive(HasField)]
    pub struct Person {
        pub name: String,
    }

    delegate_components! {
        Person {
            GreeterComponent: GreetByName,
        }
    }

    check_components! {
        Person {
            GreeterComponent,
        }
    }

    #[test]
    fn the_provider_reads_the_name() {
        assert_eq!(
            Person {
                name: "Ada".to_owned()
            }
            .greet(),
            "Hello, Ada!"
        );
    }
}

/// ## Borrow, copy, and clone
pub mod borrow_copy_and_clone {
    use cgp::prelude::*;

    use cgp::core::field::impls::CloneField;

    #[cgp_fn]
    pub fn describe(
        &self,
        #[implicit] title: &str,
        #[implicit] tags: &Vec<String>,
        #[implicit] width: f64,
        #[implicit(CloneField)] author: String,
    ) -> String {
        format!("{title} ({width} cm) by {author}: {tags:?}")
    }

    #[derive(HasField)]
    pub struct Painting {
        pub title: Box<str>,
        pub tags: Vec<String>,
        pub width: f64,
        pub author: String,
    }

    #[test]
    fn each_argument_reads_its_field() {
        let painting = Painting {
            title: "Sunset".into(),
            tags: vec!["sea".to_owned()],
            width: 40.0,
            author: "Ada".to_owned(),
        };

        assert_eq!(painting.describe(), "Sunset (40 cm) by Ada: [\"sea\"]");
    }
}

/// ## A field of another argument
pub mod a_field_of_another_argument {
    use cgp::prelude::*;

    #[cgp_fn]
    pub fn is_admin<Request>(
        &self,
        #[implicit] admin: &str,
        request: &Request,
        #[implicit(in request)] user: &str,
    ) -> bool {
        user == admin
    }

    #[derive(HasField)]
    pub struct Server {
        pub admin: String,
    }

    #[derive(HasField)]
    pub struct Login {
        pub user: String,
    }

    #[test]
    fn one_field_comes_from_each() {
        let server = Server {
            admin: "ada".to_owned(),
        };

        assert!(server.is_admin(&Login {
            user: "ada".to_owned()
        }));
        assert!(!server.is_admin(&Login {
            user: "bob".to_owned()
        }));
    }
}

/// ## What the macro writes
pub mod what_the_macro_writes {
    use cgp::prelude::*;

    #[cgp_component(Greeter)]
    pub trait CanGreet {
        fn greet(&self) -> String;
    }

    use cgp::core::field::traits::HasField;

    #[cgp_impl(new GreetByName)]
    impl Greeter
    where
        Self: HasField<Symbol!("name"), Value: AsRef<str>>,
    {
        fn greet(&self) -> String {
            let name: &str = self.get_field(PhantomData::<Symbol!("name")>).as_ref();

            format!("Hello, {name}!")
        }
    }

    #[derive(HasField)]
    pub struct Person {
        pub name: String,
    }

    delegate_components! {
        Person {
            GreeterComponent: GreetByName,
        }
    }

    check_components! {
        Person {
            GreeterComponent,
        }
    }

    #[test]
    fn the_provider_reads_the_name() {
        assert_eq!(
            Person {
                name: "Ada".to_owned()
            }
            .greet(),
            "Hello, Ada!"
        );
    }
}
