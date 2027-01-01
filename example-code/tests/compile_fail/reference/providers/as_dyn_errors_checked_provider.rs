use cgp::core::component::UseDyn;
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


check_components! {
    #[check_trait(CheckGreeters)]
    #[check_providers(GreetByTitle)]
    App {
        GreeterComponent,
    }
}

fn main() {}
