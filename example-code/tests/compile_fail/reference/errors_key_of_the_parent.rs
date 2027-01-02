use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_impl(new GreetHello)]
impl Greeter {
    fn greet(&self) {
        println!("Hello!");
    }
}

#[cgp_impl(new GreetGoodbye)]
impl Greeter {
    fn greet(&self) {
        println!("Goodbye!");
    }
}

cgp_namespace! {
    new BaseNamespace {
        GreeterComponent: GreetHello,
    }
}

cgp_namespace! {
    new ChildNamespace: BaseNamespace {
        GreeterComponent: GreetGoodbye,
    }
}

fn main() {}
