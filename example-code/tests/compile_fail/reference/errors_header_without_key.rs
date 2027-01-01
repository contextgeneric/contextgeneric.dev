pub mod components {
    use cgp::prelude::*;

    #[cgp_component(Greeter)]
    pub trait CanGreet {
        fn greet(&self);
    }
}

pub mod providers {
    use cgp::prelude::*;

    use crate::components::Greeter;

    #[cgp_impl(new GreetHello)]
    impl Greeter {
        fn greet(&self) {
            println!("Hello!");
        }
    }
}

fn main() {}
