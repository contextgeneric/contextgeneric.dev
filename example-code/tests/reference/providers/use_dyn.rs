//! Code from `docs/reference/runtime-choice/use_dyn.md`.

use std::sync::Arc;

use cgp::core::component::{AsDyn, UseDyn};
use cgp::prelude::*;

pub mod example {
    use super::*;

    #[cgp_component(Greeter)]
    #[derive_dyn]
    pub trait CanGreet {
        fn greet(&self) -> String;
    }

    #[derive(HasField)]
    pub struct App {
        pub name: String,
        pub greeter: Arc<dyn DynGreeter<App>>,
    }

    delegate_components! {
        App {
            GreeterComponent: UseDyn<Symbol!("greeter")>,
        }
    }

    check_components! { App { GreeterComponent } }

    // The page names the two providers and does not show them.
    #[cgp_impl(new GreetCasually)]
    impl Greeter {
        fn greet(&self, #[implicit] name: &str) -> String {
            format!("Hi, {name}!")
        }
    }

    #[cgp_impl(new GreetFormally)]
    impl Greeter {
        fn greet(&self, #[implicit] name: &str) -> String {
            format!("Good morning, {name}.")
        }
    }

    #[test]
    fn a_new_value_changes_later_calls() {
        let mut app = App {
            name: "Ada".to_owned(),
            greeter: Arc::new(AsDyn::<GreetCasually>::new()),
        };
        assert_eq!(app.greet(), "Hi, Ada!");

        app.greeter = Arc::new(AsDyn::<GreetFormally>::new());
        assert_eq!(app.greet(), "Good morning, Ada.");
    }
}

pub mod the_field {
    use cgp::core::field::types::Index;

    use super::example::*;
    use super::*;

    // A tuple field, and a `&'static` pointer, which the page names in one sentence.
    #[derive(HasField)]
    pub struct Greeting(pub &'static dyn DynGreeter<Greeting>);

    delegate_components! {
        Greeting {
            GreeterComponent: UseDyn<Index<0>>,
        }
    }

    check_components! { Greeting { GreeterComponent } }
}
