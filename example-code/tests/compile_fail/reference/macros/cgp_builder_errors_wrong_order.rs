use cgp::core::field::traits::{FinalizeBuild, HasBuilder};
use cgp::prelude::*;

pub struct Config {
    pub name: String,
}

pub struct Database {
    pub url: String,
}

#[derive(CgpData)]
pub struct App {
    pub config: Config,
    pub database: Database,
}

#[cgp_fn]
#[builder(config => build_config)]
pub fn parse_config(&self, name: &str) -> Config {
    Config { name: name.to_owned() }
}

#[cgp_fn]
#[builder(database => build_database)]
pub fn connect_database(&self, #[implicit] config: &Config) -> Database {
    Database { url: format!("db://{}", config.name) }
}

#[cgp_builder]
#[use_builder(BuildConfig, BuildDatabase => Built)]
pub fn build_all(self, name: &str) -> Built {
    self.build_database().build_config(name)
}

fn main() {
    let _ = App::builder().build_all("main").finalize_build();
}
