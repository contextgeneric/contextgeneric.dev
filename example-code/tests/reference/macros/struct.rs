//! Code from `docs/reference/extensible-data/shapes/struct.md` — *`Struct!`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/macros/`.

/// The example at the top of the page.
pub mod example {
    use cgp::core::field::traits::FromFields;
    use cgp::prelude::*;

    #[derive(HasFields)]
    pub struct Person {
        pub name: String,
        pub age: u8,
    }

    pub fn rebuild<T>(fields: Struct! { name: String, age: u8 }) -> T
    where
        T: FromFields<Fields = Struct! { name: String, age: u8 }>,
    {
        T::from_fields(fields)
    }

    pub fn carol() -> Person {
        rebuild(product!["Carol".to_owned().into(), 25.into()])
    }

    #[test]
    fn the_shape_becomes_a_person() {
        let person = carol();

        assert_eq!(person.name, "Carol");
        assert_eq!(person.age, 25);
    }
}

/// ## Forms, with the expansion.
pub mod forms {
    use cgp::core::field::types::{Field, Index, Nil};
    use cgp::prelude::*;

    /// Compiles only if the two types are one.
    pub fn same<T: ?Sized>(_: PhantomData<T>, _: PhantomData<T>) {}

    #[test]
    fn each_body_is_a_list() {
        same(
            PhantomData::<Struct! { name: String, age: u8 }>,
            PhantomData::<Product![Field<Symbol!("name"), String>, Field<Symbol!("age"), u8>]>,
        );
        same(
            PhantomData::<Struct!(u64, String)>,
            PhantomData::<Product![Field<Index<0>, u64>, Field<Index<1>, String>]>,
        );
        same(PhantomData::<Struct! {}>, PhantomData::<Nil>);
        same(
            PhantomData::<Struct!(a: u8)>,
            PhantomData::<Struct! { a: u8 }>,
        );
        same(
            PhantomData::<Struct! { r#type: u8 }>,
            PhantomData::<Product![Field<Symbol!("type"), u8>]>,
        );
        same(
            PhantomData::<Struct!(u64)>,
            PhantomData::<Product![Field<Index<0>, u64>]>,
        );
        same(
            PhantomData::<Struct!(core::marker::PhantomData<u8>)>,
            PhantomData::<Product![Field<Index<0>, PhantomData<u8>>]>,
        );
    }
}

/// ## Forms: a shape in the key of a table.
pub mod a_shape_in_a_key {
    use cgp::prelude::*;

    #[cgp_component(ShapeDescriber)]
    pub trait CanDescribeShape<Shape> {
        fn describe_shape(&self, shape: &Shape) -> &'static str;
    }

    #[cgp_impl(new DescribePoint)]
    impl<Shape> ShapeDescriber<Shape> {
        fn describe_shape(&self, _shape: &Shape) -> &'static str {
            "a point"
        }
    }

    #[cgp_impl(new DescribePair)]
    impl<Shape> ShapeDescriber<Shape> {
        fn describe_shape(&self, _shape: &Shape) -> &'static str {
            "a pair"
        }
    }

    pub struct App;

    delegate_components! {
        App {
            open ShapeDescriberComponent;

            @ShapeDescriberComponent.Struct! { x: f64, y: f64 }: DescribePoint,
            @ShapeDescriberComponent.Struct!(u8, u16): DescribePair,
        }
    }

    check_components! {
        App {
            ShapeDescriberComponent: [Struct! { x: f64, y: f64 }, Struct!(u8, u16)],
        }
    }

    #[test]
    fn the_shape_chooses_the_provider() {
        let point: Struct! { x: f64, y: f64 } = product![1.0.into(), 2.0.into()];
        let pair: Struct!(u8, u16) = product![1.into(), 2.into()];

        assert_eq!(App.describe_shape(&point), "a point");
        assert_eq!(App.describe_shape(&pair), "a pair");
    }
}
