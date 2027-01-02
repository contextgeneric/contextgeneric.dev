use cgp::prelude::*;

#[cgp_component(Fetcher)]
#[derive_dyn]
pub trait CanFetch {
    fn fetch(&self, key: &str) -> String;
}

#[derive(HasField)]
pub struct App {
    pub fetcher: Box<dyn Fetcher<App>>,
}

fn main() {}
