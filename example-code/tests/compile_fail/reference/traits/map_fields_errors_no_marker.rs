//! `docs/reference/extensible-data/maps/map_fields.md`, *Errors*: `Wrapped` is an ordinary
//! type.

use cgp::prelude::*;

use cgp::core::field::traits::MapFields;

pub struct Wrapped;

pub type Row = <Product![u8, u16] as MapFields<Wrapped>>::Mapped;

pub fn same(row: Row) -> Row {
    row
}

fn main() {}
