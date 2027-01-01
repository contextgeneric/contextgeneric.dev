use cgp::prelude::*;

#[cgp_component(Shower)]
pub trait CanShow<T> {
    fn show(&self, value: &T) -> String;
}

#[cgp_impl(new ShowNested)]
#[uses(CanShow<Vec<T>>)]
impl<T: Clone> Shower<T> {
    fn show(&self, value: &T) -> String {
        self.show(&vec![value.clone()])
    }
}

pub struct App;

delegate_and_check_components! {
    App {
        #[check_params(u32)]
        ShowerComponent: ShowNested,
    }
}

fn main() {}
