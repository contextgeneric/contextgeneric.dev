use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> String;
}

#[cgp_impl(new GreetHello)]
impl Greeter {
    fn greet(&self, #[implicit] name: &str) -> String {
        format!("Hello, {name}!")
    }
}

#[cgp_impl(new GreetFormally)]
impl Greeter {
    fn greet(&self, #[implicit] salutation: &str, #[implicit] last_name: &str) -> String {
        format!("Good day, {salutation} {last_name}.")
    }
}

#[derive(HasField)]
pub struct Stranger {
    pub name: String,
}

// error[E0277]: the trait bound `Stranger: CanUseComponent<GreeterComponent>` is not satisfied
check_components! { Stranger { GreeterComponent } }

fn main() {}
