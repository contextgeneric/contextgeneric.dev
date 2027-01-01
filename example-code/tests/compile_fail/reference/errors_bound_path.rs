use cgp::prelude::*;

#[cgp_component(Greeter)]
#[prefix(@app in DefaultNamespace)]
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
    new AppNamespace: DefaultNamespace {
        @app.GreeterComponent: GreetHello,
    }
}

pub struct App;

delegate_components! {
    App {
        namespace AppNamespace;

        @app.GreeterComponent: GreetGoodbye,
    }
}

fn main() {}
