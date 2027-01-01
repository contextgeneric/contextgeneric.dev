use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_impl(new GreetWith<T>)]
impl<T: Default + core::fmt::Display> Greeter {
    fn greet(&self) {
        println!("Hello, {}!", T::default());
    }
}

pub struct App;

delegate_components! {
    App {
        <T> GreeterComponent: GreetWith<T>,
    }
}

fn main() {}
