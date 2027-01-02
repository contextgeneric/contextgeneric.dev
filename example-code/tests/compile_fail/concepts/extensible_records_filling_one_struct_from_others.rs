//! *Extensible records*, under *Filling one struct from others*: one of the two sources is left
//! out.

use cgp::prelude::*;

#[derive(CgpData)]
pub struct DatabaseConfig {
    pub database: String,
}

#[derive(CgpData)]
pub struct HttpConfig {
    pub http_timeout: u32,
    pub feature_flag: bool,
}

#[derive(CgpData)]
pub struct App {
    pub database: String,
    pub http_timeout: u32,
    pub feature_flag: bool,
}

pub fn copy_by_hand(database: DatabaseConfig, http: HttpConfig) -> App {
    App {
        database: database.database,
        http_timeout: http.http_timeout,
        feature_flag: http.feature_flag,
    }
}

use cgp::core::field::impls::CanBuildFrom;
use cgp::core::field::traits::{FinalizeBuild, HasBuilder};

pub fn merge(database: DatabaseConfig) -> App {
    App::builder().build_from(database).finalize_build()
}

fn main() {}
