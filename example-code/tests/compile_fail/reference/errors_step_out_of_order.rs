use cgp::core::field::traits::HasBuilder;
use cgp::prelude::*;

pub struct Config {
    pub url: String,
}

pub struct Database {
    pub url: String,
}

#[cgp_fn]
#[builder(config => build_config)]
pub fn load_config(&self, url: &str) -> Config {
    Config {
        url: url.to_owned(),
    }
}

#[cgp_fn]
#[builder(database => build_database)]
pub fn connect_database(&self, #[implicit] config: &Config) -> Database {
    Database {
        url: config.url.clone(),
    }
}

#[derive(CgpData)]
pub struct App {
    pub config: Config,
    pub database: Database,
}

fn main() {
    let _ = App::builder().build_database();
}
