//! Code from `docs/reference/extensible-data/maps/map_fields.md` — *`MapFields`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/traits/`.

/// The example at the top of the page.
pub mod example {
    use cgp::core::field::impls::IsOptional;
    use cgp::core::field::traits::MapFields;
    use cgp::prelude::*;

    pub type Row = Product![String, u16, bool];

    // Product![Option<String>, Option<u16>, Option<bool>]
    pub type PartialRow = <Row as MapFields<IsOptional>>::Mapped;

    pub fn same(row: PartialRow) -> Product![Option<String>, Option<u16>, Option<bool>] {
        row
    }
}

/// ## Forms: a sum, and the shape of a struct.
pub mod forms {
    use cgp::core::field::impls::IsOptional;
    use cgp::core::field::traits::MapFields;
    use cgp::core::field::types::Field;
    use cgp::prelude::*;

    pub fn sum(
        sum: <Sum![String, u16] as MapFields<IsOptional>>::Mapped,
    ) -> Sum![Option<String>, Option<u16>] {
        sum
    }

    pub fn shape(
        shape: <Struct! { port: u16 } as MapFields<IsOptional>>::Mapped,
    ) -> Product![Option<Field<Symbol!("port"), u16>>] {
        shape
    }
}
