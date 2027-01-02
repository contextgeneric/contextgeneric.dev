//! Code from `docs/reference/extensible-data/shapes/enum.md` — *`Enum!`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/macros/`.

/// The example at the top of the page.
pub mod example {
    use cgp::core::field::traits::FromFields;
    use cgp::core::field::types::Either;
    use cgp::prelude::*;

    #[derive(HasFields)]
    pub enum Value {
        Int(u64),
        Text(String),
    }

    pub fn from_shape<T>(shape: Enum! { Int(u64), Text(String) }) -> T
    where
        T: FromFields<Fields = Enum! { Int(u64), Text(String) }>,
    {
        T::from_fields(shape)
    }

    pub fn seven() -> Value {
        from_shape(Either::Left(7.into()))
    }

    #[test]
    fn the_shape_becomes_a_value() {
        assert!(matches!(seven(), Value::Int(7)));
        assert!(matches!(
            from_shape(Either::Right(Either::Left("a".to_owned().into()))),
            Value::Text(_)
        ));
    }
}

/// ## Forms, with the expansion.
pub mod forms {
    use cgp::core::field::types::{Field, Nil, Void};
    use cgp::prelude::*;

    /// Compiles only if the two types are one.
    pub fn same<T: ?Sized>(_: PhantomData<T>, _: PhantomData<T>) {}

    pub type Figure = Enum! {
        Empty,
        Circle(f64),
        Rectangle { width: f64, height: f64 },
    };

    #[test]
    fn each_body_is_a_sum() {
        same(
            PhantomData::<Enum! { Circle(f64), Square(f64) }>,
            PhantomData::<Sum![Field<Symbol!("Circle"), f64>, Field<Symbol!("Square"), f64>]>,
        );
        same(PhantomData::<Enum! {}>, PhantomData::<Void>);
        same(
            PhantomData::<Enum! { V, W, X }>,
            PhantomData::<Enum! { V(), W {}, X(Nil) }>,
        );
        same(
            PhantomData::<Enum! { V { a: u32 } }>,
            PhantomData::<Enum! { V(Struct! { a: u32 }) }>,
        );
    }
}
