use cgp::core::field::traits::HasBuilder;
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
#[finalize]
#[use_builder(BuildConfig, BuildDatabase)]
pub fn finish(self, name: &str) -> Self {
    self.build_config(name).build_database()
}

fn main() {
    let _ = App::builder().finish("main");
}
