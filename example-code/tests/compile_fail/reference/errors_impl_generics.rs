use cgp::prelude::*;

pub trait Database {
    type Row;
}

pub struct Pool<Db>(pub Db);

#[cgp_fn]
#[impl_generics(Db: Database)]
pub fn fetch_row(&self, #[implicit] database: &Pool<Db>) -> Db::Row {
    todo!()
}

fn main() {}
