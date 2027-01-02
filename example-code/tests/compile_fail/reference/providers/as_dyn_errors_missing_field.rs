use cgp::core::component::{AsDyn, UseDyn};
use cgp::prelude::*;

#[cgp_component(Greeter)]
#[derive_dyn]
pub trait CanGreet {
    fn greet(&self) -> String;
}

#[cgp_impl(new GreetByTitle)]
impl Greeter {
    fn greet(&self, #[implicit] title: &str) -> String {
        format!("Good morning, {title}.")
    }
}

#[derive(HasField)]
pub struct App {
    pub name: String,
    pub greeter: Box<dyn DynGreeter<App>>,
}

delegate_components! {
    App {
        GreeterComponent: UseDyn<Symbol!("greeter")>,
    }
}

fn main() {
    let app = App {
        name: "Ada".to_owned(),
        greeter: Box::new(AsDyn::<GreetByTitle>::new()),
    };

    app.greet();
}
