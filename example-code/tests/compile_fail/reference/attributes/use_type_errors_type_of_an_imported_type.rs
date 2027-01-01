//! `docs/reference/abstract-types/use_type.md`, *Where the name works*: the name does not stand
//! in front of another type.

use cgp::prelude::*;

pub trait IsPool {
    type Conn;
}

#[cgp_type]
pub trait HasPoolType {
    type Pool: IsPool;
}

#[cgp_fn]
#[use_type(HasPoolType.Pool)]
pub fn run(&self, conn: Pool::Conn) {
    drop(conn)
}

fn main() {}
