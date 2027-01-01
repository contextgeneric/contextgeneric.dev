//! `docs/reference/components/cgp_impl.md`, *The provider*: an associated type of a provider
//! that `new` declares cannot be private.

use cgp::prelude::*;

struct Row;

#[cgp_component(RowReader)]
pub trait CanReadRow {
    type Row;

    fn read_row(&self) -> Self::Row;
}

#[cgp_impl(new ReadEmptyRow)]
impl RowReader {
    type Row = Row;

    fn read_row(&self) -> Row {
        Row
    }
}

fn main() {}
