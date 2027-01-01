use cgp::prelude::*;

pub struct Postgres;
pub struct Sqlite;
pub struct Pool<Db>(pub Db);

#[cgp_type]
pub trait HasDbType {
    type Db;
}

#[cgp_component(UserCounter)]
pub trait CanCountUsers {
    fn count_users(&self) -> u64;
}

#[cgp_impl(new CountInDatabase)]
#[use_type(HasDbType.Db)]
impl UserCounter {
    fn count_users(&self, #[implicit] database: &Pool<Db>) -> u64 {
        let _ = database;
        0
    }
}

#[derive(HasField)]
pub struct App {
    pub database: Pool<Sqlite>,
}

delegate_and_check_components! {
    App {
        type db_type_provider::Db = Postgres;

        UserCounterComponent: CountInDatabase,
    }
}

fn main() {}
