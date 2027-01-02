//! Code from `docs/reference/extensible-data/shapes/derive_has_fields.md` — *`#[derive(HasFields)]`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/derives/`.

/// The example at the top of the page.
pub mod example {
    use cgp::core::field::traits::HasFields;
    use cgp::prelude::*;

    #[derive(HasFields)]
    pub struct Person {
        pub name: String,
        pub age: u8,
    }

    pub type PersonFields = <Person as HasFields>::Fields;

    /// Compiles only if the two types are one.
    pub fn same<T: ?Sized>(_: PhantomData<T>, _: PhantomData<T>) {}

    #[test]
    fn the_shape_is_the_body() {
        same(
            PhantomData::<PersonFields>,
            PhantomData::<Struct! { name: String, age: u8 }>,
        );
    }
}

/// ## Forms: each row of the two tables.
pub mod forms {
    use cgp::core::field::traits::HasFields;
    use cgp::core::field::types::{Field, Index, Nil, Void};
    use cgp::prelude::*;

    /// Compiles only if the two types are one.
    pub fn same<T: ?Sized>(_: PhantomData<T>, _: PhantomData<T>) {}

    #[derive(HasFields)]
    pub struct Named {
        pub x: u8,
        pub y: u16,
    }

    #[derive(HasFields)]
    pub struct Pair(pub u8, pub u16);

    #[derive(HasFields)]
    pub struct One(pub u8);

    #[derive(HasFields)]
    pub struct Unit;

    #[derive(HasFields)]
    pub struct EmptyTuple();

    #[derive(HasFields)]
    pub struct EmptyBraces {}

    #[derive(HasFields)]
    pub enum Never {}

    #[derive(HasFields)]
    pub enum Mixed {
        One(u8),
        Two(u8, u16),
        Named { x: u8 },
        Unit,
        EmptyTuple(),
        EmptyBraces {},
    }

    #[test]
    fn the_shapes_of_structs() {
        same(
            PhantomData::<<Named as HasFields>::Fields>,
            PhantomData::<Product![Field<Symbol!("x"), u8>, Field<Symbol!("y"), u16>]>,
        );
        same(
            PhantomData::<<Pair as HasFields>::Fields>,
            PhantomData::<Product![Field<Index<0>, u8>, Field<Index<1>, u16>]>,
        );
        same(
            PhantomData::<<One as HasFields>::Fields>,
            PhantomData::<Product![Field<Index<0>, u8>]>,
        );
        same(
            PhantomData::<<Unit as HasFields>::Fields>,
            PhantomData::<Nil>,
        );
        same(
            PhantomData::<<EmptyTuple as HasFields>::Fields>,
            PhantomData::<Nil>,
        );
        same(
            PhantomData::<<EmptyBraces as HasFields>::Fields>,
            PhantomData::<Nil>,
        );
    }

    #[test]
    fn the_shapes_of_enums() {
        same(
            PhantomData::<<Never as HasFields>::Fields>,
            PhantomData::<Void>,
        );
        same(
            PhantomData::<<Mixed as HasFields>::Fields>,
            PhantomData::<
                Sum![Field<Symbol!("One"), u8>, Field<Symbol!("Two"), Product![Field<Index<0>, u8>, Field<Index<1>, u16>]>, Field<Symbol!("Named"), Product![Field<Symbol!("x"), u8>]>, Field<Symbol!("Unit"), Nil>, Field<Symbol!("EmptyTuple"), Nil>, Field<Symbol!("EmptyBraces"), Nil>],
            >,
        );
    }
}
