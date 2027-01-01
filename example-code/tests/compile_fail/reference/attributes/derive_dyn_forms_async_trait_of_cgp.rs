use cgp::prelude::*;

#[cgp_component(Fetcher)]
#[async_trait]
#[derive_dyn]
pub trait CanFetch {
    async fn fetch(&self, url: &str) -> String;
}

pub struct App {
    pub fetcher: Box<dyn DynFetcher<App>>,
}

fn main() {}
