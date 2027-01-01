//! Code from `docs/reference/type-level/phantom_data.md` — *`PhantomData`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/types/`.

/// The example at the top of the page.
pub mod example {
    use cgp::core::field::traits::HasField;
    use cgp::prelude::*;

    #[derive(HasField)]
    pub struct Person {
        pub name: String,
        pub age: u8,
    }

    pub fn print_name(person: &Person) {
        println!("{}", person.get_field(PhantomData::<Symbol!("name")>));
    }

    #[test]
    fn the_call_compiles() {
        print_name(&Person {
            name: "Ada".to_owned(),
            age: 36,
        });
    }
}

/// ## Forms: the code of a handler as the argument, and the field of a struct.
pub mod forms {
    use cgp::extra::handler::{CanCompute, ComputerComponent};
    use cgp::prelude::*;

    pub struct ReadField<Tag>(pub PhantomData<Tag>);

    #[cgp_computer]
    pub fn double(value: u64) -> u64 {
        value * 2
    }

    pub struct App;

    delegate_components! {
        App {
            open ComputerComponent;

            @ComputerComponent.Double: Double,
        }
    }

    #[cgp_component(Greeter)]
    pub trait CanGreet {
        fn greet(&self);
    }

    #[cgp_impl(new GreetWith<A, B>)]
    impl<A, B> Greeter {
        fn greet(&self) {}
    }

    pub fn several_parameters() -> GreetWith<u8, u16> {
        GreetWith(PhantomData::<(u8, u16)>)
    }

    #[test]
    fn the_code_chooses_the_handler() {
        let app = App;

        assert_eq!(app.compute(PhantomData::<Double>, 5), 10);
        assert_eq!(core::mem::size_of::<ReadField<String>>(), 0);
    }
}
